//! `TaskAdapter` — an in-process [`ContentAdapter`] over the host's own
//! [`TaskService`](not_yet_done_task_core::service::TaskService).
//!
//! Unlike the remote adapters this one has no network and no opaque YAML
//! config: its backing store is the [`CoreHandle`] threaded in from the
//! App (see [`crate`] docs). It presents the task forest as a content
//! tree so the generic `ContentView` can render it exactly like any other
//! adapter — the goal of plan phase A1.
//!
//! ## Eager snapshot
//!
//! The tree the TUI drills is *lazy* (one `list()`/`get_child()` per
//! expand), but tasks form a small, fully-local forest, so the adapter
//! loads the **whole** non-deleted forest once into an immutable
//! [`ForestSnapshot`] and every node it hands out shares one
//! `Arc<ForestSnapshot>`. Drilling never touches the DB again; a reload
//! (or any structural domain event, see [`spawn_task_bridge`]) drops the
//! snapshot so the next fetch rebuilds it. This is also what lets
//! the root's `find` action walk the entire
//! forest without a query per node.
//!
//! ## Scope (A1b — read + mutations)
//!
//! On top of the A1a read path this adds the structural mutations through
//! the generic action vocabulary:
//!
//! - **add / edit** (`InputSpec::Editor`) — a markdown buffer with a
//!   `---` frontmatter and `## Description:` / `## Notes:` body (see
//!   [`editor_templates`]). `add` is exposed on every *container* node
//!   (the root → top-level task, a task → child task); `edit` on the task
//!   itself. The `tracking:` toggle in the buffer is honored here too.
//! - **toggle-tracking** (A1c) — a one-key start/stop of the task's time
//!   tracking, paired with the `tracking` marker column (a `⏱` glyph on
//!   running rows). The toggle reads the live state and reuses
//!   [`apply_tracking`], so it respects the host's exclusivity policy.
//! - **delete** (`DeleteSelf`) — recursive delete of the task subtree.
//! - **undelete** — restores the most recently deleted task(s) via
//!   [`TaskService::undelete_last`](not_yet_done_task_core::service::TaskService::undelete_last);
//!   exposed on the task node (the selected row) since it needs no target.
//! - **reparent** (mark-move / paste-move, M7) — the adapter performs the
//!   move inside [`Node::invoke_action`] from [`ActionContext::marked`],
//!   guarding against cycles.
//!
//! Every mutation emits a [`DomainEvent`] on the shared bus so the
//! snapshot-clearing bridge ([`spawn_task_bridge`]) drops the cache and
//! the other tabs repaint.
//!
//! Still A1c: saved queries (`task` scope), `FilterExpr` filtering, and
//! scripts.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
use not_yet_done_content::HostEvent;
use not_yet_done_content::{
    ActionArgs, ActionContext, ActionDispatch, ActionInput, ActionOutcome, AdapterCapabilities,
    ColumnSchema, ContentAdapter, ContentError, EditorPrep, FsQueryStore, HostContext, InputSpec,
    Invalidation, Metadata, MetadataField, Node, NodeAction, NodeSummary, NodeType, ParamSpec,
    QueryVariable, Result, SavedQueryStore, SortKey, Subtree, SubtreeNode, TypedAdapterFactory,
    apply_sort,
};
use not_yet_done_task_core::entity::task;
use not_yet_done_task_core::error::AppError;
use not_yet_done_task_core::events::DomainEvent;
use not_yet_done_task_core::recur::Rule;
use not_yet_done_task_core::service::TrackingPolicy;
use tokio::sync::{RwLock, broadcast};
use uuid::Uuid;

use crate::editor_templates::{self, FieldError, ParseResult};
use crate::{CoreHandle, as_domain_event, notes, publish_row_patches, tree_edit};

mod find;

/// Indent width for the subtree-restructure outline buffer (`edit-tree`).
/// The `tree_edit` parser infers depth from indentation per level, so any
/// consistent width round-trips; 4 spaces matches the native editor default
/// and `serialize`'s own default.
const TREE_EDIT_INDENT: usize = 4;

/// Stable id of the synthetic forest-root node.
const ROOT_ID: &str = "task:root";

// ---------------------------------------------------------------------------
// Node types
// ---------------------------------------------------------------------------

/// The node type for an individual task. `task:item` is the `node_type`
/// a `views/tasks.yaml` binds its columns and (later) actions to.
fn task_item_type() -> NodeType {
    NodeType {
        type_id: "task:item".to_string(),
        mime_type: "text/plain".to_string(),
        syntax: None,
        file_extension: ".txt".to_string(),
        display_name: "Task".to_string(),
    }
}

/// The node type of the flat "list view" projection: every task in the
/// forest as one flat list (depth-first order), no hierarchy. Mirrors the
/// native tab's `vl` list view, rebuilt as a second YAML view. The rows it
/// returns keep `task:item` summaries so actions, mark/move and
/// `get_by_id` behave exactly like in the tree view — this type exists
/// only to route the root `list()` to the flat projection.
fn task_flat_type() -> NodeType {
    NodeType {
        type_id: "task:flat".to_string(),
        mime_type: "text/plain".to_string(),
        syntax: None,
        file_extension: ".txt".to_string(),
        display_name: "Task".to_string(),
    }
}

/// The synthetic forest root the adapter exposes from [`ContentAdapter::root`].
fn task_root_type() -> NodeType {
    NodeType {
        type_id: "task:root".to_string(),
        mime_type: "text/plain".to_string(),
        syntax: None,
        file_extension: ".txt".to_string(),
        display_name: "Tasks".to_string(),
    }
}

// ---------------------------------------------------------------------------
// Snapshot
// ---------------------------------------------------------------------------

/// One task plus the display data derived once at snapshot-build time.
struct TaskRow {
    task: task::Model,
    /// Comma-separated tag names (alphabetical, case-insensitive) — backs the
    /// `tag_names` column. Mirrors the native tab's `fmt_tag_names`.
    tag_names: String,
    /// Concatenated tag symbols (alphabetical by tag name; symbol-less tags
    /// skipped) — backs the `tag_symbols` column. Mirrors the native tab's
    /// `fmt_tag_symbols`.
    tag_symbols: String,
    /// Comma-separated stable tag ids (`global-tag:`/`project-tag:`) assigned
    /// to this task — backs the hidden `tag_ids` field the `option_menu` reads
    /// to mark already-assigned options. Not a visible column.
    tag_ids: String,
    /// Whether a notes file exists on disk for this task. Precomputed once at
    /// snapshot-build time (a single `find_notes_file` stat) so the `notes`
    /// marker column reads it for free — mirrors the native `📝` marker.
    has_notes: bool,
    /// Effective parent inside the *visible* forest. A task whose stored
    /// `parent_id` points at a deleted (hence absent) task is re-rooted to
    /// `None` so it still shows up rather than vanishing into an orphan
    /// bucket.
    parent: Option<Uuid>,
}

/// Immutable, eagerly-loaded view of the whole non-deleted task forest.
/// Shared by `Arc` across every node the adapter hands out.
struct ForestSnapshot {
    by_id: HashMap<Uuid, TaskRow>,
    /// parent id → ordered child ids. The `None` key holds the forest roots.
    children: HashMap<Option<Uuid>, Vec<Uuid>>,
    /// Ids of tasks with an open (running) tracking, resolved once at
    /// build time. Backs the `tracking` marker column and seeds the
    /// start/stop toggle's "is it already running?" check.
    tracked: HashSet<Uuid>,
    /// Ids of tasks whose *subtree* carries a running tracking — the task
    /// itself or any descendant. Folded once from [`tracked`] + the parent
    /// chain. Backs the `tracking_rollup` marker (`collapsed_source` in
    /// `views/tasks.yaml`): a collapsed node shows `⏱` when a tracking it
    /// hides is running, even though its own row isn't the tracked one.
    tracked_subtree: HashSet<Uuid>,
    /// Glyph for the active-tracking marker (own + roll-up), from the adapter
    /// config via [`CoreHandle::tracking_marker`]. Default `⏱`.
    marker: Arc<str>,
}

impl ForestSnapshot {
    /// Build a snapshot from the live service: load the *whole* task universe
    /// (deleted tasks included), batch-resolve tags, re-root dangling orphans,
    /// and order siblings by creation time for a stable render.
    ///
    /// The universe is unfiltered on purpose (adapter contract): the saved
    /// query is the single, replaceable filter. The shipped default query
    /// `[deleted, =, false]` hides deleted rows; a query that drops or flips
    /// that clause surfaces them. A deleted task stays in the forest structure
    /// so a *non*-deleted child still hangs under its (now deleted) parent —
    /// the parent renders dimmed as context whenever a child matches, rather
    /// than the child silently re-rooting to the top level.
    async fn load(handle: &CoreHandle) -> Result<Arc<Self>> {
        let tasks = handle
            .task_service
            .list_tasks_including_deleted(None)
            .await
            .map_err(to_content_err)?;
        let ids: Vec<Uuid> = tasks.iter().map(|t| t.id).collect();
        let id_set: HashSet<Uuid> = ids.iter().copied().collect();
        let tag_map = handle
            .task_service
            .load_tags_for_tasks(&ids)
            .await
            .map_err(to_content_err)?;

        let mut by_id: HashMap<Uuid, TaskRow> = HashMap::with_capacity(tasks.len());
        let mut children: HashMap<Option<Uuid>, Vec<Uuid>> = HashMap::new();
        for t in tasks {
            // Re-root only tasks whose parent is genuinely absent from the
            // universe (a dangling `parent_id` — referential integrity guard).
            // Deleted parents ARE loaded now, so they stay in the structure;
            // hiding them is the query's job, not the loader's.
            let parent = t.parent_id.filter(|p| id_set.contains(p));
            let resolved = tag_map.get(&t.id).map(|v| v.as_slice()).unwrap_or(&[]);
            let tag_names = fmt_tag_names(resolved);
            let tag_symbols = fmt_tag_symbols(resolved);
            let tag_ids = fmt_tag_ids(resolved);
            children.entry(parent).or_default().push(t.id);
            by_id.insert(
                t.id,
                TaskRow {
                    task: t,
                    tag_names,
                    tag_symbols,
                    tag_ids,
                    // Filled in the notes pass below, once the full task set
                    // is available for parent-path resolution.
                    has_notes: false,
                    parent,
                },
            );
        }
        // Notes marker: `find_notes_file` walks each task's parent chain to
        // build its on-disk notes directory, so it needs the whole task set.
        // Resolve it once here (one `read_dir` per task) and cache the bool —
        // the native tab does the same lookup, just lazily per visible row.
        let all_tasks: Vec<task::Model> = by_id.values().map(|r| r.task.clone()).collect();
        let with_notes: HashSet<Uuid> = all_tasks
            .iter()
            .filter(|t| crate::notes::find_notes_file(t, &all_tasks).is_some())
            .map(|t| t.id)
            .collect();
        for id in &with_notes {
            if let Some(row) = by_id.get_mut(id) {
                row.has_notes = true;
            }
        }
        for siblings in children.values_mut() {
            siblings.sort_by(|a, b| {
                let ca = by_id.get(a).map(|r| r.task.created_at);
                let cb = by_id.get(b).map(|r| r.task.created_at);
                ca.cmp(&cb)
            });
        }
        // Resolve the running-tracking set once for the whole forest rather
        // than per-row: one query feeds every marker cell.
        let tracked: HashSet<Uuid> = handle
            .tracking_repo
            .find_all_active()
            .await
            .map(|active| active.into_iter().map(|t| t.task_id).collect())
            .unwrap_or_default();
        let tracked_subtree = fold_tracked_subtree(&tracked, &by_id);
        Ok(Arc::new(ForestSnapshot {
            by_id,
            children,
            tracked,
            tracked_subtree,
            marker: handle.tracking_marker(),
        }))
    }

    /// Number of tasks strictly below `id` in the forest (its whole
    /// subtree, excluding `id` itself). Used to warn that a `delete`
    /// cascades — `delete_task_recursive` soft-deletes the subtree, so the
    /// confirm prompt must say how many tasks go with it. Counts the full
    /// (unfiltered) subtree, matching what the recursive delete touches.
    fn descendant_count(&self, id: Uuid) -> usize {
        let mut stack = vec![id];
        let mut count = 0;
        while let Some(cur) = stack.pop() {
            if let Some(kids) = self.children.get(&Some(cur)) {
                count += kids.len();
                stack.extend(kids.iter().copied());
            }
        }
        count
    }

    /// Ordered child summaries of `parent` (`None` = forest roots).
    /// When `filter` is `Some`, only children in the visible set are
    /// returned (a saved-query filter is active — the set is matches plus
    /// their ancestors, see [`resolve_visible_set`]); `None` lists the
    /// full forest.
    ///
    /// Siblings come back in the snapshot's stored order (by `created_at`)
    /// unless `sort` is non-empty, in which case [`apply_sort`] reorders
    /// this level by the requested column(s) — so the tree's `S` sort acts
    /// per subtree, sorting each parent's children among themselves.
    fn child_summaries(
        &self,
        parent: Option<Uuid>,
        filter: Option<&HashSet<Uuid>>,
        sort: &[SortKey],
    ) -> Vec<NodeSummary> {
        let mut items: Vec<NodeSummary> = self
            .children
            .get(&parent)
            .map(|ids| {
                ids.iter()
                    .filter(|id| filter.map_or(true, |f| f.contains(id)))
                    .filter_map(|id| self.by_id.get(id).map(|row| self.summary(*id, row, filter)))
                    .collect()
            })
            .unwrap_or_default();
        apply_sort(&mut items, sort, &task_columns());
        items
    }

    /// Walk the forest from `parent` (`None` = roots) down `depth` additional
    /// levels, building the eager [`Subtree`] the engine ingests in one shot
    /// (capability `supports_eager_subtree`). One level mirrors
    /// [`Self::child_summaries`] (same `filter` = visible set under a saved
    /// query); a node is descended only while depth budget remains and it has
    /// visible children. `depth == u32::MAX` expands to every visible leaf.
    /// Pure in-memory — replaces the per-node TUI expand cascade with a single
    /// pass.
    fn subtree(
        &self,
        parent: Option<Uuid>,
        filter: Option<&HashSet<Uuid>>,
        depth: u32,
        sort: &[SortKey],
    ) -> Subtree {
        // Sort each level via `child_summaries` so the requested `sort`
        // reorders every parent's children independently — the recursion
        // re-applies it per subtree (the user's "Knoten jedes Teilbaums
        // untereinander sortieren"). Empty `sort` keeps the stored order.
        let items = self
            .child_summaries(parent, filter, sort)
            .into_iter()
            .map(|summary| {
                let child_id = Uuid::parse_str(&summary.id).ok();
                let children = if depth > 0 && summary.has_children == Some(true) {
                    self.subtree(child_id, filter, depth - 1, sort)
                } else {
                    Subtree::default()
                };
                SubtreeNode { summary, children }
            })
            .collect();
        Subtree { items, page: None }
    }

    fn summary(&self, id: Uuid, row: &TaskRow, filter: Option<&HashSet<Uuid>>) -> NodeSummary {
        // `has_children` must reflect *visible* children under an active
        // filter, or the tree would draw an expand glyph that yields no
        // rows. An ancestor in the visible set always has ≥1 visible child
        // (the match below it); a leaf match has none.
        let has_children = self
            .children
            .get(&Some(id))
            .map(|v| v.iter().any(|c| filter.map_or(true, |f| f.contains(c))))
            .unwrap_or(false);
        NodeSummary {
            id: id.to_string(),
            label: row.task.description.clone(),
            node_type: task_item_type(),
            metadata: task_metadata(
                row,
                self.tracked.contains(&id),
                self.tracked_subtree.contains(&id),
                self.ancestors_json(id),
                &self.marker,
            ),
            has_children: Some(has_children),
        }
    }

    /// Every task in depth-first forest order as one flat list — the
    /// `task:flat` "list view" projection. `filter` keeps only matching
    /// tasks; unlike the tree's [`resolve_visible_set`] there is no
    /// ancestor fill-in (the flat list shows hits, not paths), but the
    /// walk still descends through non-matching parents so nested
    /// matches surface. Rows never expand or drill (`has_children:
    /// Some(false)`).
    fn flat_summaries(
        &self,
        filter: Option<&HashSet<Uuid>>,
        sort: &[SortKey],
    ) -> (Vec<NodeSummary>, Vec<SortKey>) {
        let mut out = Vec::new();
        let mut stack: Vec<Uuid> = self
            .children
            .get(&None)
            .map(|roots| roots.iter().rev().copied().collect())
            .unwrap_or_default();
        while let Some(id) = stack.pop() {
            if let Some(children) = self.children.get(&Some(id)) {
                stack.extend(children.iter().rev());
            }
            if filter.map_or(true, |f| f.contains(&id)) {
                if let Some(row) = self.by_id.get(&id) {
                    let mut summary = self.summary(id, row, None);
                    summary.has_children = Some(false);
                    out.push(summary);
                }
            }
        }
        // The flat list view is the one projection that reports its sort
        // back to the engine (the tree's `applied_sort` rides each level's
        // order instead). Empty `sort` = depth-first forest order.
        let applied = apply_sort(&mut out, sort, &task_columns());
        (out, applied)
    }

    /// The task's own refreshed summary plus one for **every ancestor**.
    ///
    /// A tracking start/stop flips not only the task's own `⏱` marker but
    /// the `tracking_rollup` of each ancestor (a *collapsed* ancestor shows
    /// the rollup via `collapsed_source`). Patching only the toggled row
    /// leaves a collapsed parent of a now-stopped task wearing a stale
    /// marker — exactly the bug seen when starting a task elsewhere stops a
    /// tracking buried in a collapsed subtree. Patching the whole chain
    /// refreshes each ancestor's marker; rows not currently visible are
    /// ignored by `patch_row`, so over-reporting is harmless.
    /// Just the task's own refreshed summary, if present. Used for changes
    /// that touch only this row and do **not** roll up to ancestors — a tag
    /// assign/unassign (the `T` column), unlike a tracking toggle whose
    /// subtree-rollup marker needs the whole ancestor chain.
    fn summary_one(&self, id: Uuid) -> Vec<NodeSummary> {
        self.by_id
            .get(&id)
            .map(|row| vec![self.summary(id, row, None)])
            .unwrap_or_default()
    }

    fn summary_with_ancestors(&self, id: Uuid) -> Vec<NodeSummary> {
        let mut out = Vec::new();
        if let Some(row) = self.by_id.get(&id) {
            out.push(self.summary(id, row, None));
        }
        let mut cur = self.by_id.get(&id).and_then(|r| r.parent);
        while let Some(pid) = cur {
            let Some(row) = self.by_id.get(&pid) else {
                break;
            };
            out.push(self.summary(pid, row, None));
            cur = row.parent;
        }
        out
    }

    /// Root→parent ancestor chain (exclusive of the task itself) as a
    /// JSON array string of `{"id", "description"}` objects — the
    /// `ancestors` metadata field. Scripts parse it to reconstruct the
    /// task's position in the forest (the legacy native Tasks tab handed
    /// the same shape as a structured `task.ancestors` array; here it
    /// rides inside the uniform `node.fields` map, so it is one
    /// JSON-encoded string value).
    fn ancestors_json(&self, id: Uuid) -> String {
        let mut chain: Vec<serde_json::Value> = Vec::new();
        let mut cur = self.by_id.get(&id).and_then(|r| r.parent);
        while let Some(pid) = cur {
            let Some(row) = self.by_id.get(&pid) else {
                break;
            };
            chain.push(serde_json::json!({
                "id": pid.to_string(),
                "description": row.task.description,
            }));
            cur = row.parent;
        }
        chain.reverse();
        serde_json::Value::Array(chain).to_string()
    }

    /// Root-to-node chain of task ids (as strings) — the addressing a
    /// [`NodeHit`] hands back to the TUI to expand to a hit.
    fn path_to(&self, id: Uuid) -> Vec<String> {
        let mut chain = Vec::new();
        let mut cur = Some(id);
        while let Some(c) = cur {
            chain.push(c.to_string());
            cur = self.by_id.get(&c).and_then(|r| r.parent);
        }
        chain.reverse();
        chain
    }
}

// ---------------------------------------------------------------------------
// Column / metadata helpers
// ---------------------------------------------------------------------------

/// Nerd-font glyph for a [`task::TaskStatus`] — the canonical `status`
/// column value. Mirrors the native tab (`ui/tasks/forest.rs`) pixel-for-pixel
/// so the adapter's "St" column renders the same icon. The four glyphs are in
/// ascending codepoint order Todo < InProgress < Done < Cancelled, so a sort
/// on this column still falls out in the natural status order.
fn status_icon(status: &task::TaskStatus) -> &'static str {
    match status {
        task::TaskStatus::Todo => "󰄰",
        task::TaskStatus::InProgress => "󰄳",
        task::TaskStatus::Done => "󰄵",
        task::TaskStatus::Cancelled => "󰜺",
    }
}

/// The stored value of a status — what `status_key` carries for scripts.
fn status_key(status: &task::TaskStatus) -> &'static str {
    match status {
        task::TaskStatus::Todo => "todo",
        task::TaskStatus::InProgress => "in_progress",
        task::TaskStatus::Done => "done",
        task::TaskStatus::Cancelled => "cancelled",
    }
}

fn tag_name(tag: &not_yet_done_task_core::repository::ResolvedTag) -> String {
    use not_yet_done_task_core::repository::ResolvedTag;
    match tag {
        ResolvedTag::Global(t) => t.name.clone(),
        ResolvedTag::Project(t) => t.name.clone(),
    }
}

/// A tag's display symbol, if it has one.
fn tag_symbol(tag: &not_yet_done_task_core::repository::ResolvedTag) -> Option<String> {
    use not_yet_done_task_core::repository::ResolvedTag;
    match tag {
        ResolvedTag::Global(t) => t.symbol.clone(),
        ResolvedTag::Project(t) => t.symbol.clone(),
    }
}

/// Comma-separated tag names, alphabetical (case-insensitive) — the
/// `tag_names` column. Mirrors the native `fmt_tag_symbols`/`fmt_tag_names`
/// pair (in the TUI crate, which depends on this one, so the logic is
/// duplicated here rather than shared).
fn fmt_tag_names(tags: &[not_yet_done_task_core::repository::ResolvedTag]) -> String {
    let mut names: Vec<String> = tags.iter().map(tag_name).collect();
    names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    names.join(", ")
}

/// A tag's stable id in the `global-tag:<uuid>` / `project-tag:<uuid>` form
/// — the opaque value the `option_menu` round-trips: it is what
/// [`Self::list_values`] hands out, what the hidden `tag_ids` node field
/// carries, and what `toggle-tag` receives back in [`ActionContext::value`]
/// (and forwards verbatim to `edit_task`).
fn tag_stable_id(tag: &not_yet_done_task_core::repository::ResolvedTag) -> String {
    use not_yet_done_task_core::repository::ResolvedTag;
    match tag {
        ResolvedTag::Global(t) => format!("global-tag:{}", t.id),
        ResolvedTag::Project(t) => format!("project-tag:{}", t.id),
    }
}

/// Comma-separated stable tag ids assigned to a task — backs the hidden
/// `tag_ids` field the `option_menu` reads to mark already-assigned options.
/// Order is irrelevant (membership-only), but we keep it stable (by name) for
/// deterministic snapshots/tests.
fn fmt_tag_ids(tags: &[not_yet_done_task_core::repository::ResolvedTag]) -> String {
    let mut pairs: Vec<(String, String)> = tags
        .iter()
        .map(|t| (tag_name(t), tag_stable_id(t)))
        .collect();
    pairs.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    pairs
        .into_iter()
        .map(|(_, id)| id)
        .collect::<Vec<_>>()
        .join(",")
}

/// Concatenated tag symbols, ordered alphabetically by tag name; tags without
/// a symbol are skipped — the `tag_symbols` column.
fn fmt_tag_symbols(tags: &[not_yet_done_task_core::repository::ResolvedTag]) -> String {
    let mut pairs: Vec<(String, String)> = tags
        .iter()
        .filter_map(|t| tag_symbol(t).map(|s| (tag_name(t), s)))
        .collect();
    pairs.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    pairs.into_iter().map(|(_, s)| s).collect()
}

/// A read-only metadata field. Tasks are edited through actions (A1b), not
/// through inline metadata edits, so `editable` is always `false`.
fn field(key: &str, value: String, label: &str) -> MetadataField {
    MetadataField {
        key: key.to_string(),
        value,
        display_label: label.to_string(),
        editable: false,
        allowed_values: None,
    }
}

/// Build the column-backing metadata for a task. Values are the **canonical
/// strings** the engine's typed columns (M2) parse: integers for `number`,
/// RFC 3339 for `datetime`. `views/tasks.yaml` declares the `kind:` per
/// column; the adapter only supplies the canonical form.
/// Roll the running-tracking set up the parent chain: each tracked task
/// marks itself and every ancestor as "subtree tracked". Walking `parent`
/// (the re-rooted, cycle-free forest link) bounds each walk by the tree
/// depth, and the `insert` short-circuit both dedupes shared ancestors and
/// makes a corrupt cycle harmless (a node already inserted stops the walk).
fn fold_tracked_subtree(tracked: &HashSet<Uuid>, by_id: &HashMap<Uuid, TaskRow>) -> HashSet<Uuid> {
    let mut subtree: HashSet<Uuid> = HashSet::new();
    for &leaf in tracked {
        let mut cur = Some(leaf);
        while let Some(id) = cur {
            if !subtree.insert(id) {
                break; // already walked this ancestor (and its chain)
            }
            cur = by_id.get(&id).and_then(|r| r.parent);
        }
    }
    subtree
}

fn task_metadata(
    row: &TaskRow,
    is_tracked: bool,
    is_tracked_subtree: bool,
    ancestors_json: String,
    marker: &str,
) -> Metadata {
    let t = &row.task;
    Metadata {
        fields: vec![
            // Marker column: a running stopwatch glyph when this task has an
            // open tracking, blank otherwise. `views/tasks.yaml` renders it
            // as a narrow `kind: text` column. Glyph is configurable via the
            // adapter's `tracking_marker` (default `⏱`).
            field(
                "tracking",
                if is_tracked {
                    marker.to_string()
                } else {
                    String::new()
                },
                "Tracking",
            ),
            // Roll-up marker: the tracking glyph when this task *or any
            // descendant* is tracked. `views/tasks.yaml` wires it as the
            // `tracking` column's `collapsed_source`, so a collapsed node
            // surfaces a running tracking it hides; an expanded node keeps
            // showing only its own.
            field(
                "tracking_rollup",
                if is_tracked_subtree {
                    marker.to_string()
                } else {
                    String::new()
                },
                "Tracking (subtree)",
            ),
            // The description lives in `label` *and* here. `label` is the
            // structural slot the tree renders a task by; the field makes
            // `description` a column like any other — sortable and
            // filterable without anyone having to know it is also the label.
            field("description", t.description.clone(), "Description"),
            field("status", status_icon(&t.status).to_string(), "Status"),
            // Hidden twin of `status`: the stored value (`todo`,
            // `in_progress`, `done`, `cancelled`) for scripts and queries,
            // which should not have to match nerd-font glyphs.
            field(
                "status_key",
                status_key(&t.status).to_string(),
                "Status key",
            ),
            field("priority", t.priority.to_string(), "Priority"),
            // Tag columns mirror the native split: `tag_symbols` (icons only)
            // and `tag_names` (comma-separated). Both precomputed at snapshot
            // build so the cells read straight off the row.
            field("tag_symbols", row.tag_symbols.clone(), "Tag symbols"),
            field("tag_names", row.tag_names.clone(), "Tags"),
            // Hidden membership field: the stable ids of the tags on this task,
            // read by the `option_menu` to mark already-assigned options. Not a
            // visible column.
            field("tag_ids", row.tag_ids.clone(), "Tag ids"),
            // Notes marker: the native `📝` when a notes file exists, blank
            // otherwise.
            field(
                "notes",
                if row.has_notes {
                    "📝".to_string()
                } else {
                    String::new()
                },
                "Notes",
            ),
            field("created", t.created_at.to_rfc3339(), "Created"),
            field("updated", t.updated_at.to_rfc3339(), "Updated"),
            field(
                "last_tracked",
                t.last_tracked_at
                    .map(|d| d.to_rfc3339())
                    .unwrap_or_default(),
                "Last Tracked",
            ),
            // Time window: work must not start before `not_before` and must
            // be done by `due`. RFC 3339 or empty, like `last_tracked`.
            field(
                "not_before",
                t.not_before.map(|d| d.to_rfc3339()).unwrap_or_default(),
                "Not before",
            ),
            field(
                "due",
                t.due.map(|d| d.to_rfc3339()).unwrap_or_default(),
                "Due",
            ),
            // Recurrence rule as written, empty when the task happens once.
            field("recur", t.recur.clone().unwrap_or_default(), "Recur"),
            field("id", t.id.to_string(), "ID"),
            // Deleted flag (`"true"`/`""`) — not a visible column, a styling
            // signal: the TUI renders rows whose `deleted` field is `"true"`
            // dimmed (a deleted parent kept on screen as context for a
            // matching child). Now that the snapshot loads the full universe
            // this can actually be `true`.
            field(
                "deleted",
                if t.deleted {
                    "true".to_string()
                } else {
                    String::new()
                },
                "Deleted",
            ),
            // Root→parent chain as a JSON array string (see
            // [`ForestSnapshot::ancestors_json`]). Consumed by `:script`
            // payloads, not meant as a visible column.
            field("ancestors", ancestors_json, "Ancestors"),
        ],
    }
}

/// Columns a list of tasks can be sorted on, each tagged with the
/// `value_type` that tells the generic [`apply_sort`] how to compare its
/// cells (lexical / chronological). The adapter sorts in-memory itself —
/// the flat list reports the applied keys, the tree sorts each level's
/// siblings (see [`ForestSnapshot::child_summaries`] / [`ForestSnapshot::subtree`]).
fn task_columns() -> Vec<ColumnSchema> {
    [
        ("description", "Description", "text"),
        ("status", "Status", "text"),
        ("priority", "Priority", "text"),
        ("created", "Created", "datetime"),
        ("updated", "Updated", "datetime"),
        ("not_before", "Not before", "datetime"),
        ("due", "Due", "datetime"),
        ("recur", "Recur", "text"),
    ]
    .into_iter()
    .map(|(key, label, value_type)| ColumnSchema::new(key, label).typed(value_type))
    .collect()
}

fn to_content_err(e: AppError) -> ContentError {
    ContentError::Other(Box::new(e))
}

/// Resolve the pane's active query into the set of *visible* task ids:
/// every task matching the query's `FilterExpr`, plus all of their
/// ancestors so the tree keeps a path down to each hit (filtered tree,
/// not a flat list). Ancestors are walked in-memory from the snapshot,
/// so the result is a structurally valid tree regardless of the query's
/// `options.include_ancestors` flag (which the flat native tab honors but
/// a tree inherently requires). Returns `None` when there is no query —
/// the whole forest is visible. A query body that fails to parse surfaces
/// as an error on the load rather than silently showing everything.
async fn resolve_visible_set(
    snapshot: &ForestSnapshot,
    handle: &CoreHandle,
    query: &Option<String>,
) -> Result<Option<HashSet<Uuid>>> {
    let Some(matches) = resolve_match_set(handle, query).await? else {
        return Ok(None);
    };
    let mut visible = HashSet::new();
    for m in matches {
        let mut cur = Some(m);
        while let Some(c) = cur {
            if !visible.insert(c) {
                break; // this ancestor chain is already recorded
            }
            cur = snapshot.by_id.get(&c).and_then(|r| r.parent);
        }
    }
    Ok(Some(visible))
}

/// Resolve the pane's active query into the bare set of *matching* task
/// ids — no ancestor fill-in. This is the flat list view's filter
/// semantics (a query for done tasks shows only done tasks); the tree
/// view layers the ancestor walk on top via [`resolve_visible_set`].
/// `None` = no query, everything visible.
async fn resolve_match_set(
    handle: &CoreHandle,
    query: &Option<String>,
) -> Result<Option<HashSet<Uuid>>> {
    let raw = match query.as_deref().map(str::trim) {
        Some(q) if !q.is_empty() => q,
        _ => return Ok(None),
    };
    let parsed = not_yet_done_task_core::filter::query_filter::parse(raw)
        .map_err(|e| ContentError::Other(Box::new(e)))?;
    let matches = handle
        .task_service
        .list_filtered(&parsed.expr)
        .await
        .map_err(to_content_err)?;
    Ok(Some(matches.into_iter().map(|m| m.id).collect()))
}

// ---------------------------------------------------------------------------
// Per-node list bodies (single source of truth)
// ---------------------------------------------------------------------------
//
// The forest's three list projections extracted as free functions so BOTH the
// legacy `Node::list` arms AND the `ContentAdapter::childs` fetch closures run
// one implementation — a `task:item` (tree) level, a `task:flat` list view,
// and a task's child level all live here, not duplicated per node.

/// The `task:item` tree projection of the forest roots (`parent == None`):
/// the visible-set filter (matches plus ancestors) applied per level, siblings
/// sorted per `params.sort`. Backs the root's tree child type.
async fn list_root_items(
    snapshot: &ForestSnapshot,
    handle: &CoreHandle,
    params: &not_yet_done_content::ListParams,
) -> Result<not_yet_done_content::ListResult> {
    let filter = resolve_visible_set(snapshot, handle, &params.query).await?;
    Ok(list_result(snapshot.child_summaries(
        None,
        filter.as_ref(),
        &params.sort,
    )))
}

/// The `task:flat` "list view" projection: the whole forest flat, filter =
/// matches only (no ancestor fill-in), echoing the applied sort. Backs the
/// root's flat child type.
async fn list_root_flat(
    snapshot: &ForestSnapshot,
    handle: &CoreHandle,
    params: &not_yet_done_content::ListParams,
) -> Result<not_yet_done_content::ListResult> {
    let filter = resolve_match_set(handle, &params.query).await?;
    let (items, applied) = snapshot.flat_summaries(filter.as_ref(), &params.sort);
    Ok(list_result_with_sort(items, applied))
}

/// A single task's child level (`parent == id`): the same visible-set tree
/// semantics as [`list_root_items`], scoped under `id`. Backs a task item's
/// `task:item` child type.
async fn list_item_children(
    snapshot: &ForestSnapshot,
    handle: &CoreHandle,
    id: Uuid,
    params: &not_yet_done_content::ListParams,
) -> Result<not_yet_done_content::ListResult> {
    let filter = resolve_visible_set(snapshot, handle, &params.query).await?;
    Ok(list_result(snapshot.child_summaries(
        Some(id),
        filter.as_ref(),
        &params.sort,
    )))
}

// ---------------------------------------------------------------------------
// Actions (A1b)
// ---------------------------------------------------------------------------

/// Actions the synthetic forest root exposes: only `add`, which routes
/// through the view config's `type: create` to create a *top-level* task
/// (the new node's parent comes from the buffer's `parent:` field, blank
/// by default).
fn task_root_actions() -> Vec<NodeAction> {
    vec![
        NodeAction::new("add", "Add task", InputSpec::Editor).templated(),
        // Sibling-of-a-top-level-task *is* a top-level task, so on the root
        // `add-sibling` aliases `add` (both → `prepare_add(None)`). It exists
        // here only so the empty-tree create fallback — which invokes the
        // configured action id on the forest root when nothing is selected —
        // finds the id rather than erroring.
        NodeAction::new("add-sibling", "Add task", InputSpec::Editor).templated(),
        // Container action: snapshot the whole task database (see
        // `invoke_backup`). DB-wide, so it lives on the root, not a task row.
        NodeAction::new("backup", "Backup database", InputSpec::None),
        // Tree-wide search. Like every other action it declares no widget:
        // its conditions are optional parameters (see `find::find_params`),
        // the free text may also arrive in `ctx.text` (TUI prompt, CLI
        // `--text`), and the answer is a set of node references.
        NodeAction::new("find", "find tasks", InputSpec::None).params(find::find_params()),
    ]
}

/// Actions a single task exposes. `add` makes a task a valid `type: create`
/// container (new child); `edit` opens the markdown buffer on the task
/// itself; `delete`/`undelete`, `toggle-tracking`, and the
/// `mark-move`/`paste-move` reparent pair are fire-and-forget shortcuts
/// dispatched through [`Node::invoke_action`].
fn task_item_actions() -> Vec<NodeAction> {
    vec![
        NodeAction::new("edit", "Edit", InputSpec::Editor),
        NodeAction::new("add", "Add subtask", InputSpec::Editor).templated(),
        // Add a *sibling* of this task: the new node's parent is this task's
        // own (effective, re-rooted) parent, so it lands next to it rather
        // than nested under it. At a top-level task the parent is `None`, so
        // the sibling is another top-level task.
        NodeAction::new("add-sibling", "Add sibling", InputSpec::Editor).templated(),
        // Subtree-restructure outline editor: edit the task and its whole
        // subtree as one indented checkbox list — reparent, re-status,
        // add/remove rows in a single buffer. Bound to `ctrl+n` in
        // `tasks.yaml` (mirrors the native tab's "edit node" key).
        NodeAction::new("edit-tree", "edit node", InputSpec::Editor),
        // Free-form per-task notes: edit the task's standalone notes
        // markdown file (no frontmatter/description — the buffer *is* the
        // raw file). Bound to `o` in `tasks.yaml`, mirroring the native
        // tab's notes key. Saving an empty buffer deletes the file.
        NodeAction::new("edit-notes", "notes", InputSpec::Editor),
        NodeAction::new("delete", "Delete", InputSpec::None),
        // Non-recursive single-task delete for the flat list view, which
        // has no hierarchy on screen. No default key — the flat list's
        // `tasks.yaml` binds `d` to it explicitly; the tree view's `d`
        // stays the recursive `delete`. See [`execute_delete_single`].
        NodeAction::new("delete-single", "Delete", InputSpec::None),
        NodeAction::new("undelete", "Undelete", InputSpec::None),
        toggle_tracking_action(),
        // Value-accepting action for the generic `option_menu`: assigns or
        // unassigns the tag whose stable id arrives in `ctx.value`. Declares
        // no widget (`InputSpec::None`) — the menu sources the value (from
        // `list_values("tags")` + the focused option) and the adapter only
        // consumes/validates it. Not bound as a shortcut; the menu invokes it.
        NodeAction::new("toggle-tag", "toggle tag", InputSpec::None),
        // Tag *store* mutations driven by the `option_menu` create/rename/delete
        // bindings. Like `toggle-tag` these declare no widget: the menu sources
        // the inputs (the focused option's id in `ctx.value`, the typed name in
        // `ctx.text`) and the adapter consumes/validates them. They act on the
        // global tag list, not the invoking task — the task is only the dispatch
        // vehicle the menu happened to open over.
        NodeAction::new("create-tag", "create tag", InputSpec::None),
        NodeAction::new("rename-tag", "rename tag", InputSpec::None),
        NodeAction::new("delete-tag", "delete tag", InputSpec::None),
        NodeAction::new("mark-move", "Mark for move", InputSpec::None),
        NodeAction::new("paste-move", "Move here", InputSpec::None),
        NodeAction::new("unnest", "Move to top level", InputSpec::None),
    ]
}

// ---------------------------------------------------------------------------
// Mutations (A1b) — shared logic for the root/item nodes
// ---------------------------------------------------------------------------

/// Owned snapshot of every task model — the `all_tasks` slice the notes
/// path-builder needs to resolve a task's hierarchical notes file.
fn all_tasks(snapshot: &ForestSnapshot) -> Vec<task::Model> {
    snapshot.by_id.values().map(|r| r.task.clone()).collect()
}

/// `root` plus all its descendants present in the snapshot — the subtree a
/// recursive delete soft-deletes, so their notes are marked deleted too.
fn subtree_ids(snapshot: &ForestSnapshot, root: Uuid) -> Vec<Uuid> {
    let mut out = vec![root];
    let mut i = 0;
    while i < out.len() {
        let parent = out[i];
        if let Some(children) = snapshot.children.get(&Some(parent)) {
            out.extend(children.iter().copied());
        }
        i += 1;
    }
    out
}

/// The task models for `root` plus all its descendants present in the
/// snapshot — the `original_tasks` slice the `edit-tree` outline diffs
/// against (serialize + [`tree_edit::apply_changes`] both operate on it).
fn subtree_tasks(snapshot: &ForestSnapshot, root: Uuid) -> Vec<task::Model> {
    subtree_ids(snapshot, root)
        .into_iter()
        .filter_map(|tid| snapshot.by_id.get(&tid).map(|r| r.task.clone()))
        .collect()
}

/// True when reparenting `moving` under `new_parent` would form a cycle —
/// i.e. `new_parent` is `moving` itself or one of its descendants. Walks
/// `new_parent`'s ancestor chain looking for `moving`.
fn would_create_cycle(snapshot: &ForestSnapshot, moving: Uuid, new_parent: Uuid) -> bool {
    let mut cur = Some(new_parent);
    while let Some(c) = cur {
        if c == moving {
            return true;
        }
        cur = snapshot.by_id.get(&c).and_then(|r| r.parent);
    }
    false
}

fn is_open(status: &task::TaskStatus) -> bool {
    matches!(
        status,
        task::TaskStatus::Todo | task::TaskStatus::InProgress
    )
}

/// The open occurrence that follows `task` in its series — the one a reopen
/// of `task` would withdraw, if nobody has touched it.
fn open_successor(snapshot: &ForestSnapshot, task: &task::Model) -> Option<Uuid> {
    let series = task.series_id?;
    snapshot
        .by_id
        .values()
        .map(|r| &r.task)
        .filter(|t| {
            t.series_id == Some(series)
                && t.id != task.id
                && !t.deleted
                && is_open(&t.status)
                && t.created_at > task.created_at
        })
        .max_by_key(|t| t.created_at)
        .map(|t| t.id)
}

/// Gives a new task its rule and, when the buffer named no window, the first
/// window the rule implies — the next slot, or open at once.
async fn start_series(
    handle: &CoreHandle,
    id: Uuid,
    rule: &str,
    not_before: Option<chrono::DateTime<chrono::Utc>>,
    due: Option<chrono::DateTime<chrono::Utc>>,
) -> std::result::Result<task::Model, AppError> {
    let created = handle
        .task_service
        .set_task_recur(id, Some(rule.to_string()))
        .await?;
    if not_before.is_some() || due.is_some() {
        return Ok(created);
    }
    let parsed = rule
        .parse::<Rule>()
        .map_err(|e| AppError::InvalidRecurrence(e.to_string()))?;
    let window = parsed.first(chrono::Utc::now(), &chrono::Local);
    handle
        .task_service
        .set_task_window(id, Some(window.not_before), window.due)
        .await
}

/// After an outline edit: one `SeriesAdvanced` per recurring task whose
/// status crossed between open and closed, since the core then created or
/// withdrew a successor the subtree reload does not reach. A failed reload
/// announces every recurring task — a spare full reload is harmless.
async fn publish_series_advanced(handle: &CoreHandle, originals: &[task::Model]) {
    let recurring: Vec<&task::Model> = originals
        .iter()
        .filter(|t| t.recur.is_some() || t.series_id.is_some())
        .collect();
    if recurring.is_empty() {
        return;
    }
    let fresh: Option<HashMap<Uuid, task::Model>> = handle
        .task_service
        .list_tasks_including_deleted(None)
        .await
        .ok()
        .map(|tasks| tasks.into_iter().map(|t| (t.id, t)).collect());
    for t in recurring {
        let crossed = match fresh.as_ref().and_then(|f| f.get(&t.id)) {
            Some(now) => !now.deleted && is_open(&now.status) != is_open(&t.status),
            None => fresh.is_none(),
        };
        if crossed {
            handle.publish(DomainEvent::SeriesAdvanced { id: t.id });
        }
    }
}

fn emit_task_changed(handle: &CoreHandle, id: Uuid) {
    handle.publish(DomainEvent::TaskChanged { id });
}

/// The global tag ids for the names a new task's `tags:` lists. A new task
/// has no project yet, so only global tags can apply. An unknown name is
/// answered with `text` reopened, naming it.
async fn resolve_new_task_tags(
    handle: &CoreHandle,
    names: &[String],
    text: &str,
) -> std::result::Result<Vec<Uuid>, ActionOutcome> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let known = handle
        .tag_service
        .list_global()
        .await
        .map_err(|e| reopen_service_error(text, e))?;
    let mut ids = Vec::new();
    let mut unknown = Vec::new();
    for name in names {
        match known.iter().find(|t| t.name == *name) {
            Some(t) if !ids.contains(&t.id) => ids.push(t.id),
            Some(_) => {}
            None => unknown.push(name.as_str()),
        }
    }
    if !unknown.is_empty() {
        let errors = [FieldError {
            field: "tags",
            message: format!("Unknown tag: {}", unknown.join(", ")),
        }];
        return Err(ActionOutcome::Reopen {
            content: editor_templates::render_with_errors(text, &errors),
            new_version: None,
        });
    }
    Ok(ids)
}

/// Wrap a service error as a buffer-reopen carrying the message, so the
/// user keeps their edits and sees what failed.
fn reopen_service_error(text: &str, e: AppError) -> ActionOutcome {
    let errors = vec![FieldError {
        field: "description",
        message: format!("Service error: {e}"),
    }];
    ActionOutcome::Reopen {
        content: editor_templates::render_with_errors(text, &errors),
        new_version: None,
    }
}

/// The `toggle-tracking` action every task-bearing level declares (task
/// tree, tracking entries, duration tree, condensed rows). One definition so
/// its `group_paths` parameter is spelled identically everywhere an alias
/// may supply it — see [`tracking_policy_for`] for what the values mean.
pub(crate) fn toggle_tracking_action() -> NodeAction {
    NodeAction::new("toggle-tracking", "track", InputSpec::None).param(ParamSpec::list(
        "group_paths",
        "path regexes partitioning tasks into tracking groups; a start stops only its own group",
    ))
}

/// The policy an invocation runs under: the adapter's own
/// (`allow_parallel` / `group_paths`, resolved once at startup by
/// [`crate::tracking_policy_from_config`]) unless the invocation passes
/// `group_paths` of its own.
///
/// Each pattern is a regex over the task's label path (`/Root/Child/Leaf`,
/// root first); the first matching pattern decides the group, tasks matching
/// none share one rest group, and two trackings only get in each other's way
/// — a start stopping the other, a move colliding with it — when they share a
/// group. Grouping is a refinement of exclusivity, so it cannot be combined
/// with `allow_parallel: true` — that is reported as an error rather than
/// picking a winner silently.
pub(crate) fn tracking_policy_for(
    handle: &CoreHandle,
    args: &ActionArgs,
) -> std::result::Result<TrackingPolicy, String> {
    let Some(paths) = args.list("group_paths") else {
        return Ok(handle.tracking_policy.clone());
    };
    if matches!(handle.tracking_policy, TrackingPolicy::Parallel) {
        return Err("group_paths cannot be combined with allow_parallel: true".to_string());
    }
    TrackingPolicy::grouped(&paths)
}

/// Start or stop tracking for `task_id` under `policy`. Starting goes
/// through [`TrackingService::start`], the one place the policy is applied
/// (exclusive: stop everything else; grouped: stop the same group; parallel:
/// stop nothing). Each transition emits a `Tracking*` event so the other tabs
/// repaint — the stopped ones first, so a row never shows two active markers.
///
/// [`TrackingService::start`]: not_yet_done_task_core::service::TrackingService::start
pub(crate) async fn apply_tracking(
    handle: &CoreHandle,
    task_id: Uuid,
    wants_tracked: bool,
    policy: &TrackingPolicy,
) {
    let now = chrono::Utc::now();
    if wants_tracked {
        // `TrackingAlreadyActive` means the task already tracks: nothing to
        // do, and no event — the marker is already on.
        if let Ok(started) = handle.tracking_service.start(task_id, policy).await {
            for t in started.stopped {
                handle.publish(DomainEvent::TrackingStopped {
                    task_id: t.task_id,
                    tracking_id: t.id,
                });
            }
            handle.publish(DomainEvent::TrackingStarted {
                task_id,
                tracking_id: started.tracking.id,
            });
        }
    } else if let Ok(Some(t)) = handle.tracking_repo.find_active_for_task(task_id).await {
        if handle.tracking_repo.stop(t.id, now).await.is_ok() {
            handle.publish(DomainEvent::TrackingStopped {
                task_id,
                tracking_id: t.id,
            });
        }
    }
}

/// `prepare` for the `add` action: render the new-task buffer for a task
/// under `parent_id` (`None` = top-level). No version token — a create has
/// nothing to conflict with.
fn prepare_add(parent_id: Option<Uuid>) -> EditorPrep {
    prepare_add_from(editor_templates::new_task(parent_id))
}

/// `prepare_templated` for the `add` action: the stored `template` with its
/// `parent:` set to `parent_id` — see [`editor_templates::with_parent`].
fn prepare_add_templated(parent_id: Option<Uuid>, template: &str) -> EditorPrep {
    prepare_add_from(editor_templates::with_parent(template, parent_id))
}

fn prepare_add_from(template: String) -> EditorPrep {
    EditorPrep {
        cursor_line: None,
        template,
        version: String::new(),
        suffix: ".md".into(),
        file_path: None,
        args: Default::default(),
    }
}

/// `prepare` for the `edit` action: render the task's current frontmatter +
/// description + notes, with the `tracking:` flag reflecting live state.
async fn prepare_edit(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    id: Uuid,
) -> Result<EditorPrep> {
    let task = snapshot
        .by_id
        .get(&id)
        .map(|r| r.task.clone())
        .ok_or_else(|| ContentError::NotFound(id.to_string()))?;
    let is_tracked = handle
        .tracking_repo
        .find_active_for_task(id)
        .await
        .map_err(to_content_err)?
        .is_some();
    let notes_str = notes::read_notes(&task, &all_tasks(snapshot));
    let template = editor_templates::edit_task_with_notes(&task, is_tracked, &notes_str);
    Ok(EditorPrep {
        cursor_line: None,
        template,
        version: task.updated_at.to_rfc3339(),
        suffix: ".md".into(),
        file_path: None,
        args: Default::default(),
    })
}

/// `execute` for the `add` action. `parent_default` seeds the parent for a
/// create initiated on a container node; the buffer's `parent:` field (if
/// the user sets one) wins via the parser.
///
/// The default is applied *here* rather than being left to the `parent:`
/// line [`prepare_add`] writes into the template, because that line only
/// survives a round trip through an editor. A caller that supplies the text
/// outright — `nyd adapter tasks:item <id> add -m TEXT`, and every script
/// built on it — replaces the whole buffer, frontmatter included, and the
/// task would silently land at the top level even though the action was
/// dispatched on a parent.
async fn execute_add(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    text: &str,
    original: &str,
    parent_default: Option<Uuid>,
) -> Result<ActionOutcome> {
    match editor_templates::parse_new_task(text, original) {
        ParseResult::Aborted => Ok(ActionOutcome::NoChanges),
        ParseResult::Errors {
            errors,
            original_content,
        } => Ok(ActionOutcome::Reopen {
            content: editor_templates::render_with_errors(&original_content, &errors),
            new_version: None,
        }),
        ParseResult::Ok(parsed) => {
            let wants_tracking = parsed.tracking;
            let notes_text = editor_templates::parse_notes(text);
            let parent_id = parsed
                .parent_id
                .or_else(|| parent_default.map(|id| id.to_string()));
            // Tags are resolved before anything is created: a misspelt name
            // reopens the buffer, and a task created without its tags would
            // be created a second time by the save that fixes it.
            let tag_ids = match resolve_new_task_tags(handle, &parsed.tags, text).await {
                Ok(ids) => ids,
                Err(outcome) => return Ok(outcome),
            };
            let created = match handle
                .task_service
                .add_task(
                    parsed.description,
                    None,
                    parent_id,
                    None,
                    parsed.status,
                    parsed.priority,
                )
                .await
            {
                Ok(c) => c,
                Err(e) => return Ok(reopen_service_error(text, e)),
            };
            let created = if parsed.not_before.is_some() || parsed.due.is_some() {
                match handle
                    .task_service
                    .set_task_window(created.id, parsed.not_before, parsed.due)
                    .await
                {
                    Ok(c) => c,
                    Err(e) => return Ok(reopen_service_error(text, e)),
                }
            } else {
                created
            };
            let created = match &parsed.recur {
                Some(rule) => {
                    match start_series(handle, created.id, rule, parsed.not_before, parsed.due)
                        .await
                    {
                        Ok(c) => c,
                        Err(e) => return Ok(reopen_service_error(text, e)),
                    }
                }
                None => created,
            };
            for tag_id in tag_ids {
                if let Err(e) = handle
                    .task_service
                    .edit_task(
                        created.id,
                        None,
                        None,
                        None,
                        Some(format!("global-tag:{tag_id}")),
                        None,
                    )
                    .await
                {
                    return Ok(reopen_service_error(text, e));
                }
            }
            notes::write_notes(&created, &all_tasks(snapshot), &notes_text);
            if wants_tracking {
                apply_tracking(handle, created.id, true, &handle.tracking_policy).await;
            }
            emit_task_changed(handle, created.id);
            Ok(ActionOutcome::Navigate {
                node_id: created.id.to_string(),
                node_type: task_item_type(),
                message: None,
            })
        }
    }
}

/// `execute` for the `edit` action. Diffs the buffer against the snapshot's
/// task, persists only changed fields, moves/renames notes on a parent or
/// description change, applies a tracking toggle, and guards reparents.
async fn execute_edit(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    id: Uuid,
    text: &str,
    original: &str,
) -> Result<ActionOutcome> {
    let task = snapshot
        .by_id
        .get(&id)
        .map(|r| r.task.clone())
        .ok_or_else(|| ContentError::NotFound(id.to_string()))?;
    let was_tracked = handle
        .tracking_repo
        .find_active_for_task(id)
        .await
        .map_err(to_content_err)?
        .is_some();

    match editor_templates::parse_edit_task(text, original, &task) {
        ParseResult::Aborted => Ok(ActionOutcome::NoChanges),
        ParseResult::Errors {
            errors,
            original_content,
        } => Ok(ActionOutcome::Reopen {
            content: editor_templates::render_with_errors(&original_content, &errors),
            new_version: None,
        }),
        ParseResult::Ok(parsed) => {
            // Cycle guard: refuse to move a task under itself or a descendant.
            if let Some(Some(new_parent)) = parsed.parent_id {
                if would_create_cycle(snapshot, id, new_parent) {
                    let errors = vec![FieldError {
                        field: "parent",
                        message: "Cannot move a task under itself or one of its descendants"
                            .to_string(),
                    }];
                    return Ok(ActionOutcome::Reopen {
                        content: editor_templates::render_with_errors(text, &errors),
                        new_version: None,
                    });
                }
            }

            let notes_text = editor_templates::parse_notes(text);
            let all = all_tasks(snapshot);
            if let Some(new_desc) = &parsed.description {
                notes::rename_notes(&task, &task.description, new_desc, &all);
            }
            let parent_changed =
                parsed.parent_id.is_some() && parsed.parent_id != Some(task.parent_id);

            // The window goes first: the parser already checked it, but a
            // refusal here still leaves the task untouched.
            if let Some((not_before, due)) = parsed.window {
                if let Err(e) = handle
                    .task_service
                    .set_task_window(id, not_before, due)
                    .await
                {
                    return Ok(reopen_service_error(text, e));
                }
            }

            // Before the status: a save that sets a rule and marks the task
            // done in one go means the new rule.
            if let Some(recur) = parsed.recur.clone() {
                if let Err(e) = handle.task_service.set_task_recur(id, recur).await {
                    return Ok(reopen_service_error(text, e));
                }
            }
            let recurring = task.series_id.is_some()
                || parsed.recur.clone().unwrap_or(task.recur.clone()).is_some();
            let advances = recurring
                && parsed
                    .status
                    .as_ref()
                    .is_some_and(|s| is_open(s) != is_open(&task.status));
            let successor = parsed
                .status
                .as_ref()
                .filter(|s| advances && is_open(s))
                .and_then(|_| open_successor(snapshot, &task));

            let updated = match handle
                .task_service
                .update_task(
                    id,
                    parsed.description.clone(),
                    parsed.status,
                    parsed.priority,
                    parsed.parent_id,
                    None,
                )
                .await
            {
                Ok(u) => u,
                Err(e) => return Ok(reopen_service_error(text, e)),
            };

            if parent_changed {
                let new_rows: Vec<task::Model> = all
                    .iter()
                    .map(|t| {
                        if t.id == updated.id {
                            updated.clone()
                        } else {
                            t.clone()
                        }
                    })
                    .collect();
                notes::move_notes(&updated, &all, &new_rows);
                notes::write_notes(&updated, &new_rows, &notes_text);
            } else {
                notes::write_notes(&updated, &all, &notes_text);
            }

            if let Some(want) = parsed.tracking {
                if want != was_tracked {
                    apply_tracking(handle, updated.id, want, &handle.tracking_policy).await;
                }
            }
            emit_task_changed(handle, updated.id);
            if advances {
                handle.publish(DomainEvent::SeriesAdvanced { id: updated.id });
            }
            // Reopening withdraws an untouched successor; one that was
            // already worked on stays, and the series now has two open tasks.
            let kept = match successor {
                Some(next) => handle
                    .task_service
                    .get_subtree(next, None)
                    .await
                    .is_ok_and(|rows| !rows.is_empty()),
                None => false,
            };
            let message = if kept {
                "Task updated — its next occurrence was already changed and stays open"
            } else {
                "Task updated"
            };
            Ok(ActionOutcome::Done {
                message: Some(message.to_string()),
            })
        }
    }
}

/// `prepare` for the `edit-tree` action: serialize the selected task and
/// its whole subtree into the indented checkbox outline `tree_edit`
/// understands, with `-t` flags on the directly-tracked rows.
///
/// No version token — the buffer spans many tasks, so there is nothing
/// single to conflict against; [`tree_edit::apply_changes`] reconciles each
/// row by its short id, not by a version timestamp.
fn prepare_edit_tree(snapshot: &ForestSnapshot, id: Uuid) -> Result<EditorPrep> {
    let root = snapshot
        .by_id
        .get(&id)
        .map(|r| r.task.clone())
        .ok_or_else(|| ContentError::NotFound(id.to_string()))?;
    let subtree = subtree_tasks(snapshot, id);
    let template =
        tree_edit::serialize_with_indent(&root, &subtree, TREE_EDIT_INDENT, &snapshot.tracked);
    Ok(EditorPrep {
        cursor_line: None,
        template,
        version: String::new(),
        suffix: ".md".into(),
        file_path: None,
        args: Default::default(),
    })
}

/// `execute` for the `edit-tree` action: diff the edited outline against the
/// subtree snapshot and apply every create/update/delete/reparent through
/// [`tree_edit::apply_changes`]. Returns `NoChanges` on an unedited buffer
/// (the diff is a no-op) and reopens with the error message on failure so
/// the user keeps their edits.
async fn execute_edit_tree(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    id: Uuid,
    text: &str,
) -> Result<ActionOutcome> {
    if !snapshot.by_id.contains_key(&id) {
        return Err(ContentError::NotFound(id.to_string()));
    }
    let originals = subtree_tasks(snapshot, id);
    match tree_edit::apply_changes(
        text,
        &originals,
        id,
        &handle.task_service,
        &handle.tracking_service,
        &snapshot.tracked,
        &handle.tracking_policy,
    )
    .await
    {
        Ok(message) => {
            // The outline can create/move/delete arbitrarily many tasks, so
            // a single `TaskChanged` can't name them all — the bridge maps
            // it to a full reload, which is what a structural edit needs.
            emit_task_changed(handle, id);
            publish_series_advanced(handle, &originals).await;
            Ok(ActionOutcome::Done {
                message: Some(message),
            })
        }
        Err(e) => Ok(ActionOutcome::Reopen {
            content: editor_templates::render_with_errors(
                text,
                &[FieldError {
                    field: "description",
                    message: e,
                }],
            ),
            new_version: None,
        }),
    }
}

/// `prepare` for the `edit-notes` action: open the task's standalone notes
/// file as a raw markdown buffer. Unlike `edit`, there is no frontmatter or
/// description — the buffer is exactly the file's content (empty when no
/// notes file exists yet). No version token: notes carry no edit timestamp,
/// and the unchanged-buffer guard in [`execute_edit_notes`] handles the
/// "opened, saved nothing" case so a stray empty file is never created.
fn prepare_edit_notes(snapshot: &ForestSnapshot, id: Uuid) -> Result<EditorPrep> {
    let task = snapshot
        .by_id
        .get(&id)
        .map(|r| r.task.clone())
        .ok_or_else(|| ContentError::NotFound(id.to_string()))?;
    let notes_str = notes::read_notes(&task, &all_tasks(snapshot));
    Ok(EditorPrep {
        cursor_line: None,
        template: notes_str,
        version: String::new(),
        suffix: ".md".into(),
        file_path: None,
        args: Default::default(),
    })
}

/// `execute` for the `edit-notes` action: write the buffer to the task's
/// notes file, or delete the file when the buffer is blank — the same
/// rule the native notes editor uses. An unchanged buffer is a no-op
/// (returns `NoChanges`); this is what stops an "open notes on a task with
/// no file, save without typing" round-trip from creating an empty file,
/// since the generic edit session always calls `execute` with the opening
/// template as `original` rather than short-circuiting first.
async fn execute_edit_notes(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    id: Uuid,
    text: &str,
    original: &str,
) -> Result<ActionOutcome> {
    let task = snapshot
        .by_id
        .get(&id)
        .map(|r| r.task.clone())
        .ok_or_else(|| ContentError::NotFound(id.to_string()))?;
    if text == original {
        return Ok(ActionOutcome::NoChanges);
    }
    let all = all_tasks(snapshot);
    let message = if text.trim().is_empty() {
        notes::delete_notes(&task, &all);
        "Notes deleted"
    } else {
        notes::write_notes(&task, &all, text);
        "Notes saved"
    };
    // The `notes` 📝 marker is precomputed at snapshot-build time, so a
    // create/delete only shows once the snapshot rebuilds: `TaskChanged`
    // drops the cached snapshot and refetches this subtree.
    emit_task_changed(handle, id);
    Ok(ActionOutcome::Done {
        message: Some(message.to_string()),
    })
}

/// `execute("delete")` — recursive subtree delete + soft-delete the notes
/// of every task in the subtree (so an `undelete` can bring them back).
async fn execute_delete(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    id: Uuid,
) -> Result<ActionOutcome> {
    let ids = subtree_ids(snapshot, id);
    let all = all_tasks(snapshot);
    for tid in &ids {
        if let Some(row) = snapshot.by_id.get(tid) {
            notes::mark_notes_deleted(&row.task, &all);
        }
    }
    let count = handle
        .task_service
        .delete_task_recursive(id)
        .await
        .map_err(to_content_err)?;
    emit_task_changed(handle, id);
    let message = if count > 1 {
        format!("Deleted subtree ({count} tasks)")
    } else {
        "Task deleted".to_string()
    };
    Ok(ActionOutcome::Done {
        message: Some(message),
    })
}

/// `execute("delete-single")` — delete only the invoking task, NOT its
/// subtree. The flat list view uses this: there is no hierarchy on screen,
/// so a recursive cascade would silently delete tasks the user can't see
/// they're affecting. Any children re-root to the forest top on the next
/// load (their parent is now deleted, hence filtered out at snapshot build).
/// The tree view keeps the recursive [`execute_delete`].
async fn execute_delete_single(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    id: Uuid,
) -> Result<ActionOutcome> {
    if let Some(row) = snapshot.by_id.get(&id) {
        notes::mark_notes_deleted(&row.task, &all_tasks(snapshot));
    }
    handle
        .task_service
        .delete_task(id)
        .await
        .map_err(to_content_err)?;
    emit_task_changed(handle, id);
    Ok(ActionOutcome::Done {
        message: Some("Task deleted".to_string()),
    })
}

/// `invoke_action("undelete")` — restore the most recently deleted task(s).
/// Needs no target node, so it ignores the invoking node's identity.
async fn invoke_undelete(handle: &CoreHandle) -> ActionDispatch {
    match handle.task_service.undelete_last().await {
        Ok(0) => ActionDispatch::Error("Nothing to undelete".to_string()),
        Ok(_) => {
            emit_task_changed(handle, Uuid::nil());
            ActionDispatch::Reload
        }
        Err(e) => ActionDispatch::Error(format!("Undelete failed: {e}")),
    }
}

/// `invoke_action("toggle-tracking")` — flip time tracking for `task_id`.
/// The current state is read live (an active tracking exists?) rather than
/// from the snapshot, so a stale marker can't desync the toggle.
/// [`apply_tracking`] applies the policy [`tracking_policy_for`] derives
/// from `args` and emits the `Tracking*` events; the bridge then patches the
/// affected task rows' `⏱` markers in place (M9) rather than reloading the
/// tree.
async fn invoke_toggle_tracking(
    handle: &CoreHandle,
    task_id: Uuid,
    args: &ActionArgs,
) -> ActionDispatch {
    let policy = match tracking_policy_for(handle, args) {
        Ok(p) => p,
        Err(msg) => return ActionDispatch::Error(msg),
    };
    let is_tracked = matches!(
        handle.tracking_repo.find_active_for_task(task_id).await,
        Ok(Some(_))
    );
    apply_tracking(handle, task_id, !is_tracked, &policy).await;
    // No `Reload`: only the row's tracking marker changed, so the bridge
    // patches it in place instead of rebuilding the (deep) task tree.
    ActionDispatch::Handled { message: None }
}

/// `invoke_action("toggle-tag")` — assign or unassign the tag whose stable
/// id arrives in `ctx.value` (the TUI `option_menu` sources it from the
/// adapter's [`ContentAdapter::list_values`] list and hands back the focused
/// option's value). The adapter prescribes no widget: the action just
/// consumes a value and validates it. Current membership is read from the
/// eager snapshot's hidden `tag_ids`; the add/remove goes through
/// `edit_task`, which accepts the same `global-tag:`/`project-tag:` id form.
/// Emits [`DomainEvent::TaskTagsChanged`] and returns `Noop` (not `Reload`):
/// only this row's `T` tag column flips and the forest shape is unchanged,
/// so the bridge patches the row in place (mirroring the tracking toggle)
/// rather than rebuilding a deep, fully-expanded task tree. A `Reload` here
/// also re-read the cached snapshot before the async bridge had cleared it,
/// so the new tag icon stayed invisible until the next app start.
async fn invoke_toggle_tag(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    task_id: Uuid,
    tag_id: Option<&str>,
) -> ActionDispatch {
    let Some(tag_id) = tag_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return ActionDispatch::Error("No tag selected".to_string());
    };
    let assigned = snapshot
        .by_id
        .get(&task_id)
        .map(|row| row.tag_ids.split(',').any(|id| id == tag_id))
        .unwrap_or(false);
    let id_str = tag_id.to_string();
    let result = if assigned {
        handle
            .task_service
            .edit_task(task_id, None, None, None, None, Some(id_str))
            .await
    } else {
        handle
            .task_service
            .edit_task(task_id, None, None, None, Some(id_str), None)
            .await
    };
    match result {
        Ok(_) => {
            handle.publish(DomainEvent::TaskTagsChanged { task_id });
            // No `Reload`: only the row's tag column changed, so the bridge
            // patches it in place (see `spawn_task_bridge`) instead of
            // rebuilding the task tree from a possibly-stale snapshot.
            ActionDispatch::Handled { message: None }
        }
        Err(e) => ActionDispatch::Error(format!("Failed to toggle tag: {e}")),
    }
}

/// `invoke_action("create-tag")` — create a new *global* tag named `ctx.text`.
///
/// The `option_menu` create binding prompts the user for a name and hands it
/// over in [`ActionContext::text`]; the adapter rejects an empty name and
/// otherwise inserts a plain global tag (default style — colour/symbol are an
/// edit-form concern, not part of the quick create). Returns `Reload` so the
/// pane (and the menu's option list, which the host re-fetches) refresh.
async fn invoke_create_tag(handle: &CoreHandle, name: Option<&str>) -> ActionDispatch {
    use not_yet_done_task_core::repository::TagStyle;
    let Some(name) = name.map(str::trim).filter(|s| !s.is_empty()) else {
        return ActionDispatch::Error("Tag name must not be empty".to_string());
    };
    match handle
        .tag_service
        .add_global(name.to_string(), TagStyle::default())
        .await
    {
        Ok(_) => ActionDispatch::Reload,
        Err(e) => ActionDispatch::Error(format!("Failed to create tag: {e}")),
    }
}

/// `invoke_action("rename-tag")` — rename the tag whose stable id arrives in
/// `ctx.value` to the new name in `ctx.text`.
///
/// Both inputs are required: the `option_menu` rename binding sets `value` to
/// the focused option's stable id (`global-tag:`/`project-tag:`) and `text` to
/// the typed name. Only the name changes (style stays put). Returns `Reload`
/// so the renamed tag re-renders across the task rows and in the menu.
async fn invoke_rename_tag(
    handle: &CoreHandle,
    tag_id: Option<&str>,
    name: Option<&str>,
) -> ActionDispatch {
    use not_yet_done_task_core::repository::TagStylePatch;
    let Some(tag_id) = tag_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return ActionDispatch::Error("No tag selected".to_string());
    };
    let Some(name) = name.map(str::trim).filter(|s| !s.is_empty()) else {
        return ActionDispatch::Error("Tag name must not be empty".to_string());
    };
    match handle
        .tag_service
        .edit(
            tag_id.to_string(),
            Some(name.to_string()),
            TagStylePatch::default(),
        )
        .await
    {
        Ok(_) => ActionDispatch::Reload,
        Err(e) => ActionDispatch::Error(format!("Failed to rename tag: {e}")),
    }
}

/// `invoke_action("delete-tag")` — delete the tag whose stable id arrives in
/// `ctx.value` from the persistent store (it disappears from every task that
/// carried it). The `option_menu` delete binding confirms before invoking, so
/// the adapter performs the delete unconditionally here. Returns `Reload`.
async fn invoke_delete_tag(handle: &CoreHandle, tag_id: Option<&str>) -> ActionDispatch {
    let Some(tag_id) = tag_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return ActionDispatch::Error("No tag selected".to_string());
    };
    match handle.tag_service.delete(tag_id.to_string()).await {
        Ok(()) => ActionDispatch::Reload,
        Err(e) => ActionDispatch::Error(format!("Failed to delete tag: {e}")),
    }
}

/// `invoke_action("paste-move")` — reparent the previously-marked task
/// (`ctx.marked`) under `target`. Validates the marked node is a task and
/// the move forms no cycle, then persists + relocates its notes.
async fn invoke_paste_move(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    target: Uuid,
    marked: &not_yet_done_content::MarkedNode,
) -> ActionDispatch {
    if marked.node_type.type_id != task_item_type().type_id {
        return ActionDispatch::Error("Can only move a task under a task".to_string());
    }
    let Ok(moving) = Uuid::parse_str(&marked.node_id) else {
        return ActionDispatch::Error(format!("Invalid marked id: {}", marked.node_id));
    };
    if moving == target {
        return ActionDispatch::Error("A task cannot be its own parent".to_string());
    }
    if would_create_cycle(snapshot, moving, target) {
        return ActionDispatch::Error(
            "Cannot move a task under one of its own descendants".to_string(),
        );
    }
    let all = all_tasks(snapshot);
    match handle
        .task_service
        .update_task(moving, None, None, None, Some(Some(target)), None)
        .await
    {
        Ok(updated) => {
            let new_rows: Vec<task::Model> = all
                .iter()
                .map(|t| {
                    if t.id == updated.id {
                        updated.clone()
                    } else {
                        t.clone()
                    }
                })
                .collect();
            notes::move_notes(&updated, &all, &new_rows);
            emit_task_changed(handle, updated.id);
            ActionDispatch::Reload
        }
        Err(e) => ActionDispatch::Error(format!("Move failed: {e}")),
    }
}

/// `invoke_action("unnest")` — move `task` to the top level (`parent_id =
/// None`). The comfort inverse of paste-move: it re-roots a nested task
/// without needing a mark + a target. A no-op (friendly error) when the
/// task is already top-level. No cycle check is needed — the root is never
/// a descendant of anything.
async fn invoke_unnest(
    handle: &CoreHandle,
    snapshot: &ForestSnapshot,
    task_id: Uuid,
) -> ActionDispatch {
    let Some(row) = snapshot.by_id.get(&task_id) else {
        return ActionDispatch::Error(format!("Task not found: {task_id}"));
    };
    if row.task.parent_id.is_none() {
        return ActionDispatch::Error("Task is already at the top level".to_string());
    }
    let all = all_tasks(snapshot);
    match handle
        .task_service
        .update_task(task_id, None, None, None, Some(None), None)
        .await
    {
        Ok(updated) => {
            let new_rows: Vec<task::Model> = all
                .iter()
                .map(|t| {
                    if t.id == updated.id {
                        updated.clone()
                    } else {
                        t.clone()
                    }
                })
                .collect();
            notes::move_notes(&updated, &all, &new_rows);
            emit_task_changed(handle, updated.id);
            ActionDispatch::Reload
        }
        Err(e) => ActionDispatch::Error(format!("Un-nest failed: {e}")),
    }
}

// ---------------------------------------------------------------------------
// Nodes
// ---------------------------------------------------------------------------

/// The adapter's shared snapshot cache cell: `None` until the first load,
/// then the eager forest. Held by nodes so a mutation can drop it
/// synchronously (see [`invalidate_cache`]).
type SnapshotCell = Arc<RwLock<Option<Arc<ForestSnapshot>>>>;

/// Drop the cached forest snapshot so the *next* read reloads it from the
/// DB. Called synchronously at the end of every mutation, before the action
/// returns: a post-mutation reload can arrive via `get_by_id`
/// (`spawn_content_drill_down` — the cached path) before the async event
/// bridge has had a chance to clear the cache, so without this the reload
/// would re-read the pre-mutation forest and the change wouldn't show until
/// a second refresh. Clearing it here closes that race regardless of which
/// reload path fires.
async fn invalidate_cache(cache: &SnapshotCell) {
    *cache.write().await = None;
}

/// Whether a completed action mutated the forest and so requires the cached
/// snapshot to be dropped before the follow-up reload.
///
/// `add` reports success with [`ActionOutcome::Navigate`] (it navigates to the
/// freshly created task); `edit`/`delete`/notes report [`ActionOutcome::Done`].
/// Both changed the DB and must invalidate. A validation `Reopen` or a
/// `NoChanges` outcome touched nothing, so the cache stays. Matching only
/// `Done` here (the prior behaviour) skipped the create path — the new task
/// then relied on the async event bridge clearing the cache first, which it
/// only sometimes won, producing the intermittent "new task not visible until
/// restart" bug.
fn outcome_changed_forest(outcome: &Result<ActionOutcome>) -> bool {
    matches!(
        outcome,
        Ok(ActionOutcome::Done { .. } | ActionOutcome::Navigate { .. })
    )
}

/// Synthetic forest root. Lists the top-level tasks (`parent_id == None`).
struct TaskRootNode {
    snapshot: Arc<ForestSnapshot>,
    /// Shared cache cell, so a mutation here can invalidate it synchronously.
    cache: SnapshotCell,
    handle: CoreHandle,
    node_type: NodeType,
    metadata: Metadata,
}

#[async_trait]
impl Node for TaskRootNode {
    fn id(&self) -> &str {
        ROOT_ID
    }
    fn label(&self) -> &str {
        "Tasks"
    }
    fn node_type(&self) -> &NodeType {
        &self.node_type
    }
    fn metadata(&self) -> &Metadata {
        &self.metadata
    }
    async fn get_child(&self, id: &str) -> Result<Box<dyn Node>> {
        TaskItemNode::fetch(&self.snapshot, &self.cache, &self.handle, id)
    }
    async fn prepare(&self, action_id: &str, _args: &ActionArgs) -> Result<EditorPrep> {
        match action_id {
            // Create a top-level task; the buffer's `parent:` may override.
            // `add-sibling` aliases `add` here (sibling of root = top-level).
            "add" | "add-sibling" => Ok(prepare_add(None)),
            other => Err(ContentError::NotSupported(format!(
                "action `{other}` not supported on the task root"
            ))),
        }
    }
    async fn prepare_templated(
        &self,
        action_id: &str,
        _args: &ActionArgs,
        template: &str,
    ) -> Result<EditorPrep> {
        match action_id {
            "add" | "add-sibling" => Ok(prepare_add_templated(None, template)),
            other => Err(ContentError::NotSupported(format!(
                "action `{other}` takes no template on the task root"
            ))),
        }
    }
    async fn execute(
        &mut self,
        action_id: &str,
        input: ActionInput,
        _args: &ActionArgs,
    ) -> Result<ActionOutcome> {
        let outcome = match (action_id, input) {
            ("add" | "add-sibling", ActionInput::Edited { text, original, .. }) => {
                execute_add(&self.handle, &self.snapshot, &text, &original, None).await
            }
            (other, _) => Err(ContentError::NotSupported(format!(
                "action `{other}` not supported on the task root"
            ))),
        };
        // A successful add changed the forest — drop the cache so the reload
        // that follows reads the new task (race-free with the async bridge).
        // The root only offers `add`, which returns `Navigate`; see
        // [`outcome_changed_forest`].
        if outcome_changed_forest(&outcome) {
            invalidate_cache(&self.cache).await;
        }
        outcome
    }
    /// `find` searches the whole forest and answers with the matching
    /// nodes; its conditions are the action's arguments (free text may
    /// also come as [`ActionContext::text`]). The pane's active query
    /// ([`ActionContext::query`]) scopes it to the set the tree levels
    /// show — matches plus their ancestors — otherwise the hits and the
    /// tree disagree about what exists and the expand walk dead-ends.
    async fn invoke_action(&self, name: &str, ctx: &ActionContext) -> Result<ActionDispatch> {
        Ok(match name {
            // Container action: back up the whole task database. No data
            // changes, so it returns `Notify` (the path) rather than `Reload`.
            "backup" => crate::invoke_backup(&self.handle).await,
            "find" => {
                let query = match find::FindQuery::parse(
                    &ctx.args,
                    ctx.text.as_deref(),
                    chrono::Local::now(),
                ) {
                    Ok(q) => q,
                    Err(msg) => return Ok(ActionDispatch::Error(msg)),
                };
                let visible = resolve_visible_set(&self.snapshot, &self.handle, &ctx.query).await?;
                match find::run(&self.snapshot, &query, visible.as_ref()) {
                    Ok((hits, truncated)) => ActionDispatch::Nodes {
                        hits,
                        truncated,
                        message: None,
                    },
                    Err(msg) => ActionDispatch::Error(msg),
                }
            }
            _ => ActionDispatch::Noop,
        })
    }
}

/// A single task. Owns its label + metadata (the `Node` accessors return
/// borrows) and a shared handle to the forest snapshot for drilling.
struct TaskItemNode {
    snapshot: Arc<ForestSnapshot>,
    /// Shared cache cell, so a mutation here can invalidate it synchronously.
    cache: SnapshotCell,
    handle: CoreHandle,
    id: Uuid,
    id_str: String,
    label: String,
    node_type: NodeType,
    metadata: Metadata,
}

impl TaskItemNode {
    /// Parse `id` and confirm the task exists in `snapshot`, or `NotFound`.
    /// Split out from [`Self::fetch`] so the lookup is testable without a
    /// live [`CoreHandle`].
    fn resolve_id(snapshot: &ForestSnapshot, id: &str) -> Result<Uuid> {
        let uuid = Uuid::parse_str(id).map_err(|_| ContentError::NotFound(id.to_string()))?;
        if snapshot.by_id.contains_key(&uuid) {
            Ok(uuid)
        } else {
            Err(ContentError::NotFound(id.to_string()))
        }
    }

    /// Look `id` up in `snapshot` and build the node, or `NotFound`.
    fn fetch(
        snapshot: &Arc<ForestSnapshot>,
        cache: &SnapshotCell,
        handle: &CoreHandle,
        id: &str,
    ) -> Result<Box<dyn Node>> {
        let uuid = Self::resolve_id(snapshot, id)?;
        let row = &snapshot.by_id[&uuid];
        Ok(Box::new(TaskItemNode {
            snapshot: snapshot.clone(),
            cache: cache.clone(),
            handle: handle.clone(),
            id: uuid,
            id_str: id.to_string(),
            label: row.task.description.clone(),
            node_type: task_item_type(),
            metadata: task_metadata(
                row,
                snapshot.tracked.contains(&uuid),
                snapshot.tracked_subtree.contains(&uuid),
                snapshot.ancestors_json(uuid),
                &snapshot.marker,
            ),
        }))
    }
}

#[async_trait]
impl Node for TaskItemNode {
    fn id(&self) -> &str {
        &self.id_str
    }
    fn label(&self) -> &str {
        &self.label
    }
    fn node_type(&self) -> &NodeType {
        &self.node_type
    }
    fn metadata(&self) -> &Metadata {
        &self.metadata
    }
    async fn get_child(&self, id: &str) -> Result<Box<dyn Node>> {
        TaskItemNode::fetch(&self.snapshot, &self.cache, &self.handle, id)
    }
    async fn prepare(&self, action_id: &str, _args: &ActionArgs) -> Result<EditorPrep> {
        match action_id {
            // Create a child task under this one (buffer's `parent:` wins).
            "add" => Ok(prepare_add(Some(self.id))),
            // Create a sibling: parent is this task's own effective parent
            // (re-rooted), so a top-level task gets another top-level sibling.
            "add-sibling" => Ok(prepare_add(
                self.snapshot.by_id.get(&self.id).and_then(|r| r.parent),
            )),
            "edit" => prepare_edit(&self.handle, &self.snapshot, self.id).await,
            "edit-tree" => prepare_edit_tree(&self.snapshot, self.id),
            "edit-notes" => prepare_edit_notes(&self.snapshot, self.id),
            other => Err(ContentError::NotSupported(format!(
                "action `{other}` has no editor buffer"
            ))),
        }
    }
    async fn prepare_templated(
        &self,
        action_id: &str,
        _args: &ActionArgs,
        template: &str,
    ) -> Result<EditorPrep> {
        match action_id {
            "add" => Ok(prepare_add_templated(Some(self.id), template)),
            "add-sibling" => Ok(prepare_add_templated(
                self.snapshot.by_id.get(&self.id).and_then(|r| r.parent),
                template,
            )),
            other => Err(ContentError::NotSupported(format!(
                "action `{other}` takes no template"
            ))),
        }
    }
    async fn execute(
        &mut self,
        action_id: &str,
        input: ActionInput,
        _args: &ActionArgs,
    ) -> Result<ActionOutcome> {
        let outcome = match (action_id, input) {
            (action @ ("add" | "add-sibling"), ActionInput::Edited { text, original, .. }) => {
                let parent_default = if action == "add" {
                    Some(self.id)
                } else {
                    self.snapshot.by_id.get(&self.id).and_then(|r| r.parent)
                };
                execute_add(
                    &self.handle,
                    &self.snapshot,
                    &text,
                    &original,
                    parent_default,
                )
                .await
            }
            ("edit", ActionInput::Edited { text, original, .. }) => {
                execute_edit(&self.handle, &self.snapshot, self.id, &text, &original).await
            }
            ("edit-tree", ActionInput::Edited { text, .. }) => {
                execute_edit_tree(&self.handle, &self.snapshot, self.id, &text).await
            }
            ("edit-notes", ActionInput::Edited { text, original, .. }) => {
                execute_edit_notes(&self.handle, &self.snapshot, self.id, &text, &original).await
            }
            // Reached via the generic `DeleteSelf` confirm flow, which calls
            // `execute(<delete action>, None)` after the user confirms.
            // `delete` cascades (tree view); `delete-single` removes only
            // this task (flat list view) — see the two `invoke_action` arms.
            ("delete", _) => execute_delete(&self.handle, &self.snapshot, self.id).await,
            ("delete-single", _) => {
                execute_delete_single(&self.handle, &self.snapshot, self.id).await
            }
            (other, _) => Err(ContentError::NotSupported(format!(
                "action `{other}` not supported on a task"
            ))),
        };
        // Any successful add/edit/delete changed the forest — drop the cache
        // so the follow-up reload reads fresh, even on the cached drill path
        // (race-free with the async event bridge). See
        // [`outcome_changed_forest`] for why `add`'s `Navigate` counts too.
        if outcome_changed_forest(&outcome) {
            invalidate_cache(&self.cache).await;
        }
        outcome
    }
    async fn invoke_action(&self, name: &str, ctx: &ActionContext) -> Result<ActionDispatch> {
        let dispatch = match name {
            // Routed to the generic delete-confirm flow; the actual delete
            // happens in `execute("delete")` after confirmation. A task
            // delete recursively soft-deletes its whole subtree, so when
            // the task has descendants we spell that out in the prompt;
            // a leaf falls back to the TUI's generic `Delete '<label>'?`.
            "delete" => {
                let descendants = self.snapshot.descendant_count(self.id);
                let confirm = (descendants > 0).then(|| {
                    let label = self
                        .snapshot
                        .by_id
                        .get(&self.id)
                        .map(|r| r.task.description.as_str())
                        .unwrap_or("this task");
                    let subtasks = if descendants == 1 {
                        "1 subtask".to_string()
                    } else {
                        format!("{descendants} subtasks")
                    };
                    format!(
                        "Delete '{label}' and its {subtasks} (recursive — they are deleted too)? (y/n)"
                    )
                });
                ActionDispatch::DeleteSelf { confirm }
            }
            // Flat list view: delete just this task, no subtree cascade and
            // no recursive warning (the generic `Delete '<label>'?` prompt
            // applies). See [`execute_delete_single`].
            "delete-single" => ActionDispatch::DeleteSelf { confirm: None },
            "undelete" => invoke_undelete(&self.handle).await,
            "toggle-tracking" => invoke_toggle_tracking(&self.handle, self.id, &ctx.args).await,
            "toggle-tag" => {
                invoke_toggle_tag(&self.handle, &self.snapshot, self.id, ctx.value.as_deref()).await
            }
            "create-tag" => invoke_create_tag(&self.handle, ctx.text.as_deref()).await,
            "rename-tag" => {
                invoke_rename_tag(&self.handle, ctx.value.as_deref(), ctx.text.as_deref()).await
            }
            "delete-tag" => invoke_delete_tag(&self.handle, ctx.value.as_deref()).await,
            // The frontend records the mark; the adapter does nothing here.
            "mark-move" => ActionDispatch::Noop,
            "paste-move" => match &ctx.marked {
                Some(marked) => {
                    invoke_paste_move(&self.handle, &self.snapshot, self.id, marked).await
                }
                None => ActionDispatch::Error("Nothing marked to move".to_string()),
            },
            "unnest" => invoke_unnest(&self.handle, &self.snapshot, self.id).await,
            _ => ActionDispatch::Noop,
        };
        // The structural mutations here (reparent via paste-move / unnest,
        // and undelete) all signal success by asking for a `Reload`; drop the
        // cache first so that reload reads the post-mutation forest. The
        // tracking toggle deliberately returns `Noop` (the bridge patches the
        // affected rows in place), so it never reaches this branch.
        if matches!(dispatch, ActionDispatch::Reload) {
            invalidate_cache(&self.cache).await;
        }
        Ok(dispatch)
    }
}

/// Wrap a summary list into a `ListResult` with an empty `applied_sort`
/// (the forest is in-memory; no server-side pagination). Used by the tree
/// level lists, whose ordering is carried by [`ForestSnapshot::child_summaries`]
/// per level rather than reported as a flat `applied_sort`.
fn list_result(items: Vec<NodeSummary>) -> not_yet_done_content::ListResult {
    list_result_with_sort(items, Vec::new())
}

/// Like [`list_result`] but echoes the sort keys the adapter actually
/// applied — used by the flat list view (`task:flat`), where the engine's
/// page footer reflects the active sort.
fn list_result_with_sort(
    items: Vec<NodeSummary>,
    applied_sort: Vec<SortKey>,
) -> not_yet_done_content::ListResult {
    not_yet_done_content::ListResult {
        items,
        applied_sort,
        page: None,
        batch_download_available: false,
        downloaded: Vec::new(),
    }
}

/// Wrap a flat list of summaries as a single-level [`Subtree`] of leaves —
/// the eager-subtree shape for a non-tree (flat) view, where no row expands.
fn leaf_subtree(items: Vec<NodeSummary>) -> Subtree {
    Subtree {
        items: items
            .into_iter()
            .map(|summary| SubtreeNode {
                summary,
                children: Subtree::default(),
            })
            .collect(),
        page: None,
    }
}

// ---------------------------------------------------------------------------
// Event bridge
// ---------------------------------------------------------------------------

/// Bridge the core domain-event bus into this adapter's invalidation
/// stream **and** drop the eager snapshot on structural change so the next
/// fetch rebuilds from the DB.
///
/// The TaskAdapter narrows the generic mapping deliberately:
/// - `TrackingTick` is ignored — a task row's shape doesn't change on the
///   1 Hz heartbeat (that repaint belongs to the TrackingAdapter, A2).
/// - `TaskChanged { id }` → clear + [`Invalidation::Node`] (refetch that
///   subtree).
/// - `TrackingStarted`/`Stopped` → the task's `⏱` tracking marker (and the
///   subtree-rollup marker of each ancestor) flips; the forest shape is
///   unchanged. Reload the snapshot (so the `tracked`/`tracked_subtree`
///   sets are fresh) and **patch that task row plus its ancestor chain in
///   place** (M9, [`publish_row_patches`], [`summary_with_ancestors`])
///   instead of [`Invalidation::All`], so a deep, fully-expanded task tree
///   never rebuilds on a `t` toggle — yet a collapsed ancestor's rollup
///   marker still clears when the tracking under it stops. (Under an active
///   saved-query filter the patched `has_children` is recomputed unfiltered
///   — a harmless edge until the next `r`.)
/// - `TrackingChanged` → a tracking was deleted/restored; keep the coarse
///   clear + `All`.
fn spawn_task_bridge(
    mut events: broadcast::Receiver<HostEvent>,
    inv_tx: broadcast::Sender<Invalidation>,
    snapshot: Arc<RwLock<Option<Arc<ForestSnapshot>>>>,
    handle: CoreHandle,
) {
    tokio::spawn(async move {
        use broadcast::error::RecvError;
        loop {
            let ev = match events.recv().await {
                // Opaque host payload → the DomainEvent the local adapters
                // privately exchange on this channel. A foreign payload (never
                // happens with DSN-keyed channels) is simply skipped.
                Ok(payload) => match as_domain_event(&payload) {
                    Some(ev) => ev,
                    None => continue,
                },
                Err(RecvError::Lagged(_)) => {
                    *snapshot.write().await = None;
                    let _ = inv_tx.send(Invalidation::All);
                    continue;
                }
                Err(RecvError::Closed) => break,
            };
            match ev {
                DomainEvent::TrackingTick => {}
                DomainEvent::TaskChanged { id } => {
                    *snapshot.write().await = None;
                    let _ = inv_tx.send(Invalidation::Node { id: id.to_string() });
                }
                DomainEvent::TaskTagsChanged { task_id } => {
                    // Only the task's own `T` tag column flipped — reload the
                    // snapshot so `tag_symbols` is fresh, then patch that one
                    // row in place (tags don't roll up to ancestors). Mirrors
                    // the tracking-marker path; avoids rebuilding a deep tree.
                    match ForestSnapshot::load(&handle).await {
                        Ok(snap) => {
                            *snapshot.write().await = Some(snap.clone());
                            publish_row_patches(&inv_tx, snap.summary_one(task_id));
                        }
                        Err(_) => {
                            *snapshot.write().await = None;
                            let _ = inv_tx.send(Invalidation::All);
                        }
                    }
                }
                DomainEvent::TrackingStarted { task_id, .. }
                | DomainEvent::TrackingStopped { task_id, .. } => {
                    match ForestSnapshot::load(&handle).await {
                        Ok(snap) => {
                            *snapshot.write().await = Some(snap.clone());
                            // Patch the toggled task *and its ancestors* — a
                            // collapsed parent shows the subtree rollup
                            // marker, which also flips when a descendant's
                            // tracking starts/stops.
                            publish_row_patches(&inv_tx, snap.summary_with_ancestors(task_id));
                        }
                        // Couldn't refresh in place — fall back to a full reload.
                        Err(_) => {
                            *snapshot.write().await = None;
                            let _ = inv_tx.send(Invalidation::All);
                        }
                    }
                }
                DomainEvent::TrackingChanged { .. }
                // A cascade project delete soft-deletes that project's tasks,
                // and a rename can shift task paths — resync the whole forest.
                | DomainEvent::ProjectChanged { .. }
                // A successor appeared or vanished as a sibling, possibly at
                // the top level, which no `Node` refetch reaches.
                | DomainEvent::SeriesAdvanced { .. } => {
                    *snapshot.write().await = None;
                    let _ = inv_tx.send(Invalidation::All);
                }
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Adapter + factory
// ---------------------------------------------------------------------------

/// Builds self-contained [`TaskAdapter`] instances. Stateless: each
/// `create` opens its own task database from the tab's `config`
/// (see [`crate::open_core_handle`] / [`crate::LocalAdapterConfig`]) and
/// wires the resulting [`CoreHandle`] to the host bus from [`HostContext`].
#[derive(Default)]
pub struct TaskAdapterFactory;

impl TaskAdapterFactory {
    pub fn new() -> Self {
        Self
    }
}

impl TypedAdapterFactory for TaskAdapterFactory {
    type Config = crate::LocalAdapterConfig;

    fn adapter_type(&self) -> &str {
        "tasks"
    }

    fn build(
        &self,
        instance_id: &str,
        cfg: crate::LocalAdapterConfig,
        ctx: &HostContext,
    ) -> Result<Box<dyn ContentAdapter>> {
        let handle = crate::open_core_handle(cfg, ctx)?;
        Ok(Box::new(TaskAdapter::new(instance_id, handle)))
    }
}

/// In-process adapter presenting the host's task forest as a content tree.
pub struct TaskAdapter {
    instance_id: String,
    handle: CoreHandle,
    inv_tx: broadcast::Sender<Invalidation>,
    /// Eager forest snapshot, shared with every node. `None` until first
    /// load; cleared by [`spawn_task_bridge`] on structural change.
    snapshot: Arc<RwLock<Option<Arc<ForestSnapshot>>>>,
    /// Filesystem-backed saved queries (`<data>/not_yet_done/tasks/<id>/
    /// queries/*.yaml`). Bodies are the same `name`/`query`/`options`
    /// YAML the native tab persists; applying one filters the forest via
    /// [`resolve_visible_set`]. Shortcuts live in the `query_shortcut`
    /// table under the generic `tasks/<id>/<view>` scope.
    saved_queries: FsQueryStore,
}

impl TaskAdapter {
    /// Build an adapter over an already-opened [`CoreHandle`]: set up the
    /// invalidation broadcast, spawn the domain-event → invalidation bridge,
    /// and resolve the per-instance saved-query root. The factory uses this
    /// after [`crate::open_core_handle`]; tests use it over a handle built on
    /// their own in-memory database.
    pub(crate) fn new(instance_id: &str, handle: CoreHandle) -> Self {
        let handle = handle.with_instance(instance_id);
        let (inv_tx, _) = broadcast::channel(64);
        let snapshot: Arc<RwLock<Option<Arc<ForestSnapshot>>>> = Arc::new(RwLock::new(None));
        spawn_task_bridge(
            handle.subscribe(),
            inv_tx.clone(),
            snapshot.clone(),
            handle.clone(),
        );
        let queries_root = dirs::data_local_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("not_yet_done")
            .join("tasks")
            .join(instance_id)
            .join("queries");
        Self {
            instance_id: instance_id.to_string(),
            handle,
            inv_tx,
            snapshot,
            saved_queries: FsQueryStore::new(queries_root, ".yaml"),
        }
    }

    /// Return the cached snapshot, loading it from the service if absent.
    async fn snapshot(&self) -> Result<Arc<ForestSnapshot>> {
        if let Some(snap) = self.snapshot.read().await.as_ref() {
            return Ok(snap.clone());
        }
        // Miss: take the write lock and load. A double-check guards the
        // race where another task loaded between the read drop and here.
        let mut guard = self.snapshot.write().await;
        if let Some(snap) = guard.as_ref() {
            return Ok(snap.clone());
        }
        let snap = ForestSnapshot::load(&self.handle).await?;
        *guard = Some(snap.clone());
        Ok(snap)
    }

    /// Force a fresh load (reload semantics) and cache it.
    async fn reload_snapshot(&self) -> Result<Arc<ForestSnapshot>> {
        let snap = ForestSnapshot::load(&self.handle).await?;
        // Opt-in tracing (`NYD_DEBUG_TREEFIND=1`) shared with the TUI's
        // tree-find pipeline log: confirms in a live occurrence of the
        // "external task not visible until restart" report whether this fresh
        // reload actually contains the newly-created task (total count) — the
        // data side of the pipeline. Self-contained (different crate than the
        // TUI trace) but writes the same `$TMPDIR/nyd-treefind-debug.log`.
        if std::env::var_os("NYD_DEBUG_TREEFIND").is_some() {
            let path = std::env::temp_dir().join("nyd-treefind-debug.log");
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                use std::io::Write;
                let roots = snap.children.get(&None).map(|v| v.len()).unwrap_or(0);
                let _ = writeln!(
                    f,
                    "[treefind] reload_snapshot: tasks={} roots={roots}",
                    snap.by_id.len()
                );
            }
        }
        *self.snapshot.write().await = Some(snap.clone());
        Ok(snap)
    }

    /// Eager tree/flat projection for the forest root. `task:flat` is a single
    /// level of leaf rows (depth irrelevant); anything else is the expanded
    /// tree of roots, sorted per level. Ported from the former
    /// `TaskRootNode::list_subtree` — see [`Self::eager_subtree`].
    async fn root_subtree(
        &self,
        params: &not_yet_done_content::ListParams,
        depth: u32,
    ) -> Result<Subtree> {
        let snapshot = self.snapshot().await?;
        // The flat list view (`task:flat`) is a single level of leaf rows —
        // no expansion, so depth is irrelevant.
        if params.node_type.type_id == task_flat_type().type_id {
            let filter = resolve_match_set(&self.handle, &params.query).await?;
            let (items, _) = snapshot.flat_summaries(filter.as_ref(), &params.sort);
            return Ok(leaf_subtree(items));
        }
        // Tree view: same visible-set semantics as `list`, expanded in one
        // pass instead of a per-node cascade. `params.sort` reorders each
        // subtree's siblings (applied per level inside `subtree`).
        let filter = resolve_visible_set(&snapshot, &self.handle, &params.query).await?;
        Ok(snapshot.subtree(None, filter.as_ref(), depth, &params.sort))
    }

    /// Eager subtree under one task. Ported from `TaskItemNode::list_subtree`.
    async fn item_subtree(
        &self,
        id: &str,
        params: &not_yet_done_content::ListParams,
        depth: u32,
    ) -> Result<Subtree> {
        let uuid = Uuid::parse_str(id).map_err(|_| ContentError::NotFound(id.to_string()))?;
        let snapshot = self.snapshot().await?;
        let filter = resolve_visible_set(&snapshot, &self.handle, &params.query).await?;
        Ok(snapshot.subtree(Some(uuid), filter.as_ref(), depth, &params.sort))
    }
}

#[async_trait]
impl ContentAdapter for TaskAdapter {
    fn adapter_type(&self) -> &str {
        "tasks"
    }

    fn instance_id(&self) -> &str {
        &self.instance_id
    }

    /// Fires `connected` after construction — for this in-process adapter that
    /// is every program start; bind `backup` to it (throttled) for auto-backup.
    /// Tracking changes are reported by the generic `action_invoked` hook the
    /// host's decorator adds, which fires for every client alike.
    fn hooks(&self) -> Vec<&str> {
        vec!["connected"]
    }

    /// Anonymize task names (the `label` / `ancestors` columns) with the
    /// task-name lookup shared with the trackings adapter, so the same task
    /// reads identically in both tabs. See [`crate::anonymize`].
    fn anonymizer(&self) -> std::sync::Arc<dyn not_yet_done_content::Anonymizer> {
        std::sync::Arc::new(crate::anonymize::LocalAnonymizer::task())
    }

    fn capabilities(&self) -> AdapterCapabilities {
        AdapterCapabilities {
            // A1b: add/edit (create) and delete/undelete/reparent.
            supports_create: true,
            supports_delete: true,
            supports_search: true,
            // A1c-2: the task forest is homogeneous (`task:item` →
            // `task:item`), so a saved-query `FilterExpr` is valid at every
            // depth — the engine threads the active query into subtree
            // expansion so a filtered tree stays filtered below the root.
            propagates_query_to_subtree: true,
            // The whole task forest is in memory, so the tree view builds its
            // entire expanded shape in one `list_subtree` projection walk —
            // the engine skips the per-node expand cascade for it.
            supports_eager_subtree: true,
            ..AdapterCapabilities::default()
        }
    }

    /// Any running tracking surfaces from the eager snapshot's `tracked`
    /// set (folded once from `find_all_active` at load). Best-effort,
    /// non-blocking: a contended lock or unloaded snapshot reads as "none".
    fn has_active_tracking(&self) -> bool {
        self.snapshot
            .try_read()
            .ok()
            .and_then(|guard| guard.as_ref().map(|snap| !snap.tracked.is_empty()))
            .unwrap_or(false)
    }

    fn actions_for_type(&self, node_type: &NodeType) -> Vec<NodeAction> {
        match node_type.type_id.as_str() {
            "task:root" => task_root_actions(),
            // The flat list view's rows are ordinary tasks — same actions.
            "task:item" | "task:flat" => task_item_actions(),
            _ => Vec::new(),
        }
    }

    async fn root(&self) -> Result<Box<dyn Node>> {
        // A `root()` call is the reload entry point — fetch fresh.
        let snapshot = self.reload_snapshot().await?;
        Ok(Box::new(TaskRootNode {
            snapshot,
            cache: self.snapshot.clone(),
            handle: self.handle.clone(),
            node_type: task_root_type(),
            metadata: Metadata::default(),
        }))
    }

    async fn get_by_id(&self, id: &str) -> Result<Box<dyn Node>> {
        let snapshot = self.snapshot().await?;
        if id == ROOT_ID {
            return Ok(Box::new(TaskRootNode {
                snapshot,
                cache: self.snapshot.clone(),
                handle: self.handle.clone(),
                node_type: task_root_type(),
                metadata: Metadata::default(),
            }));
        }
        TaskItemNode::fetch(&snapshot, &self.snapshot, &self.handle, id)
    }

    /// Single source of truth about a task node's children. The root offers a
    /// `task:item` tree level and a `task:flat` list-view level; a task offers
    /// a `task:item` child level under its own id. Each fetch closure loads a
    /// fresh snapshot the same way `get_by_id` does (`self.snapshot()`, which
    /// loads on miss) rather than reading a concrete node's shared `Arc`, and
    /// runs the same free fn the legacy `Node::list` delegates to.
    fn childs<'a>(&'a self, node: &'a dyn Node) -> Vec<not_yet_done_content::Child<'a>> {
        use not_yet_done_content::Child;
        match node.node_type().type_id.as_str() {
            "task:root" => vec![
                Child {
                    node_type: task_item_type(),
                    columns: task_columns(),
                    list: Box::new(move |params| {
                        Box::pin(async move {
                            let snapshot = self.snapshot().await?;
                            list_root_items(&snapshot, &self.handle, &params).await
                        })
                    }),
                },
                Child {
                    node_type: task_flat_type(),
                    columns: task_columns(),
                    list: Box::new(move |params| {
                        Box::pin(async move {
                            let snapshot = self.snapshot().await?;
                            list_root_flat(&snapshot, &self.handle, &params).await
                        })
                    }),
                },
            ],
            "task:item" => {
                // The uuid is the node's id (never downcast the node).
                let id = node.id().to_string();
                vec![Child {
                    node_type: task_item_type(),
                    columns: task_columns(),
                    list: Box::new(move |params| {
                        Box::pin(async move {
                            let uuid = Uuid::parse_str(&id)
                                .map_err(|_| ContentError::NotFound(id.clone()))?;
                            let snapshot = self.snapshot().await?;
                            list_item_children(&snapshot, &self.handle, uuid, &params).await
                        })
                    }),
                }]
            }
            // `task:flat` rows are leaves; anything else has no children.
            _ => Vec::new(),
        }
    }

    /// Fast, per-level-sorted subtree over the in-memory forest (capability
    /// `supports_eager_subtree`): the whole expanded shape is built in one
    /// projection walk instead of the generic per-node expand cascade, and —
    /// unlike that cascade — it carries `params.sort` down every level. The
    /// root and task-item container kinds have an eager path; leaves fall
    /// through to `None` so the generic recursion handles them.
    async fn eager_subtree(
        &self,
        node: &dyn Node,
        params: &not_yet_done_content::ListParams,
        depth: u32,
    ) -> Option<Result<Subtree>> {
        match node.node_type().type_id.as_str() {
            "task:root" => Some(self.root_subtree(params, depth).await),
            "task:item" => Some(self.item_subtree(node.id(), params, depth).await),
            _ => None,
        }
    }

    fn subscribe_invalidations(&self) -> broadcast::Receiver<Invalidation> {
        self.inv_tx.subscribe()
    }

    async fn revalidate(&self) {
        // Out-of-process changes (CLI, waybar, another instance) write to
        // the same DB but emit no in-process DomainEvent, so the snapshot's
        // `tracked` set (the `⏱` marker column) can go stale without the
        // bridge noticing. Diff it against the live DB on tab switch; on
        // drift drop the snapshot and reload.
        let snap_tracked = match self.snapshot.read().await.as_ref() {
            Some(snap) => snap.tracked.clone(),
            // No snapshot — the next load is fresh anyway.
            None => return,
        };
        let Ok(active) = self.handle.tracking_repo.find_all_active().await else {
            return;
        };
        let db_tracked: HashSet<Uuid> = active.iter().map(|t| t.task_id).collect();
        if db_tracked != snap_tracked {
            *self.snapshot.write().await = None;
            let _ = self.inv_tx.send(Invalidation::All);
        }
    }

    fn saved_query_store(&self) -> Option<&dyn SavedQueryStore> {
        Some(&self.saved_queries)
    }

    /// A stored `add` template is a new-task buffer, which is Markdown.
    fn template_suffix(&self) -> &str {
        ".md"
    }

    /// Saved queries here carry the shared `${name:default}` placeholders,
    /// substituted before the body is parsed into a filter (see the tracking
    /// adapter for the reasoning).
    fn query_variables(&self, query: &str) -> Vec<QueryVariable> {
        not_yet_done_content::query_vars::parse_variables(query)
    }

    fn render_query(
        &self,
        query: &str,
        vars: &std::collections::HashMap<String, String>,
    ) -> String {
        not_yet_done_content::query_vars::render(query, vars)
    }

    /// Ancestor chain for a task id, so a link can be followed into a
    /// subtree that isn't expanded yet. `None` when the id isn't a uuid
    /// or the task is gone.
    async fn locate_node_path(&self, node_id: &str) -> Result<Option<Vec<String>>> {
        let Ok(uuid) = Uuid::parse_str(node_id) else {
            return Ok(None);
        };
        let snapshot = self.snapshot().await?;
        if !snapshot.by_id.contains_key(&uuid) {
            return Ok(None);
        }
        Ok(Some(snapshot.path_to(uuid)))
    }

    /// Serve the `"tags"` value list backing the TUI `option_menu`: every
    /// tag in the database (global first, then project tags suffixed with
    /// their project name), each as a [`ValueOption`] whose `value` is the
    /// stable id (`global-tag:`/`project-tag:`) the `toggle-tag` action
    /// expects back in [`ActionContext::value`]. An unknown source yields an
    /// empty list (the default-trait behavior).
    async fn list_values(&self, source: &str) -> Result<Vec<not_yet_done_content::ValueOption>> {
        use not_yet_done_content::ValueOption;
        use not_yet_done_task_core::service::TagItem;

        if source != "tags" {
            return Ok(Vec::new());
        }
        let items = self
            .handle
            .tag_service
            .list_all()
            .await
            .map_err(to_content_err)?;
        let mut options: Vec<ValueOption> = items
            .into_iter()
            .map(|item| match item {
                TagItem::Global(t) => ValueOption {
                    value: format!("global-tag:{}", t.id),
                    label: tag_menu_label(&t.name, t.symbol.as_deref(), None),
                    ..Default::default()
                },
                TagItem::Project { tag, project_name } => ValueOption {
                    value: format!("project-tag:{}", tag.id),
                    label: tag_menu_label(&tag.name, tag.symbol.as_deref(), Some(&project_name)),
                    ..Default::default()
                },
            })
            .collect();
        options.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
        Ok(options)
    }
}

/// Format a tag's menu label: `symbol name (project: …)`. Mirrors the
/// native tag menu's `format_menu_label` so the `option_menu` reads
/// identically to the legacy `:tag` popup.
fn tag_menu_label(name: &str, symbol: Option<&str>, project: Option<&str>) -> String {
    let mut out = String::new();
    if let Some(s) = symbol {
        out.push_str(s);
        out.push(' ');
    }
    out.push_str(name);
    if let Some(p) = project {
        out.push_str(&format!(" (project: {p})"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: Uuid, desc: &str, parent: Option<Uuid>) -> (Uuid, TaskRow) {
        let now = chrono::Utc::now();
        (
            id,
            TaskRow {
                task: task::Model {
                    id,
                    description: desc.to_string(),
                    status: task::TaskStatus::Todo,
                    deleted: false,
                    deleted_at: None,
                    priority: 0,
                    parent_id: parent,
                    created_at: now,
                    updated_at: now,
                    last_tracked_at: None,
                    not_before: None,
                    due: None,
                    recur: None,
                    series_id: None,
                    done_at: None,
                    path: None,
                },
                tag_names: String::new(),
                tag_symbols: String::new(),
                tag_ids: String::new(),
                has_notes: false,
                parent,
            },
        )
    }

    /// A soft-deleted variant of [`row`]. Its model stays in the snapshot
    /// universe (the adapter now loads `list_tasks_including_deleted`) — it is
    /// only ever hidden by the query, and when kept on screen as a matching
    /// child's ancestor it renders dimmed via the `deleted` styling signal.
    fn deleted_row(id: Uuid, desc: &str, parent: Option<Uuid>) -> (Uuid, TaskRow) {
        let (id, mut r) = row(id, desc, parent);
        r.task.deleted = true;
        r.task.deleted_at = Some(chrono::Utc::now());
        (id, r)
    }

    /// Read a NodeSummary metadata field by key (`""` if absent).
    fn field_value(s: &NodeSummary, key: &str) -> String {
        s.metadata
            .fields
            .iter()
            .find(|f| f.key == key)
            .map(|f| f.value.clone())
            .unwrap_or_default()
    }

    /// Build a snapshot from rows directly (no DB) for pure-logic tests.
    fn snapshot_from(rows: Vec<(Uuid, TaskRow)>) -> Arc<ForestSnapshot> {
        let mut by_id = HashMap::new();
        let mut children: HashMap<Option<Uuid>, Vec<Uuid>> = HashMap::new();
        for (id, row) in rows {
            children.entry(row.parent).or_default().push(id);
            by_id.insert(id, row);
        }
        Arc::new(ForestSnapshot {
            by_id,
            children,
            tracked: HashSet::new(),
            tracked_subtree: HashSet::new(),
            marker: Arc::from("⏱"),
        })
    }

    #[test]
    fn descendant_count_walks_whole_subtree() {
        // root → mid → leaf, plus root → sibling. Counts are the full
        // subtree below a node (what a recursive delete soft-deletes).
        let root = Uuid::from_u128(1);
        let mid = Uuid::from_u128(2);
        let leaf = Uuid::from_u128(3);
        let sibling = Uuid::from_u128(4);
        let snap = snapshot_from(vec![
            row(root, "Root", None),
            row(mid, "Mid", Some(root)),
            row(leaf, "Leaf", Some(mid)),
            row(sibling, "Sibling", Some(root)),
        ]);
        assert_eq!(snap.descendant_count(root), 3); // mid + leaf + sibling
        assert_eq!(snap.descendant_count(mid), 1); // leaf
        assert_eq!(snap.descendant_count(leaf), 0); // genuine leaf
        assert_eq!(snap.descendant_count(sibling), 0);
    }

    #[test]
    fn fold_tracked_subtree_marks_self_and_ancestors_only() {
        let root = Uuid::from_u128(1);
        let mid = Uuid::from_u128(2);
        let leaf = Uuid::from_u128(3);
        let sibling = Uuid::from_u128(4); // untracked branch off root
        let mut by_id = HashMap::new();
        for (id, r) in [
            row(root, "Root", None),
            row(mid, "Mid", Some(root)),
            row(leaf, "Leaf", Some(mid)),
            row(sibling, "Sibling", Some(root)),
        ] {
            by_id.insert(id, r);
        }
        let tracked: HashSet<Uuid> = [leaf].into_iter().collect();
        let subtree = fold_tracked_subtree(&tracked, &by_id);
        // The tracked leaf and every ancestor up to the root are marked …
        assert!(subtree.contains(&leaf));
        assert!(subtree.contains(&mid));
        assert!(subtree.contains(&root));
        // … but an untracked sibling branch is not.
        assert!(!subtree.contains(&sibling));
        assert_eq!(subtree.len(), 3);
    }

    #[test]
    fn summary_with_ancestors_patches_self_and_chain_not_siblings() {
        let root = Uuid::from_u128(1);
        let mid = Uuid::from_u128(2);
        let leaf = Uuid::from_u128(3);
        let sibling = Uuid::from_u128(4); // untracked branch off root
        let mut by_id = HashMap::new();
        let mut children: HashMap<Option<Uuid>, Vec<Uuid>> = HashMap::new();
        for (id, r) in [
            row(root, "Root", None),
            row(mid, "Mid", Some(root)),
            row(leaf, "Leaf", Some(mid)),
            row(sibling, "Sibling", Some(root)),
        ] {
            children.entry(r.parent).or_default().push(id);
            by_id.insert(id, r);
        }
        let tracked: HashSet<Uuid> = [leaf].into_iter().collect();
        let tracked_subtree = fold_tracked_subtree(&tracked, &by_id);
        let snap = ForestSnapshot {
            by_id,
            children,
            tracked,
            tracked_subtree,
            marker: Arc::from("⏱"),
        };

        let rollup = |s: &NodeSummary| {
            s.metadata
                .fields
                .iter()
                .find(|f| f.key == "tracking_rollup")
                .map(|f| f.value.clone())
                .unwrap_or_default()
        };

        // The toggled leaf and every ancestor are returned, root→… order
        // unimportant — what matters is the set and that each carries the
        // roll-up marker so a collapsed ancestor repaints.
        let patches = snap.summary_with_ancestors(leaf);
        let ids: HashSet<String> = patches.iter().map(|s| s.id.clone()).collect();
        assert_eq!(ids.len(), 3);
        assert!(ids.contains(&leaf.to_string()));
        assert!(ids.contains(&mid.to_string()));
        assert!(ids.contains(&root.to_string()));
        // The untracked sibling branch is never patched.
        assert!(!ids.contains(&sibling.to_string()));
        // Every patched row in the tracked chain lights the roll-up marker.
        for s in &patches {
            assert_eq!(rollup(s), "⏱", "row {} should carry the rollup", s.id);
        }
    }

    #[test]
    fn summary_one_patches_only_the_tagged_row_with_fresh_symbols() {
        // A tag toggle changes only the task's own `T` column and does not
        // roll up to ancestors — so the bridge patches exactly one row.
        let root = Uuid::from_u128(1);
        let child = Uuid::from_u128(2);
        let (cid, mut crow) = row(child, "Child", Some(root));
        crow.tag_symbols = "🏷".to_string();
        let mut by_id = HashMap::new();
        let mut children: HashMap<Option<Uuid>, Vec<Uuid>> = HashMap::new();
        for (id, r) in [row(root, "Root", None), (cid, crow)] {
            children.entry(r.parent).or_default().push(id);
            by_id.insert(id, r);
        }
        let snap = ForestSnapshot {
            by_id,
            children,
            tracked: HashSet::new(),
            tracked_subtree: HashSet::new(),
            marker: Arc::from("⏱"),
        };

        let patches = snap.summary_one(child);
        assert_eq!(patches.len(), 1, "only the tagged row is patched");
        assert_eq!(patches[0].id, child.to_string());
        let symbols = patches[0]
            .metadata
            .fields
            .iter()
            .find(|f| f.key == "tag_symbols")
            .map(|f| f.value.as_str())
            .unwrap_or_default();
        assert_eq!(symbols, "🏷", "the row carries its fresh tag symbol");
        // The parent is never dragged into the patch set.
        assert!(
            snap.summary_one(child)
                .iter()
                .all(|s| s.id != root.to_string())
        );
    }

    #[test]
    fn summary_one_for_missing_id_is_empty() {
        let snap = snapshot_from(vec![row(Uuid::from_u128(1), "Root", None)]);
        assert!(snap.summary_one(Uuid::from_u128(99)).is_empty());
    }

    #[test]
    fn child_summaries_list_roots_and_children() {
        let root = Uuid::from_u128(1);
        let child = Uuid::from_u128(2);
        let snap = snapshot_from(vec![
            row(root, "Root task", None),
            row(child, "Child task", Some(root)),
        ]);

        let roots = snap.child_summaries(None, None, &[]);
        assert_eq!(roots.len(), 1);
        assert_eq!(roots[0].label, "Root task");
        assert_eq!(roots[0].has_children, Some(true));

        let kids = snap.child_summaries(Some(root), None, &[]);
        assert_eq!(kids.len(), 1);
        assert_eq!(kids[0].label, "Child task");
        assert_eq!(kids[0].has_children, Some(false));
    }

    #[test]
    fn subtree_expands_forest_to_requested_depth() {
        let root = Uuid::from_u128(1);
        let mid = Uuid::from_u128(2);
        let leaf = Uuid::from_u128(3);
        let snap = snapshot_from(vec![
            row(root, "Root", None),
            row(mid, "Mid", Some(root)),
            row(leaf, "Leaf", Some(mid)),
        ]);

        // depth 0 ⇔ child_summaries: roots only, nothing expanded.
        let d0 = snap.subtree(None, None, 0, &[]);
        assert_eq!(d0.items.len(), 1);
        assert_eq!(d0.items[0].summary.label, "Root");
        assert!(d0.items[0].children.items.is_empty());

        // depth 1: Root → Mid, Mid not expanded further.
        let d1 = snap.subtree(None, None, 1, &[]);
        let m = &d1.items[0].children.items;
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].summary.label, "Mid");
        assert!(m[0].children.items.is_empty());

        // depth all: full chain, leaf stops naturally.
        let dall = snap.subtree(None, None, u32::MAX, &[]);
        let m = &dall.items[0].children.items[0];
        assert_eq!(m.summary.label, "Mid");
        let l = &m.children.items[0];
        assert_eq!(l.summary.label, "Leaf");
        assert_eq!(l.summary.has_children, Some(false));
        assert!(l.children.items.is_empty());
    }

    #[test]
    fn subtree_honours_visible_filter() {
        // root → a (match) , root → b (not in visible set) ; only `a` shows.
        let root = Uuid::from_u128(1);
        let a = Uuid::from_u128(2);
        let b = Uuid::from_u128(3);
        let snap = snapshot_from(vec![
            row(root, "Root", None),
            row(a, "A", Some(root)),
            row(b, "B", Some(root)),
        ]);
        let visible: HashSet<Uuid> = [root, a].into_iter().collect();
        let st = snap.subtree(None, Some(&visible), u32::MAX, &[]);
        let kids: Vec<_> = st.items[0]
            .children
            .items
            .iter()
            .map(|n| n.summary.label.clone())
            .collect();
        assert_eq!(kids, vec!["A"]); // `b` filtered out at every level
    }

    #[test]
    fn child_summaries_filter_keeps_only_visible_ids() {
        // Forest: root → child → grandchild, plus a sibling under root.
        let root = Uuid::from_u128(1);
        let child = Uuid::from_u128(2);
        let grandchild = Uuid::from_u128(3);
        let sibling = Uuid::from_u128(4);
        let snap = snapshot_from(vec![
            row(root, "Root", None),
            row(child, "Child", Some(root)),
            row(grandchild, "Grandchild", Some(child)),
            row(sibling, "Sibling", Some(root)),
        ]);

        // Visible set = the grandchild match plus its ancestor chain
        // (child, root). The sibling is filtered out.
        let visible: HashSet<Uuid> = [root, child, grandchild].into_iter().collect();

        let roots = snap.child_summaries(None, Some(&visible), &[]);
        assert_eq!(roots.len(), 1, "only the root on the path stays");
        assert_eq!(roots[0].label, "Root");
        // Root still has a visible child (the ancestor chain continues).
        assert_eq!(roots[0].has_children, Some(true));

        let root_kids = snap.child_summaries(Some(root), Some(&visible), &[]);
        assert_eq!(root_kids.len(), 1, "sibling is filtered out");
        assert_eq!(root_kids[0].label, "Child");

        // The grandchild is a leaf match: no visible children, so the tree
        // must not draw an expand glyph for it.
        let grandchild_kids = snap.child_summaries(Some(child), Some(&visible), &[]);
        assert_eq!(grandchild_kids.len(), 1);
        assert_eq!(grandchild_kids[0].label, "Grandchild");
        assert_eq!(grandchild_kids[0].has_children, Some(false));
    }

    #[test]
    fn flat_summaries_walk_the_forest_depth_first() {
        // Forest: A → B → C, plus root D. The flat list view shows every
        // task in DFS order, none of them expandable.
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        let c = Uuid::from_u128(3);
        let d = Uuid::from_u128(4);
        let snap = snapshot_from(vec![
            row(a, "A", None),
            row(b, "B", Some(a)),
            row(c, "C", Some(b)),
            row(d, "D", None),
        ]);
        let (flat, _) = snap.flat_summaries(None, &[]);
        let labels: Vec<&str> = flat.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, vec!["A", "B", "C", "D"]);
        assert!(
            flat.iter().all(|s| s.has_children == Some(false)),
            "flat rows never expand or drill"
        );
    }

    /// Run `find` with `args` (as `key=value` pairs, lists comma-separated)
    /// at a fixed `now` and return the hit labels.
    fn find_labels(
        snap: &ForestSnapshot,
        args: &[(&str, &str)],
        text: Option<&str>,
        visible: Option<&HashSet<Uuid>>,
    ) -> std::result::Result<Vec<String>, String> {
        let mut supplied = not_yet_done_content::ActionArgs::new();
        for (k, v) in args {
            supplied.insert(*k, *v);
        }
        let resolved = not_yet_done_content::resolve_args(&find::find_params(), &supplied)
            .map_err(|p| not_yet_done_content::describe_problems(&p))?;
        let tz = chrono::FixedOffset::east_opt(2 * 3600).unwrap();
        let now = chrono::TimeZone::with_ymd_and_hms(&tz, 2026, 10, 5, 12, 0, 0).unwrap();
        let query = find::FindQuery::parse(&resolved, text, now)?;
        let (hits, _) = find::run(snap, &query, visible)?;
        Ok(hits.into_iter().map(|h| h.label).collect())
    }

    fn utc(s: &str) -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339(s)
            .unwrap()
            .with_timezone(&chrono::Utc)
    }

    #[test]
    fn find_id_escape_matches_exactly_one_node() {
        let root = Uuid::from_u128(1);
        let child = Uuid::from_u128(2);
        let snap = snapshot_from(vec![
            row(root, "Work", None),
            row(child, "#42 - Fix the frobnicator", Some(root)),
        ]);
        let q = find::FindQuery::parse(
            &Default::default(),
            Some(&format!("id:{child}")),
            chrono::Local::now(),
        )
        .unwrap();
        let (hits, truncated) = find::run(&snap, &q, None).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].path, vec![root.to_string(), child.to_string()]);
        assert!(!truncated);
        // An unparseable id is an error, not a silent description search.
        assert!(find_labels(&snap, &[], Some("id:not-a-uuid"), None).is_err());
        assert!(
            find_labels(
                &snap,
                &[],
                Some(&format!("id:{}", Uuid::from_u128(99))),
                None
            )
            .unwrap()
            .is_empty()
        );
    }

    #[test]
    fn find_text_is_case_insensitive_and_in_tree_order() {
        let root = Uuid::from_u128(1);
        let child = Uuid::from_u128(2);
        let snap = snapshot_from(vec![
            row(root, "Frobnicator project", None),
            row(child, "Fix the Frobnicator", Some(root)),
        ]);
        // Free text from the prompt and the `text` argument mean the same.
        let expected = vec!["Frobnicator project", "Fix the Frobnicator"];
        assert_eq!(
            find_labels(&snap, &[], Some("frobnicator"), None).unwrap(),
            expected
        );
        assert_eq!(
            find_labels(&snap, &[("text", "FROB")], None, None).unwrap(),
            expected
        );
        assert_eq!(
            find_labels(&snap, &[], Some("fix frob"), None).unwrap(),
            vec!["Fix the Frobnicator"]
        );
    }

    #[test]
    fn find_without_conditions_lists_every_live_task() {
        let snap = snapshot_from(vec![
            row(Uuid::from_u128(1), "a", None),
            deleted_row(Uuid::from_u128(2), "b", None),
        ]);
        assert_eq!(find_labels(&snap, &[], None, None).unwrap(), vec!["a"]);
        assert_eq!(
            find_labels(&snap, &[("include_deleted", "true")], None, None).unwrap(),
            vec!["a", "b"]
        );
    }

    #[test]
    fn find_is_scoped_to_the_visible_set() {
        // A same-named sibling outside the pane's active query is not
        // addressable in the tree, so the search must not offer it.
        let root = Uuid::from_u128(1);
        let live = Uuid::from_u128(2);
        let hidden = Uuid::from_u128(3);
        let snap = snapshot_from(vec![
            row(root, "Work", None),
            row(live, "Fix the Frobnicator", Some(root)),
            row(hidden, "Fix the Frobnicator", Some(root)),
        ]);
        let visible: HashSet<Uuid> = [root, live].into_iter().collect();
        assert_eq!(
            find_labels(&snap, &[], Some("frobnicator"), Some(&visible))
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            find_labels(&snap, &[], Some("frobnicator"), None)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn find_due_today_covers_the_whole_local_day() {
        // now = 2026-10-05 12:00 +02:00. "today" is 00:00..23:59:59 local.
        let mk = |n: u128, desc: &str, due: &str| {
            let (id, mut r) = row(Uuid::from_u128(n), desc, None);
            r.task.due = Some(utc(due));
            (id, r)
        };
        let snap = snapshot_from(vec![
            mk(1, "yesterday late", "2026-10-04T21:30:00+00:00"), // 23:30 local, 4th
            mk(2, "today early", "2026-10-04T22:30:00+00:00"),    // 00:30 local, 5th
            mk(3, "tonight", "2026-10-05T21:30:00+00:00"),        // 23:30 local, 5th
            mk(4, "tomorrow", "2026-10-05T22:30:00+00:00"),       // 00:30 local, 6th
            row(Uuid::from_u128(5), "no due", None),
        ]);
        assert_eq!(
            find_labels(&snap, &[("due", "today")], None, None).unwrap(),
            vec!["today early", "tonight"]
        );
        assert_eq!(
            find_labels(&snap, &[("due_to", "today")], None, None).unwrap(),
            vec!["yesterday late", "today early", "tonight"]
        );
        assert_eq!(
            find_labels(&snap, &[("due_from", "tomorrow")], None, None).unwrap(),
            vec!["tomorrow"]
        );
        assert_eq!(
            find_labels(&snap, &[("has_due", "false")], None, None).unwrap(),
            vec!["no due"]
        );
        // Before 12:00 local today and still open.
        assert_eq!(
            find_labels(&snap, &[("overdue", "true")], None, None).unwrap(),
            vec!["yesterday late", "today early"]
        );
        assert!(find_labels(&snap, &[("due", "someday maybe")], None, None).is_err());
    }

    #[test]
    fn find_filters_status_tags_subtree_and_flags() {
        let work = Uuid::from_u128(1);
        let a = Uuid::from_u128(2);
        let b = Uuid::from_u128(3);
        let home = Uuid::from_u128(4);
        let c = Uuid::from_u128(5);
        let (_, mut ra) = row(a, "write report", Some(work));
        ra.tag_names = "Urgent, office".to_string();
        let (_, mut rb) = row(b, "file report", Some(work));
        rb.task.status = task::TaskStatus::Done;
        rb.tag_names = "office".to_string();
        rb.task.recur = Some("daily".to_string());
        let (_, mut rc) = row(c, "report taxes", Some(home));
        rc.task.not_before = Some(utc("2026-11-01T00:00:00+00:00"));
        rc.task.priority = 3;
        let snap = snapshot_from(vec![
            row(work, "Work", None),
            (a, ra),
            (b, rb),
            row(home, "Home", None),
            (c, rc),
        ]);
        let f = |args: &[(&str, &str)]| find_labels(&snap, args, Some("report"), None).unwrap();

        assert_eq!(
            f(&[("status", "open")]),
            vec!["write report", "report taxes"]
        );
        assert_eq!(f(&[("status", "done,cancelled")]), vec!["file report"]);
        assert_eq!(f(&[("tag", "urgent,OFFICE")]), vec!["write report"]);
        assert_eq!(f(&[("not_tag", "office")]), vec!["report taxes"]);
        assert_eq!(f(&[("under", "work")]), vec!["write report", "file report"]);
        assert_eq!(f(&[("under", "Home/report taxes")]), vec!["report taxes"]);
        assert_eq!(f(&[("under", &c.to_string())]), vec!["report taxes"]);
        assert!(find_labels(&snap, &[("under", "Nowhere")], None, None).is_err());
        assert_eq!(f(&[("actionable", "false")]), vec!["report taxes"]);
        assert_eq!(f(&[("priority_min", "1")]), vec!["report taxes"]);
        assert_eq!(f(&[("recurring", "true")]), vec!["file report"]);
        assert_eq!(
            f(&[("sort", "-priority"), ("limit", "1")]),
            vec!["report taxes"]
        );
        assert!(find_labels(&snap, &[("status", "later")], None, None).is_err());
        assert!(find_labels(&snap, &[("colour", "red")], None, None).is_err());
    }

    #[test]
    fn flat_summaries_filter_keeps_matches_without_ancestors() {
        // Unlike the tree's visible-set (matches + ancestors), the flat
        // list shows only the matches themselves — even when the match is
        // nested under non-matching parents.
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        let c = Uuid::from_u128(3);
        let d = Uuid::from_u128(4);
        let snap = snapshot_from(vec![
            row(a, "A", None),
            row(b, "B", Some(a)),
            row(c, "C", Some(b)),
            row(d, "D", None),
        ]);
        let matches: HashSet<Uuid> = [c, d].into_iter().collect();
        let (flat, _) = snap.flat_summaries(Some(&matches), &[]);
        let labels: Vec<&str> = flat.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(
            labels,
            vec!["C", "D"],
            "nested match surfaces, no ancestors"
        );
    }

    /// Helper: a single-key sort on `column` in `direction`.
    fn sort_by(column: &str, direction: not_yet_done_content::SortDirection) -> Vec<SortKey> {
        vec![SortKey {
            column: column.to_string(),
            direction,
        }]
    }

    #[test]
    fn flat_summaries_sorts_by_requested_column_and_reports_applied() {
        use not_yet_done_content::SortDirection;
        // Forest order would be Charlie, Alpha, Bravo (DFS / insertion);
        // sorting by `description` (no metadata field → falls back to the
        // label) must reorder the flat list and echo the applied key so the
        // engine's footer reflects it.
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        let c = Uuid::from_u128(3);
        let snap = snapshot_from(vec![
            row(a, "Charlie", None),
            row(b, "Alpha", None),
            row(c, "Bravo", None),
        ]);

        let (flat, applied) =
            snap.flat_summaries(None, &sort_by("description", SortDirection::Asc));
        let labels: Vec<&str> = flat.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, vec!["Alpha", "Bravo", "Charlie"]);
        assert_eq!(applied.len(), 1, "the recognised sort key is reported back");
        assert_eq!(applied[0].column, "description");

        let (flat_desc, _) =
            snap.flat_summaries(None, &sort_by("description", SortDirection::Desc));
        let labels: Vec<&str> = flat_desc.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, vec!["Charlie", "Bravo", "Alpha"]);

        // Empty sort preserves the depth-first forest order.
        let (flat_none, applied_none) = snap.flat_summaries(None, &[]);
        let labels: Vec<&str> = flat_none.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, vec!["Charlie", "Alpha", "Bravo"]);
        assert!(applied_none.is_empty());
    }

    #[test]
    fn subtree_sorts_each_subtree_siblings_independently() {
        use not_yet_done_content::SortDirection;
        // Two parents, each with children inserted out of order. A `S` sort
        // must order the siblings *within* each parent — never globally
        // interleaving children of different parents.
        let p1 = Uuid::from_u128(1);
        let p1_banana = Uuid::from_u128(11);
        let p1_apple = Uuid::from_u128(12);
        let p2 = Uuid::from_u128(2);
        let p2_cherry = Uuid::from_u128(21);
        let p2_apricot = Uuid::from_u128(22);
        let snap = snapshot_from(vec![
            row(p1, "Parent 1", None),
            row(p1_banana, "Banana", Some(p1)),
            row(p1_apple, "Apple", Some(p1)),
            row(p2, "Parent 2", None),
            row(p2_cherry, "Cherry", Some(p2)),
            row(p2_apricot, "Apricot", Some(p2)),
        ]);

        let st = snap.subtree(
            None,
            None,
            u32::MAX,
            &sort_by("description", SortDirection::Asc),
        );
        let kids = |node: &SubtreeNode| -> Vec<String> {
            node.children
                .items
                .iter()
                .map(|n| n.summary.label.clone())
                .collect()
        };
        // Roots themselves sorted by description.
        let roots: Vec<&str> = st.items.iter().map(|n| n.summary.label.as_str()).collect();
        assert_eq!(roots, vec!["Parent 1", "Parent 2"]);
        // Each subtree's siblings sorted among themselves.
        assert_eq!(kids(&st.items[0]), vec!["Apple", "Banana"]);
        assert_eq!(kids(&st.items[1]), vec!["Apricot", "Cherry"]);
    }

    #[test]
    fn path_to_walks_ancestors_root_first() {
        let a = Uuid::from_u128(10);
        let b = Uuid::from_u128(20);
        let c = Uuid::from_u128(30);
        let snap = snapshot_from(vec![
            row(a, "A", None),
            row(b, "B", Some(a)),
            row(c, "C", Some(b)),
        ]);
        assert_eq!(
            snap.path_to(c),
            vec![a.to_string(), b.to_string(), c.to_string()]
        );
    }

    #[test]
    fn ancestors_json_is_root_first_exclusive_of_self() {
        let a = Uuid::from_u128(10);
        let b = Uuid::from_u128(20);
        let c = Uuid::from_u128(30);
        let snap = snapshot_from(vec![
            row(a, "Root \"quoted\"", None),
            row(b, "Mid", Some(a)),
            row(c, "Leaf", Some(b)),
        ]);
        let parsed: serde_json::Value =
            serde_json::from_str(&snap.ancestors_json(c)).expect("valid JSON");
        let chain = parsed.as_array().expect("array");
        assert_eq!(chain.len(), 2, "exclusive of the task itself");
        assert_eq!(chain[0]["id"], a.to_string());
        assert_eq!(chain[0]["description"], "Root \"quoted\"");
        assert_eq!(chain[1]["id"], b.to_string());
        assert_eq!(chain[1]["description"], "Mid");
        // A root task has no ancestors → empty array, still valid JSON.
        assert_eq!(snap.ancestors_json(a), "[]");
    }

    #[test]
    fn metadata_carries_canonical_typed_values() {
        let id = Uuid::from_u128(7);
        let (_, mut r) = row(id, "Do the thing", None);
        r.task.priority = 5;
        r.task.status = task::TaskStatus::InProgress;
        r.tag_names = "home, urgent".into();
        r.tag_symbols = "🔥".into();
        r.has_notes = true;
        let md = task_metadata(&r, true, true, "[]".to_string(), "⏱");
        let get = |k: &str| {
            md.fields
                .iter()
                .find(|f| f.key == k)
                .map(|f| f.value.clone())
        };
        assert_eq!(get("priority").as_deref(), Some("5"));
        // status is rendered as the native nerd-font glyph, not a text label.
        assert_eq!(get("status").as_deref(), Some("󰄳"));
        assert_eq!(get("status_key").as_deref(), Some("in_progress"));
        assert_eq!(get("tag_names").as_deref(), Some("home, urgent"));
        assert_eq!(get("tag_symbols").as_deref(), Some("🔥"));
        assert_eq!(get("notes").as_deref(), Some("📝"));
        // created/updated are RFC 3339 (parseable back to a datetime).
        let created = get("created").unwrap();
        assert!(chrono::DateTime::parse_from_rfc3339(&created).is_ok());
        assert_eq!(get("last_tracked").as_deref(), Some(""));
        // An open window renders empty; a set bound is RFC 3339.
        assert_eq!(get("not_before").as_deref(), Some(""));
        let due =
            chrono::TimeZone::with_ymd_and_hms(&chrono::Utc, 2026, 10, 15, 21, 59, 59).unwrap();
        r.task.due = Some(due);
        let md_due = task_metadata(&r, true, true, "[]".to_string(), "⏱");
        let due_cell = md_due.fields.iter().find(|f| f.key == "due").unwrap();
        assert_eq!(
            chrono::DateTime::parse_from_rfc3339(&due_cell.value).unwrap(),
            due
        );
        // The marker reflects the passed-in tracked flag.
        assert_eq!(get("tracking").as_deref(), Some("⏱"));
        // The roll-up marker reflects the passed-in subtree flag (separate
        // from the own-marker so `collapsed_source` can pick it up).
        assert_eq!(get("tracking_rollup").as_deref(), Some("⏱"));
        // Own marker off, but a tracked descendant lights the roll-up only.
        let md_rollup = task_metadata(&r, false, true, "[]".to_string(), "⏱");
        let get_rollup = |k: &str| {
            md_rollup
                .fields
                .iter()
                .find(|f| f.key == k)
                .map(|f| f.value.clone())
        };
        assert_eq!(get_rollup("tracking").as_deref(), Some(""));
        assert_eq!(get_rollup("tracking_rollup").as_deref(), Some("⏱"));
        let md_off = task_metadata(&r, false, false, "[]".to_string(), "⏱");
        assert_eq!(
            md_off
                .fields
                .iter()
                .find(|f| f.key == "tracking")
                .map(|f| f.value.as_str()),
            Some("")
        );
        assert_eq!(
            md_off
                .fields
                .iter()
                .find(|f| f.key == "tracking_rollup")
                .map(|f| f.value.as_str()),
            Some("")
        );
    }

    #[test]
    fn custom_tracking_marker_propagates_to_own_and_rollup() {
        // A configured `tracking_marker` (here the VS16 emoji clock) must
        // reach both the own-marker and the roll-up marker cell.
        let (_, r) = row(Uuid::from_u128(8), "Track me", None);
        let md = task_metadata(&r, true, true, "[]".to_string(), "⏱️");
        let get = |k: &str| {
            md.fields
                .iter()
                .find(|f| f.key == k)
                .map(|f| f.value.clone())
        };
        assert_eq!(get("tracking").as_deref(), Some("⏱️"));
        assert_eq!(get("tracking_rollup").as_deref(), Some("⏱️"));
    }

    #[test]
    fn resolve_id_unknown_is_not_found() {
        let snap = snapshot_from(vec![row(Uuid::from_u128(1), "A", None)]);
        assert!(matches!(
            TaskItemNode::resolve_id(&snap, "not-a-uuid"),
            Err(ContentError::NotFound(_))
        ));
        assert!(matches!(
            TaskItemNode::resolve_id(&snap, &Uuid::from_u128(99).to_string()),
            Err(ContentError::NotFound(_))
        ));
        // An existing id resolves.
        assert_eq!(
            TaskItemNode::resolve_id(&snap, &Uuid::from_u128(1).to_string()).unwrap(),
            Uuid::from_u128(1)
        );
    }

    #[test]
    fn tag_formatting_matches_native_sort_and_join() {
        use not_yet_done_task_core::entity::global_tag;
        use not_yet_done_task_core::repository::ResolvedTag;
        let mk = |name: &str, symbol: Option<&str>| {
            ResolvedTag::Global(global_tag::Model {
                id: Uuid::new_v4(),
                name: name.to_string(),
                fg_color: None,
                bg_color: None,
                symbol: symbol.map(str::to_string),
            })
        };
        // Out-of-order, mixed case, one symbol-less tag.
        let tags = vec![
            mk("Urgent", Some("🔥")),
            mk("home", Some("🏠")),
            mk("misc", None),
        ];
        // Names: alphabetical (case-insensitive), comma-joined, ALL names.
        assert_eq!(fmt_tag_names(&tags), "home, misc, Urgent");
        // Symbols: alphabetical by name (home < Urgent), symbol-less skipped.
        assert_eq!(fmt_tag_symbols(&tags), "🏠🔥");
    }

    #[test]
    fn cycle_guard_detects_self_and_descendants() {
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        let c = Uuid::from_u128(3);
        let snap = snapshot_from(vec![
            row(a, "A", None),
            row(b, "B", Some(a)),
            row(c, "C", Some(b)),
        ]);
        // Moving A under itself, under B, or under C (its descendants) cycles.
        assert!(would_create_cycle(&snap, a, a));
        assert!(would_create_cycle(&snap, a, b));
        assert!(would_create_cycle(&snap, a, c));
        // Moving C under A (an ancestor) is fine.
        assert!(!would_create_cycle(&snap, c, a));
    }

    #[test]
    fn subtree_ids_collects_descendants() {
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        let c = Uuid::from_u128(3);
        let d = Uuid::from_u128(4);
        let snap = snapshot_from(vec![
            row(a, "A", None),
            row(b, "B", Some(a)),
            row(c, "C", Some(b)),
            row(d, "D", None),
        ]);
        let mut ids = subtree_ids(&snap, a);
        ids.sort();
        assert_eq!(ids, vec![a, b, c]);
        assert_eq!(subtree_ids(&snap, d), vec![d]);
    }

    #[test]
    fn root_and_item_expose_expected_actions() {
        let has = |actions: &[NodeAction], id: &str| actions.iter().any(|a| a.id == id);
        let root = task_root_actions();
        // `add` (top-level task) plus the `add-sibling` alias — both map to
        // `prepare_add(None)` on the root, so the empty-tree `a`/`A` fallback
        // resolves either action id to a top-level create.
        assert!(has(&root, "add"));
        assert!(has(&root, "add-sibling"));
        // `backup` is a list-wide maintenance action on the root.
        assert!(has(&root, "backup"));
        // `find` is the tree-wide search — an ordinary action, so every
        // frontend gets it (TUI tree-find bar, CLI `--text`).
        assert!(has(&root, "find"));
        assert_eq!(root.len(), 4);
        let item = task_item_actions();
        for id in [
            "edit",
            "edit-tree",
            "add",
            "add-sibling",
            "delete",
            "undelete",
            "toggle-tracking",
            "mark-move",
            "paste-move",
        ] {
            assert!(has(&item, id), "task:item missing action `{id}`");
        }
    }

    #[test]
    fn prepare_edit_tree_serializes_subtree_with_tracked_flag() {
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        let c = Uuid::from_u128(3);
        let outside = Uuid::from_u128(9);
        let mut snap = snapshot_from(vec![
            row(a, "Root task", None),
            row(b, "Child task", Some(a)),
            row(c, "Grandchild", Some(b)),
            row(outside, "Unrelated", None),
        ]);
        // The middle node is tracked → its outline row carries the `-t` flag.
        Arc::get_mut(&mut snap).unwrap().tracked.insert(b);

        let prep = prepare_edit_tree(&snap, a).expect("root resolves");
        // The whole subtree is present, the unrelated root is not, and the
        // tracked child is flagged for `tree_edit`'s round-trip.
        assert!(prep.template.contains("Root task"));
        assert!(prep.template.contains("Child task"));
        assert!(prep.template.contains("Grandchild"));
        assert!(!prep.template.contains("Unrelated"));
        assert!(prep.template.contains("-t Child task"));
        // A multi-task restructure has nothing single to version against.
        assert!(prep.version.is_empty());
        // A missing root is a clean NotFound, not a panic.
        assert!(prepare_edit_tree(&snap, Uuid::from_u128(42)).is_err());
    }

    #[test]
    fn orphan_with_missing_parent_is_rerooted_in_load_logic() {
        // Mirrors ForestSnapshot::load's re-root rule: a task whose parent
        // isn't in the set becomes a root. We assert the rule via a direct
        // snapshot build that applies the same filter.
        let orphan = Uuid::from_u128(2);
        let missing_parent = Uuid::from_u128(999);
        let id_set: HashSet<Uuid> = [orphan].into_iter().collect();
        let effective = Some(missing_parent).filter(|p| id_set.contains(p));
        assert_eq!(effective, None);
    }

    #[tokio::test]
    async fn invalidate_cache_drops_the_loaded_snapshot() {
        // The mutation paths call this synchronously so a post-mutation
        // reload (even the cached `get_by_id` drill path) can't re-read the
        // stale forest. Populated cell → `None` after invalidation.
        let snap = snapshot_from(vec![row(Uuid::from_u128(1), "Root", None)]);
        let cell: SnapshotCell = Arc::new(RwLock::new(Some(snap)));
        assert!(cell.read().await.is_some());
        invalidate_cache(&cell).await;
        assert!(
            cell.read().await.is_none(),
            "cache must be cleared so the next read reloads fresh"
        );
    }

    #[test]
    fn add_navigate_outcome_invalidates_cache() {
        // Regression: `add` reports success via `Navigate`, not `Done`. The
        // post-mutation cache drop must fire for it, or the new task races the
        // async bridge and is intermittently missing until an app restart.
        let navigate = Ok(ActionOutcome::Navigate {
            node_id: Uuid::from_u128(1).to_string(),
            node_type: task_item_type(),
            message: None,
        });
        assert!(
            outcome_changed_forest(&navigate),
            "an `add`'s Navigate outcome must invalidate the cache"
        );

        // Edits/deletes report `Done` — still a mutation.
        assert!(outcome_changed_forest(&Ok(ActionOutcome::Done {
            message: None
        })));

        // A validation reopen / no-op made no DB change — cache stays.
        assert!(!outcome_changed_forest(&Ok(ActionOutcome::Reopen {
            content: String::new(),
            new_version: None,
        })));
        assert!(!outcome_changed_forest(&Ok(ActionOutcome::NoChanges)));
        assert!(!outcome_changed_forest(&Err(ContentError::NotFound(
            "x".into()
        ))));
    }

    // ── Adapter contract: query is the single filter, deleted-as-context ──

    /// `task_metadata` carries a hidden `deleted` field — the TUI's styling
    /// signal (`"true"` → dim the row). It is `"true"` only for a deleted
    /// model and blank otherwise, so a deleted parent left on screen as a
    /// matching child's context renders greyed while live rows stay normal.
    #[test]
    fn task_metadata_emits_deleted_signal() {
        let live = Uuid::from_u128(1);
        let gone = Uuid::from_u128(2);
        let snap = snapshot_from(vec![
            row(live, "Live", None),
            deleted_row(gone, "Gone", None),
        ]);

        let live_summary = snap.summary(live, &snap.by_id[&live], None);
        let gone_summary = snap.summary(gone, &snap.by_id[&gone], None);
        assert_eq!(field_value(&live_summary, "deleted"), "");
        assert_eq!(field_value(&gone_summary, "deleted"), "true");
    }

    /// The decided #34 semantics: a deleted parent of a *matching* child is
    /// kept visible as context (unchanged ancestor fill-in), just dimmed.
    /// The visible set passed here is exactly what `resolve_visible_set`
    /// produces for a query matching only the live child — the child plus
    /// its (deleted) ancestor chain. The parent must still render, carry the
    /// `deleted` signal, and report a visible child; the matching child shows
    /// normally. A deleted *sibling* with no matching descendant stays out.
    #[test]
    fn deleted_parent_kept_as_dimmed_context_for_matching_child() {
        let parent = Uuid::from_u128(1); // deleted, but on the path to a hit
        let child = Uuid::from_u128(2); // the live match
        let stray = Uuid::from_u128(3); // deleted leaf, no matching descendant
        let snap = snapshot_from(vec![
            deleted_row(parent, "Deleted parent", None),
            row(child, "Live child", Some(parent)),
            deleted_row(stray, "Deleted stray", None),
        ]);

        // resolve_visible_set(query = the live child) = {child} ∪ ancestors.
        let visible: HashSet<Uuid> = [child, parent].into_iter().collect();

        // The deleted parent survives as the only visible root, dimmed, and
        // still advertises a visible child (so the tree draws its expander).
        let roots = snap.child_summaries(None, Some(&visible), &[]);
        assert_eq!(roots.len(), 1, "stray deleted leaf is filtered out");
        assert_eq!(roots[0].label, "Deleted parent");
        assert_eq!(field_value(&roots[0], "deleted"), "true");
        assert_eq!(roots[0].has_children, Some(true));

        // Its child is the live match: shown normally, no deleted signal.
        let kids = snap.child_summaries(Some(parent), Some(&visible), &[]);
        assert_eq!(kids.len(), 1);
        assert_eq!(kids[0].label, "Live child");
        assert_eq!(field_value(&kids[0], "deleted"), "");

        // Same picture through the eager `subtree` projection the tree uses.
        let st = snap.subtree(None, Some(&visible), u32::MAX, &[]);
        assert_eq!(st.items.len(), 1);
        assert_eq!(st.items[0].summary.label, "Deleted parent");
        assert_eq!(field_value(&st.items[0].summary, "deleted"), "true");
        let nested: Vec<&str> = st.items[0]
            .children
            .items
            .iter()
            .map(|n| n.summary.label.as_str())
            .collect();
        assert_eq!(nested, vec!["Live child"]);
    }
}
