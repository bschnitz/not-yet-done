//! `clone` action — create a new item pre-filled from another item's
//! fields. The editor opens with the source's subject/description/tags
//! (and, for tasks, the parent user story) carried over; every other header
//! field starts empty. An empty field keeps Taiga's default for a new item
//! (status: the project's default status). The item type is read-only so
//! the create call hits the right endpoint.
//!
//! The header takes the same fields as `edit_full`, in any order; see
//! `template::edit_full_fields` and `extra`.

use not_yet_done_content::*;

use crate::client::{CreateFields, CreatedItem, ItemType, create_item};

use super::TaigaItemNode;
use super::edit_full::load_tables;
use super::extra::{self, WireCtx};
use super::node_type_for;
use super::slugs::TaigaSlugTables;
use super::template::{
    self, BODY_MARKER, EDITABLE_MARKER, FieldError, Parsed3b, edit_full_fields,
    render_with_errors, resolve_slugs_inplace, validate_3b,
};

impl TaigaItemNode {
    pub(super) async fn prepare_clone(&self) -> Result<EditorPrep> {
        let (tables, _, _) =
            load_tables(&self.client, self.detail.project_id, self.detail.item_type).await?;
        let template = render_clone_template(&self.detail, &tables);
        Ok(EditorPrep {
            cursor_line: None,
            template,
            // No version semantics — create has no optimistic-lock token.
            version: String::new(),
            suffix: ".md".into(),
            file_path: None,
            args: Default::default(),
        })
    }

    pub(super) async fn execute_clone(&mut self, text: &str) -> Result<ActionOutcome> {
        let item_type = self.detail.item_type;
        let editable_fields = edit_full_fields(item_type);
        let (tables, statuses, members) =
            load_tables(&self.client, self.detail.project_id, item_type).await?;

        let mut parsed = match template::parse_3b(text) {
            Ok(p) => p,
            Err(errs) => return Ok(reopen(text, &errs)),
        };
        let mut errors = validate_3b(&parsed, &editable_fields);
        // An empty field means "Taiga's default", so it is not sent at all.
        // Only an empty `user_story` says something: no parent story.
        let detach_story = parsed
            .editable
            .get("user_story")
            .is_some_and(|v| v.trim().is_empty());
        parsed
            .editable
            .retain(|k, v| k == "subject" || !v.trim().is_empty());
        resolve_slugs_inplace(&mut parsed, &tables, &mut errors);
        if !errors.is_empty() {
            return Ok(reopen(text, &errors));
        }

        let (subject, assignee_usernames, tag_list) = extract_clone_inputs(&parsed);

        let mut assigned_users: Vec<u64> = Vec::with_capacity(assignee_usernames.len());
        for name in &assignee_usernames {
            if let Some(m) = members.iter().find(|m| m.username == *name) {
                assigned_users.push(m.id);
            }
        }
        let assigned_to = assigned_users.first().copied();

        // The source's parent story, unless the buffer names one or none.
        let user_story_id = if matches!(item_type, ItemType::Task)
            && !detach_story
            && !parsed.editable.contains_key("user_story")
        {
            self.detail.parent_user_story_id
        } else {
            None
        };

        let extended: Vec<(String, String)> = parsed
            .editable
            .iter()
            .filter(|(k, _)| !matches!(k.as_str(), "subject" | "assignee" | "tags"))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let ctx = WireCtx {
            client: &self.client,
            project_id: self.detail.project_id,
            members: &members,
            statuses: &statuses,
            current: None,
        };
        let plan = match extra::to_wire(&ctx, &extended).await {
            Ok(plan) => plan,
            Err(errs) => return Ok(reopen(text, &errs)),
        };

        let fields = CreateFields {
            project_id: self.detail.project_id,
            subject,
            // `@uu_slug` mentions become real Taiga mentions, as in `edit_full`.
            description: template::resolve_user_mentions(parsed.body.trim(), &tables.users),
            tags: tag_list,
            user_story_id,
            assigned_to,
            assigned_users,
            extra: plan.body,
        };

        let CreatedItem {
            id: new_id,
            r#ref: new_ref,
        } = match create_item(&self.client, item_type, fields).await {
            Ok(created) => created,
            Err(e) => {
                let banner = FieldError {
                    message: format!("create failed: {e}"),
                };
                return Ok(reopen(text, &[banner]));
            }
        };

        let display_ref = match &self.detail.project_slug {
            Some(slug) if !slug.is_empty() => format!("{slug}#{new_ref}"),
            _ => format!("#{new_ref}"),
        };
        let mut message = format!("Created {} {display_ref}", item_type.as_str());
        // The item exists now; a failed epic link must not hide that.
        if let Some(wanted) = &plan.epic_ids {
            if let Err(e) = extra::apply_epics(&self.client, new_id, &[], wanted).await {
                message.push_str(&format!(" (epic links failed: {e})"));
            }
        }
        // `clone` is an `edit`-shaped action (it runs on the source item and
        // opens a pre-filled editor), yet it *creates* a sibling. Report that
        // as `Navigate` so the TUI reloads the list and the new item shows up
        // immediately — `Done` would only patch the source row.
        Ok(ActionOutcome::Navigate {
            node_id: format!("{}:{}", item_type.as_str(), new_id),
            node_type: node_type_for(item_type).clone(),
            message: Some(message),
        })
    }
}

fn reopen(text: &str, errors: &[FieldError]) -> ActionOutcome {
    ActionOutcome::Reopen {
        content: render_with_errors(text, errors),
        new_version: None,
    }
}

/// Pull just the inputs the clone POST cares about out of a parsed buffer.
/// `validate_3b` has already guaranteed `subject` is present + non-empty.
fn extract_clone_inputs(parsed: &Parsed3b) -> (String, Vec<String>, Vec<String>) {
    let subject = parsed.editable.get("subject").cloned().unwrap_or_default();
    let list = |key: &str| -> Vec<String> {
        parsed
            .editable
            .get(key)
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .collect()
            })
            .unwrap_or_default()
    };
    (subject, list("assignee"), list("tags"))
}

/// Build the clone-template buffer: every header field of the type, filled
/// with the source's subject, tags and (tasks) parent story, the rest
/// empty. The read-only section advertises `type`; the completions list
/// every slug the header takes.
fn render_clone_template(detail: &super::ItemDetail, tables: &TaigaSlugTables) -> String {
    let mut out = String::new();
    let display_ref = match &detail.project_slug {
        Some(slug) if !slug.is_empty() => format!("{slug}#{}", detail.r#ref),
        _ => format!("#{}", detail.r#ref),
    };
    out.push_str(&format!(
        "# Clone of {display_ref} — save to create a new {}; empty fields keep Taiga's defaults\n",
        detail.item_type.as_str(),
    ));

    for key in edit_full_fields(detail.item_type) {
        let value = match key.as_str() {
            "subject" => detail.subject.clone(),
            "tags" => detail
                .tags
                .iter()
                .filter_map(|t| tables.tags.slug_for(t).map(String::from))
                .collect::<Vec<_>>()
                .join(", "),
            "user_story" => extra::render_value(detail, "user_story", tables),
            _ => String::new(),
        };
        out.push_str(&format!("{key}: {value}\n"));
    }

    out.push_str(EDITABLE_MARKER);
    out.push('\n');
    out.push_str(&format!("type: {}\n", detail.item_type.as_str()));

    out.push_str(BODY_MARKER);
    out.push_str("\n\n");
    out.push_str(&detail.description);

    out.push_str(&template::render_cache_section(tables));
    out
}

