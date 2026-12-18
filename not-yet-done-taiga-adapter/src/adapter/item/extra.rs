//! Extended item fields beyond subject/status/assignee/tags, shared by
//! `clone` (create) and `edit_full`/`edit_with_comments` (PATCH).
//!
//! | field                | types              | buffer value                         |
//! | -------------------- | ------------------ | ------------------------------------ |
//! | `watchers`           | all                | `uu_` slugs, comma-separated         |
//! | `user_story`         | task               | ref of the parent story, empty: none |
//! | `issue_type`         | issue              | `it_` slug                           |
//! | `priority`           | issue              | `pp_` slug                           |
//! | `severity`           | issue              | `sv_` slug                           |
//! | `sprint`             | story, task, issue | `sp_` slug, empty: no sprint         |
//! | `points`             | story              | `rr_role=point`, comma-separated     |
//! | `epics`              | story              | epic refs, comma-separated           |
//! | `due_date`           | story, task, issue | `YYYY-MM-DD`, empty: none            |
//! | `blocked`            | all                | `yes` / `no`                         |
//! | `blocked_note`       | all                | free text (one line)                 |
//! | `client_requirement` | story, epic        | `yes` / `no`                         |
//! | `team_requirement`   | story, epic        | `yes` / `no`                         |
//! | `iocaine`            | task               | `yes` / `no`                         |
//!
//! Each value passes three forms: the buffer form (slugs, refs, `yes`), the
//! canonical form after [`resolve_value`] (usernames, ids, `true`) that the
//! diff compares, and the wire form [`to_wire`] sends to Taiga.

use std::collections::BTreeMap;

use not_yet_done_content::slug::SlugTable;
use serde_json::{Map, Value, json};

use crate::client::{
    ItemType, NamedChoice, ProjectChoices, TaigaClient, TaigaMember, TaigaStatus,
    item_id_by_ref, link_epic, unlink_epic,
};

use super::ItemDetail;
use super::slugs::{TaigaSlugTables, USER_PREFIX};
use super::template::FieldError;

pub(super) const SPRINT_PREFIX: &str = "sp_";
pub(super) const ROLE_PREFIX: &str = "rr_";
pub(super) const ISSUE_TYPE_PREFIX: &str = "it_";
pub(super) const PRIORITY_PREFIX: &str = "pp_";
pub(super) const SEVERITY_PREFIX: &str = "sv_";

/// The extended fields an item type offers, in buffer order.
pub(super) fn extra_fields(item_type: ItemType) -> &'static [&'static str] {
    match item_type {
        ItemType::UserStory => &[
            "watchers",
            "sprint",
            "points",
            "epics",
            "due_date",
            "blocked",
            "blocked_note",
            "client_requirement",
            "team_requirement",
        ],
        ItemType::Task => &[
            "watchers",
            "user_story",
            "sprint",
            "due_date",
            "blocked",
            "blocked_note",
            "iocaine",
        ],
        ItemType::Issue => &[
            "watchers",
            "issue_type",
            "priority",
            "severity",
            "sprint",
            "due_date",
            "blocked",
            "blocked_note",
        ],
        ItemType::Epic => &[
            "watchers",
            "blocked",
            "blocked_note",
            "client_requirement",
            "team_requirement",
        ],
    }
}

/// Fields an edit must not leave empty (create falls back to the default).
const REQUIRED_ON_EDIT: [&str; 3] = ["issue_type", "priority", "severity"];

/// One epic a user story belongs to.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct EpicLink {
    pub(super) id: u64,
    pub(super) r#ref: u64,
    pub(super) subject: String,
}

/// Current values of the extended fields, read from the detail payload.
#[derive(Clone, Debug, Default)]
pub(crate) struct ExtraDetail {
    pub(super) watcher_ids: Vec<u64>,
    /// Filled by `fetch_detail` from the project members.
    pub(super) watcher_usernames: Vec<String>,
    pub(super) due_date: Option<String>,
    pub(super) is_blocked: bool,
    pub(super) blocked_note: String,
    pub(super) client_requirement: bool,
    pub(super) team_requirement: bool,
    pub(super) is_iocaine: bool,
    pub(super) milestone_id: Option<u64>,
    /// Role id → point id.
    pub(super) points: BTreeMap<u64, u64>,
    pub(super) issue_type_id: Option<u64>,
    pub(super) priority_id: Option<u64>,
    pub(super) severity_id: Option<u64>,
    pub(super) epics: Vec<EpicLink>,
    pub(super) parent_user_story_ref: Option<u64>,
}

impl ExtraDetail {
    pub(super) fn from_raw(raw: &Value, item_type: ItemType) -> Self {
        let b = |key: &str| raw.get(key).and_then(|x| x.as_bool()).unwrap_or(false);
        let id = |key: &str| raw.get(key).and_then(|x| x.as_u64());
        let points = raw
            .get("points")
            .and_then(|x| x.as_object())
            .map(|obj| {
                obj.iter()
                    .filter_map(|(role, point)| Some((role.parse().ok()?, point.as_u64()?)))
                    .collect()
            })
            .unwrap_or_default();
        let epics = if matches!(item_type, ItemType::UserStory) {
            raw.get("epics")
                .and_then(|x| x.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|e| {
                            Some(EpicLink {
                                id: e.get("id")?.as_u64()?,
                                r#ref: e.get("ref")?.as_u64()?,
                                subject: e
                                    .get("subject")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or_default()
                                    .to_string(),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let (issue_type_id, priority_id, severity_id) = if matches!(item_type, ItemType::Issue) {
            (id("type"), id("priority"), id("severity"))
        } else {
            (None, None, None)
        };
        Self {
            watcher_ids: raw
                .get("watchers")
                .and_then(|x| x.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_u64()).collect())
                .unwrap_or_default(),
            watcher_usernames: Vec::new(),
            due_date: raw
                .get("due_date")
                .and_then(|x| x.as_str())
                .filter(|s| !s.is_empty())
                .map(String::from),
            is_blocked: b("is_blocked"),
            blocked_note: raw
                .get("blocked_note")
                .and_then(|x| x.as_str())
                .unwrap_or_default()
                .to_string(),
            client_requirement: b("client_requirement"),
            team_requirement: b("team_requirement"),
            is_iocaine: b("is_iocaine"),
            milestone_id: id("milestone"),
            points,
            issue_type_id,
            priority_id,
            severity_id,
            epics,
            parent_user_story_ref: raw
                .get("user_story_extra_info")
                .and_then(|e| e.get("ref"))
                .and_then(|x| x.as_u64()),
        }
    }
}

/// Slug tables for the project catalogues an item type uses. Slug source is
/// the name, original the id (as text): sprint names may repeat.
pub(super) struct ChoiceTables {
    pub(super) choices: ProjectChoices,
    pub(super) sprints: SlugTable,
    pub(super) roles: SlugTable,
    pub(super) issue_types: SlugTable,
    pub(super) priorities: SlugTable,
    pub(super) severities: SlugTable,
}

fn id_table(rows: &[NamedChoice], prefix: &str) -> SlugTable {
    SlugTable::build(
        rows.iter().map(|c| (c.name.clone(), c.id.to_string())),
        prefix,
    )
}

impl ChoiceTables {
    pub(super) fn empty() -> Self {
        Self::build(ProjectChoices::default(), ItemType::Epic)
    }

    /// Keep only the catalogues `item_type` uses, so the completions list
    /// nothing the buffer cannot take.
    pub(super) fn build(choices: ProjectChoices, item_type: ItemType) -> Self {
        let mut choices = choices;
        let fields = extra_fields(item_type);
        if !fields.contains(&"sprint") {
            choices.sprints.clear();
        }
        if !fields.contains(&"points") {
            choices.roles.clear();
            choices.points.clear();
        }
        if !matches!(item_type, ItemType::Issue) {
            choices.issue_types.clear();
            choices.priorities.clear();
            choices.severities.clear();
        }
        Self {
            sprints: id_table(&choices.sprints, SPRINT_PREFIX),
            roles: id_table(&choices.roles, ROLE_PREFIX),
            issue_types: id_table(&choices.issue_types, ISSUE_TYPE_PREFIX),
            priorities: id_table(&choices.priorities, PRIORITY_PREFIX),
            severities: id_table(&choices.severities, SEVERITY_PREFIX),
            choices,
        }
    }

    fn table(&self, key: &str) -> Option<(&SlugTable, &'static str)> {
        match key {
            "sprint" => Some((&self.sprints, SPRINT_PREFIX)),
            "issue_type" => Some((&self.issue_types, ISSUE_TYPE_PREFIX)),
            "priority" => Some((&self.priorities, PRIORITY_PREFIX)),
            "severity" => Some((&self.severities, SEVERITY_PREFIX)),
            _ => None,
        }
    }

    fn point_name(&self, id: u64) -> Option<&str> {
        self.choices
            .points
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.as_str())
    }
}

fn yes_no(v: bool) -> String {
    if v { "yes" } else { "no" }.to_string()
}

fn id_slug(table: &SlugTable, id: Option<u64>) -> String {
    match id {
        Some(id) => table
            .slug_for(&id.to_string())
            .map(String::from)
            .unwrap_or_else(|| id.to_string()),
        None => String::new(),
    }
}

/// Buffer form of an extended field's current value. May end in a
/// `# comment` (subjects of refs) that `parse_3b` strips again.
pub(super) fn render_value(detail: &ItemDetail, key: &str, tables: &TaigaSlugTables) -> String {
    let x = &detail.extra;
    let c = &tables.choices;
    match key {
        "watchers" => x
            .watcher_usernames
            .iter()
            .map(|u| {
                tables
                    .users
                    .slug_for(u)
                    .map(String::from)
                    .unwrap_or_else(|| u.clone())
            })
            .collect::<Vec<_>>()
            .join(", "),
        "user_story" => match x.parent_user_story_ref {
            Some(r) => match detail.parent_user_story_subject.as_deref() {
                Some(s) if !s.is_empty() => format!("{r}  # {}", one_line(s)),
                _ => r.to_string(),
            },
            None => String::new(),
        },
        "sprint" => id_slug(&c.sprints, x.milestone_id),
        "issue_type" => id_slug(&c.issue_types, x.issue_type_id),
        "priority" => id_slug(&c.priorities, x.priority_id),
        "severity" => id_slug(&c.severities, x.severity_id),
        "points" => c
            .choices
            .roles
            .iter()
            .filter_map(|role| {
                let point = c.point_name(*x.points.get(&role.id)?)?;
                let slug = c.roles.slug_for(&role.id.to_string())?;
                Some(format!("{slug}={point}"))
            })
            .collect::<Vec<_>>()
            .join(", "),
        "epics" => {
            if x.epics.is_empty() {
                return String::new();
            }
            let refs: Vec<String> = x.epics.iter().map(|e| e.r#ref.to_string()).collect();
            let subjects: Vec<String> = x.epics.iter().map(|e| one_line(&e.subject)).collect();
            format!("{}  # {}", refs.join(", "), subjects.join("; "))
        }
        "due_date" => x.due_date.clone().unwrap_or_default(),
        "blocked" => yes_no(x.is_blocked),
        "blocked_note" => one_line(&x.blocked_note),
        "client_requirement" => yes_no(x.client_requirement),
        "team_requirement" => yes_no(x.team_requirement),
        "iocaine" => yes_no(x.is_iocaine),
        _ => String::new(),
    }
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_bool(key: &str, raw: &str, errors: &mut Vec<FieldError>) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "yes" | "y" | "true" | "ja" | "1" => "true".into(),
        "no" | "n" | "false" | "nein" | "0" | "" => "false".into(),
        other => {
            errors.push(FieldError {
                message: format!("{key} `{other}` must be `yes` or `no`"),
            });
            "false".into()
        }
    }
}

fn parse_refs(key: &str, raw: &str, errors: &mut Vec<FieldError>) -> Vec<u64> {
    let mut refs: Vec<u64> = Vec::new();
    for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        match item.trim_start_matches('#').parse::<u64>() {
            Ok(r) => refs.push(r),
            Err(_) => errors.push(FieldError {
                message: format!("{key} `{item}` must be a ref number"),
            }),
        }
    }
    refs.sort_unstable();
    refs.dedup();
    refs
}

/// Buffer form → canonical form. Unknown slugs, refs or values add errors.
pub(super) fn resolve_value(
    key: &str,
    raw: &str,
    tables: &TaigaSlugTables,
    errors: &mut Vec<FieldError>,
) -> String {
    let raw = raw.trim();
    let c = &tables.choices;
    match key {
        "watchers" => {
            let mut names: Vec<String> = Vec::new();
            for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                if !item.starts_with(USER_PREFIX) {
                    errors.push(FieldError {
                        message: format!(
                            "watcher `{item}` must be a `{USER_PREFIX}` slug from COMPLETIONS (or empty)"
                        ),
                    });
                    continue;
                }
                match tables.users.original_for(item) {
                    Some(orig) => names.push(orig.to_string()),
                    None => errors.push(FieldError {
                        message: format!("unknown user slug `{item}`"),
                    }),
                }
            }
            names.sort();
            names.dedup();
            names.join(",")
        }
        "user_story" => {
            let refs = parse_refs(key, raw, errors);
            if refs.len() > 1 {
                errors.push(FieldError {
                    message: "user_story takes one ref".into(),
                });
            }
            refs.first().map(u64::to_string).unwrap_or_default()
        }
        "epics" => parse_refs(key, raw, errors)
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(","),
        "sprint" | "issue_type" | "priority" | "severity" => {
            if raw.is_empty() {
                return String::new();
            }
            let (table, prefix) = c.table(key).expect("catalogue field");
            if !raw.starts_with(prefix) {
                errors.push(FieldError {
                    message: format!(
                        "{key} `{raw}` must be a `{prefix}` slug from the COMPLETIONS section"
                    ),
                });
                return String::new();
            }
            match table.original_for(raw) {
                Some(id) => id.to_string(),
                None => {
                    errors.push(FieldError {
                        message: format!("unknown {key} slug `{raw}`"),
                    });
                    String::new()
                }
            }
        }
        "points" => {
            let mut pairs: BTreeMap<u64, u64> = BTreeMap::new();
            for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                let Some((role, point)) = item.split_once('=') else {
                    errors.push(FieldError {
                        message: format!("points `{item}` must look like `{ROLE_PREFIX}role=value`"),
                    });
                    continue;
                };
                let (role, point) = (role.trim(), point.trim());
                let role_id = c.roles.original_for(role).and_then(|id| id.parse().ok());
                let point_id = c
                    .choices
                    .points
                    .iter()
                    .find(|p| p.name == point)
                    .map(|p| p.id);
                match (role_id, point_id) {
                    (Some(r), Some(p)) => {
                        pairs.insert(r, p);
                    }
                    (None, _) => errors.push(FieldError {
                        message: format!("unknown role slug `{role}` in points"),
                    }),
                    (_, None) => errors.push(FieldError {
                        message: format!("unknown point value `{point}` in points"),
                    }),
                }
            }
            pairs
                .iter()
                .map(|(r, p)| format!("{r}={p}"))
                .collect::<Vec<_>>()
                .join(",")
        }
        "due_date" => {
            if !raw.is_empty() && chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d").is_err() {
                errors.push(FieldError {
                    message: format!("due_date `{raw}` must be a date like 2026-03-31"),
                });
            }
            raw.to_string()
        }
        "blocked" | "client_requirement" | "team_requirement" | "iocaine" => {
            parse_bool(key, raw, errors)
        }
        _ => raw.to_string(),
    }
}

/// Canonical form → buffer form, for re-rendering a reopened buffer.
pub(super) fn canonical_to_slug(key: &str, canonical: &str, tables: &TaigaSlugTables) -> String {
    let c = &tables.choices;
    let split = || canonical.split(',').filter(|s| !s.is_empty());
    match key {
        "watchers" => split()
            .map(|u| tables.users.slug_for(u).unwrap_or(u).to_string())
            .collect::<Vec<_>>()
            .join(", "),
        "epics" => split().collect::<Vec<_>>().join(", "),
        "sprint" | "issue_type" | "priority" | "severity" => {
            let (table, _) = c.table(key).expect("catalogue field");
            table.slug_for(canonical).unwrap_or(canonical).to_string()
        }
        "points" => split()
            .filter_map(|pair| {
                let (role, point) = pair.split_once('=')?;
                let slug = c.roles.slug_for(role)?;
                let name = c.point_name(point.parse().ok()?)?;
                Some(format!("{slug}={name}"))
            })
            .collect::<Vec<_>>()
            .join(", "),
        "blocked" | "client_requirement" | "team_requirement" | "iocaine" => {
            yes_no(canonical == "true")
        }
        _ => canonical.to_string(),
    }
}

/// Canonical form of the current value: the rendered value read back the
/// way a saved buffer is read, so an untouched line never counts as change.
pub(super) fn current_canonical(detail: &ItemDetail, key: &str, tables: &TaigaSlugTables) -> String {
    let rendered = render_value(detail, key, tables);
    let raw = rendered.split('#').next().unwrap_or("").trim();
    resolve_value(key, raw, tables, &mut Vec::new())
}

/// Edit-only checks: catalogue fields an issue always has stay set.
pub(super) fn validate_edit(
    editable: &std::collections::HashMap<String, String>,
    errors: &mut Vec<FieldError>,
) {
    for key in REQUIRED_ON_EDIT {
        if editable.get(key).is_some_and(|v| v.trim().is_empty()) {
            errors.push(FieldError {
                message: format!("{key} must not be empty"),
            });
        }
    }
}

/// Completion lines for the catalogues the buffer's type uses.
pub(super) fn completion_lines(tables: &TaigaSlugTables) -> String {
    let c = &tables.choices;
    let mut out = String::new();
    let mut line = |label: &str, values: Vec<&str>| {
        if !values.is_empty() {
            out.push_str(&format!("# {label}: {}\n", values.join(", ")));
        }
    };
    line("sprints", c.sprints.slugs());
    line("roles", c.roles.slugs());
    line(
        "points",
        c.choices.points.iter().map(|p| p.name.as_str()).collect(),
    );
    line("issue_types", c.issue_types.slugs());
    line("priorities", c.priorities.slugs());
    line("severities", c.severities.slugs());
    out
}

/// What one save sends: body fields, and for stories the wanted epics.
#[derive(Debug, Default)]
pub(super) struct WirePlan {
    pub(super) body: Map<String, Value>,
    /// `Some(ids)`: the story should belong to exactly these epics.
    pub(super) epic_ids: Option<Vec<u64>>,
}

pub(super) struct WireCtx<'a> {
    pub(super) client: &'a TaigaClient,
    pub(super) project_id: u64,
    pub(super) members: &'a [TaigaMember],
    pub(super) statuses: &'a [TaigaStatus],
    /// `Some` for an edit (empty values clear, points merge into these);
    /// `None` for a create (empty values keep Taiga's default).
    pub(super) current: Option<&'a ExtraDetail>,
}

/// Canonical changes → wire form. Refs are looked up in Taiga; unknown
/// usernames, statuses or refs come back as errors.
pub(super) async fn to_wire(
    ctx: &WireCtx<'_>,
    changes: &[(String, String)],
) -> Result<WirePlan, Vec<FieldError>> {
    let create = ctx.current.is_none();
    let mut plan = WirePlan::default();
    let mut errors: Vec<FieldError> = Vec::new();
    let id_or_null = |canonical: &str| match canonical.parse::<u64>() {
        Ok(id) => json!(id),
        Err(_) => Value::Null,
    };
    for (key, value) in changes {
        let empty = value.is_empty() || value == "false";
        if create && empty {
            continue;
        }
        let (wire_key, wire_value) = match key.as_str() {
            "status" => match ctx.statuses.iter().find(|s| s.name == *value) {
                Some(s) => ("status", json!(s.id)),
                None => {
                    errors.push(FieldError {
                        message: format!("status `{value}` not in project"),
                    });
                    continue;
                }
            },
            "watchers" => {
                let mut ids: Vec<Value> = Vec::new();
                for name in value.split(',').filter(|s| !s.is_empty()) {
                    match ctx.members.iter().find(|m| m.username == name) {
                        Some(m) => ids.push(json!(m.id)),
                        None => errors.push(FieldError {
                            message: format!("watcher `{name}` not in project"),
                        }),
                    }
                }
                ("watchers", Value::Array(ids))
            }
            "sprint" => ("milestone", id_or_null(value)),
            "issue_type" => ("type", id_or_null(value)),
            "priority" => ("priority", id_or_null(value)),
            "severity" => ("severity", id_or_null(value)),
            "points" => {
                let mut map: Map<String, Value> = ctx
                    .current
                    .map(|x| {
                        x.points
                            .iter()
                            .map(|(r, p)| (r.to_string(), json!(p)))
                            .collect()
                    })
                    .unwrap_or_default();
                for pair in value.split(',').filter(|s| !s.is_empty()) {
                    if let Some((role, point)) = pair.split_once('=') {
                        if let Ok(point) = point.parse::<u64>() {
                            map.insert(role.to_string(), json!(point));
                        }
                    }
                }
                ("points", Value::Object(map))
            }
            "due_date" => (
                "due_date",
                if value.is_empty() {
                    Value::Null
                } else {
                    json!(value)
                },
            ),
            "blocked" => ("is_blocked", json!(value == "true")),
            "blocked_note" => ("blocked_note", json!(value)),
            "client_requirement" => ("client_requirement", json!(value == "true")),
            "team_requirement" => ("team_requirement", json!(value == "true")),
            "iocaine" => ("is_iocaine", json!(value == "true")),
            "user_story" => {
                if value.is_empty() {
                    ("user_story", Value::Null)
                } else {
                    match lookup_ref(ctx, ItemType::UserStory, value).await {
                        Ok(id) => ("user_story", json!(id)),
                        Err(e) => {
                            errors.push(e);
                            continue;
                        }
                    }
                }
            }
            "epics" => {
                let mut ids: Vec<u64> = Vec::new();
                for r in value.split(',').filter(|s| !s.is_empty()) {
                    match lookup_ref(ctx, ItemType::Epic, r).await {
                        Ok(id) => ids.push(id),
                        Err(e) => errors.push(e),
                    }
                }
                plan.epic_ids = Some(ids);
                continue;
            }
            _ => continue,
        };
        plan.body.insert(wire_key.to_string(), wire_value);
    }
    if errors.is_empty() {
        Ok(plan)
    } else {
        Err(errors)
    }
}

async fn lookup_ref(
    ctx: &WireCtx<'_>,
    item_type: ItemType,
    r#ref: &str,
) -> Result<u64, FieldError> {
    let kind = item_type.as_str();
    let n: u64 = r#ref.parse().map_err(|_| FieldError {
        message: format!("{kind} ref `{ref}` is not a number", ref = r#ref),
    })?;
    match item_id_by_ref(ctx.client, item_type, ctx.project_id, n).await {
        Ok(Some(id)) => Ok(id),
        Ok(None) => Err(FieldError {
            message: format!("no {kind} with ref {n} in this project"),
        }),
        Err(e) => Err(FieldError {
            message: format!("{kind} ref {n}: {e}"),
        }),
    }
}

/// Make the story belong to exactly `wanted` epics. Returns how many links
/// changed.
pub(super) async fn apply_epics(
    client: &TaigaClient,
    story_id: u64,
    current: &[u64],
    wanted: &[u64],
) -> Result<usize, String> {
    let mut n = 0;
    for id in wanted.iter().filter(|id| !current.contains(id)) {
        link_epic(client, *id, story_id).await?;
        n += 1;
    }
    for id in current.iter().filter(|id| !wanted.contains(id)) {
        unlink_epic(client, *id, story_id).await?;
        n += 1;
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::NamedChoice;

    // All catalogue entries and names below are invented.
    fn choices() -> ProjectChoices {
        let n = |id: u64, name: &str| NamedChoice {
            id,
            name: name.into(),
        };
        ProjectChoices {
            sprints: vec![n(7, "Sprint Lime"), n(8, "Sprint Plum")],
            roles: vec![n(21, "UX"), n(22, "Back")],
            points: vec![n(31, "?"), n(32, "1/2"), n(33, "3")],
            issue_types: vec![n(41, "Bug")],
            priorities: vec![n(51, "High")],
            severities: vec![n(61, "Minor")],
        }
    }

    fn detail() -> ItemDetail {
        ItemDetail {
            item_type: ItemType::UserStory,
            id: 1,
            r#ref: 2,
            project_id: 3,
            project_slug: None,
            subject: "Pay by invoice".into(),
            description: String::new(),
            status: "New".into(),
            assignees: vec![],
            assignee_usernames: vec![],
            creator: String::new(),
            tags: vec![],
            modified: None,
            version: 1,
            parent_user_story_id: None,
            parent_user_story_subject: None,
            extra: ExtraDetail::default(),
        }
    }

    fn tables(item_type: ItemType) -> TaigaSlugTables {
        let mut t = super::super::edit_full::build_tables(&[], &[], &[]);
        t.choices = ChoiceTables::build(choices(), item_type);
        t
    }

    #[test]
    fn story_tables_drop_issue_catalogues() {
        let t = tables(ItemType::UserStory);
        assert!(t.choices.issue_types.is_empty());
        assert!(!t.choices.roles.is_empty());
        let lines = completion_lines(&t);
        assert!(lines.contains("# sprints: sp_sprint_lime, sp_sprint_plum"));
        assert!(lines.contains("# points: ?, 1/2, 3"));
        assert!(!lines.contains("priorities"));
    }

    #[test]
    fn points_round_trip() {
        let t = tables(ItemType::UserStory);
        let mut errs = Vec::new();
        let canon = resolve_value("points", "rr_ux=1/2, rr_back=3", &t, &mut errs);
        assert!(errs.is_empty(), "{errs:?}");
        assert_eq!(canon, "21=32,22=33");
        assert_eq!(
            canonical_to_slug("points", &canon, &t),
            "rr_ux=1/2, rr_back=3"
        );
    }

    #[test]
    fn unknown_values_are_errors() {
        let t = tables(ItemType::Issue);
        let mut errs = Vec::new();
        resolve_value("priority", "pp_urgent", &t, &mut errs);
        resolve_value("due_date", "31.03.2026", &t, &mut errs);
        resolve_value("blocked", "maybe", &t, &mut errs);
        resolve_value("epics", "x7", &t, &mut errs);
        assert_eq!(errs.len(), 4, "{errs:?}");
    }

    #[test]
    fn untouched_render_has_no_change() {
        let t = tables(ItemType::UserStory);
        let mut d = detail();
        d.extra.milestone_id = Some(8);
        d.extra.points = [(21, 33)].into_iter().collect();
        d.extra.is_blocked = true;
        d.extra.blocked_note = "waits for #12\nand more".into();
        d.extra.epics = vec![EpicLink {
            id: 900,
            r#ref: 4,
            subject: "Checkout".into(),
        }];
        for key in ["sprint", "points", "blocked", "blocked_note", "epics"] {
            let rendered = render_value(&d, key, &t);
            let raw = rendered.split('#').next().unwrap().trim();
            let mut errs = Vec::new();
            let parsed = resolve_value(key, raw, &t, &mut errs);
            assert!(errs.is_empty(), "{key}: {errs:?}");
            assert_eq!(parsed, current_canonical(&d, key, &t), "{key}");
        }
        assert_eq!(render_value(&d, "sprint", &t), "sp_sprint_plum");
        assert_eq!(render_value(&d, "epics", &t), "4  # Checkout");
    }

    #[test]
    fn typed_header_survives_rerender() {
        use super::super::template::{edit_full_fields, parse_3b, render_3b_from_raw};
        let t = tables(ItemType::UserStory);
        let typed = "points: rr_ux=3\nclient_requirement: yes\nblocked: no\n---\n===\n\nBody\n";
        let parsed = parse_3b(typed).expect("typed buffer parses");
        let fields = edit_full_fields(ItemType::UserStory);
        let again = parse_3b(&render_3b_from_raw(&parsed, &fields, &detail(), &t))
            .expect("re-rendered buffer parses");
        for key in ["points", "client_requirement", "blocked"] {
            assert_eq!(again.editable.get(key), parsed.editable.get(key), "{key}");
        }
    }

    #[test]
    fn edit_requires_issue_catalogues() {
        let mut editable = std::collections::HashMap::new();
        editable.insert("priority".to_string(), String::new());
        let mut errs = Vec::new();
        validate_edit(&editable, &mut errs);
        assert_eq!(errs.len(), 1);
    }
}
