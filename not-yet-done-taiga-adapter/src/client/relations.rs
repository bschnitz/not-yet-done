//! Project choices and item relations for the extended edit/create fields:
//! - [`fetch_project_choices`] reads sprints, roles, points, issue types,
//!   priorities and severities from the project detail (one GET)
//! - [`item_id_by_ref`] resolves a project-scoped `ref` to an item id
//! - [`link_epic`] / [`unlink_epic`] add or remove a user story from an epic

use not_yet_done_content::http_log;
use serde_json::{Value, json};

use super::TaigaClient;
use super::query::ItemType;

/// One entry of a project catalogue (sprint, role, point, priority, …).
#[derive(Clone, Debug, PartialEq)]
pub struct NamedChoice {
    pub id: u64,
    pub name: String,
}

/// The catalogues the extended fields choose from. Roles are only the
/// computable ones: Taiga estimates user stories per computable role.
#[derive(Clone, Debug, Default)]
pub struct ProjectChoices {
    pub sprints: Vec<NamedChoice>,
    pub roles: Vec<NamedChoice>,
    pub points: Vec<NamedChoice>,
    pub issue_types: Vec<NamedChoice>,
    pub priorities: Vec<NamedChoice>,
    pub severities: Vec<NamedChoice>,
}

/// GET `/api/v1/projects/{id}` and read its catalogues. Not cached: sprints
/// come and go, and an edit needs the current list.
pub async fn fetch_project_choices(
    client: &TaigaClient,
    project_id: u64,
) -> Result<ProjectChoices, String> {
    let url = format!("{}/api/v1/projects/{project_id}", client.base_url);
    let headers = client.auth_headers()?;
    let resp = client
        .send("GET", &url, client.http.get(&url).headers(headers.clone()))
        .await?;
    let resp = http_log::check_status("GET", &url, resp).await?;
    let raw: Value = resp
        .json()
        .await
        .map_err(|e| format!("project parse: {e}"))?;
    Ok(project_choices_from(&raw))
}

/// Parse the catalogues out of a project detail payload. Lists keep the
/// project's `order`; roles keep only `computable: true` entries.
pub fn project_choices_from(raw: &Value) -> ProjectChoices {
    let list = |key: &str, only_computable: bool| -> Vec<NamedChoice> {
        let mut rows: Vec<(i64, NamedChoice)> = raw
            .get(key)
            .and_then(|x| x.as_array())
            .map(|arr| {
                arr.iter()
                    .filter(|v| {
                        !only_computable
                            || v.get("computable").and_then(|x| x.as_bool()) == Some(true)
                    })
                    .filter_map(|v| {
                        let id = v.get("id").and_then(|x| x.as_u64())?;
                        let name = v.get("name").and_then(|x| x.as_str())?.to_string();
                        let order = v.get("order").and_then(|x| x.as_i64()).unwrap_or(0);
                        Some((order, NamedChoice { id, name }))
                    })
                    .collect()
            })
            .unwrap_or_default();
        rows.sort_by_key(|(order, _)| *order);
        rows.into_iter().map(|(_, c)| c).collect()
    };
    ProjectChoices {
        sprints: list("milestones", false),
        roles: list("roles", true),
        points: list("points", false),
        issue_types: list("issue_types", false),
        priorities: list("priorities", false),
        severities: list("severities", false),
    }
}

/// GET `/api/v1/{type}/by_ref?ref=N&project=P`. `Ok(None)` when the project
/// has no item of that type with this ref.
pub async fn item_id_by_ref(
    client: &TaigaClient,
    item_type: ItemType,
    project_id: u64,
    r#ref: u64,
) -> Result<Option<u64>, String> {
    let url = format!(
        "{}/api/v1/{}/by_ref?ref={ref}&project={project_id}",
        client.base_url,
        item_type.url_segment(),
        ref = r#ref,
    );
    let headers = client.auth_headers()?;
    let resp = client
        .send("GET", &url, client.http.get(&url).headers(headers.clone()))
        .await?;
    if resp.status().as_u16() == 404 {
        http_log::log_response("GET", &url, 404);
        return Ok(None);
    }
    let resp = http_log::check_status("GET", &url, resp).await?;
    let raw: Value = resp
        .json()
        .await
        .map_err(|e| format!("by_ref parse: {e}"))?;
    Ok(raw.get("id").and_then(|x| x.as_u64()))
}

/// POST `/api/v1/epics/{epic}/related_userstories` — add a user story.
pub async fn link_epic(client: &TaigaClient, epic_id: u64, story_id: u64) -> Result<(), String> {
    let url = format!(
        "{}/api/v1/epics/{epic_id}/related_userstories",
        client.base_url
    );
    let headers = client.auth_headers()?;
    let payload = json!({ "epic": epic_id, "user_story": story_id });
    let resp = client
        .send(
            "POST",
            &url,
            client.http.post(&url).headers(headers.clone()).json(&payload),
        )
        .await?;
    http_log::check_status("POST", &url, resp).await?;
    Ok(())
}

/// DELETE `/api/v1/epics/{epic}/related_userstories/{story}` — remove it.
pub async fn unlink_epic(client: &TaigaClient, epic_id: u64, story_id: u64) -> Result<(), String> {
    let url = format!(
        "{}/api/v1/epics/{epic_id}/related_userstories/{story_id}",
        client.base_url
    );
    let headers = client.auth_headers()?;
    let resp = client
        .send(
            "DELETE",
            &url,
            client.http.delete(&url).headers(headers.clone()),
        )
        .await?;
    http_log::check_status("DELETE", &url, resp).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_keep_order_and_computable_roles() {
        // Invented project payload.
        let raw = json!({
            "milestones": [{"id": 2, "name": "Sprint B", "order": 2},
                           {"id": 1, "name": "Sprint A", "order": 1}],
            "roles": [{"id": 5, "name": "UX", "computable": true, "order": 1},
                      {"id": 6, "name": "Stakeholder", "computable": false, "order": 2}],
            "points": [{"id": 9, "name": "?", "order": 1}],
            "priorities": [{"id": 3, "name": "High", "order": 1}],
        });
        let c = project_choices_from(&raw);
        let names = |v: &[NamedChoice]| v.iter().map(|c| c.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&c.sprints), ["Sprint A", "Sprint B"]);
        assert_eq!(names(&c.roles), ["UX"]);
        assert_eq!(names(&c.priorities), ["High"]);
        assert!(c.severities.is_empty());
    }
}
