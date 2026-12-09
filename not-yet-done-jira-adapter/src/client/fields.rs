//! Custom-field discovery.
//!
//! Story Points is not a built-in Jira field. Every instance carries it as
//! a *custom* field whose id was assigned when the field was created, so
//! `customfield_10006` on one server names something else on the next. The
//! only portable handle is the field's **name**, and the field catalogue
//! (`/rest/api/2/field`) is what maps that name onto both the REST id and
//! the JQL clause. We resolve it once per client and cache the answer —
//! including a negative one, so an instance without the field pays a
//! single call rather than one per listing.
//!
//! The Epic Link (Jira Software on Server / Data Center) is found the same
//! way: a custom field of the type `gh-epic-link` whose value is the key of
//! the epic. So is the Epic Name (type `gh-epic-label`), which Jira Server
//! requires when an Epic is created.

use serde::Deserialize;

use super::JiraClient;

/// How a discovered custom field is addressed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CustomField {
    /// REST id — what a `fields=` request asks for and what keys the field
    /// inside the returned issue JSON (`customfield_10006`).
    pub(super) id: String,
    /// JQL clause naming the same field (`cf[10006]`). The numeric form is
    /// used rather than the display name because a name containing spaces
    /// has to be quoted and stops being unambiguous the moment a second
    /// field shares it — which is exactly the case here, since several
    /// plugins ship their own "… story points".
    pub(super) clause: String,
}

/// Field names that mean "the story-points estimate", most specific first.
/// `story points` is what Jira Server / Data Center calls it, `story point
/// estimate` is the Cloud name. Matching is case-insensitive and exact, so
/// neighbours like "Original story points" (Portfolio) never win.
const STORY_POINT_NAMES: &[&str] = &["story points", "story point estimate"];

/// Custom-field *type* keys that identify a story-points field when no name
/// matched — a localised instance renames the field but keeps the type.
/// `original-story-points` is excluded by the `!contains` guard below.
const STORY_POINT_TYPE_MARKER: &str = "story-points";

/// Custom-field type key of the Epic Link. The type is matched before the
/// name because a localised instance renames the field ("Epic-Verknüpfung")
/// but keeps the type.
const EPIC_LINK_TYPE: &str = "com.pyxis.greenhopper.jira:gh-epic-link";

/// Field name of the Epic Link where the catalogue carries no type.
const EPIC_LINK_NAME: &str = "epic link";

/// Custom-field type key of the Epic Name, matched before the name like
/// [`EPIC_LINK_TYPE`].
const EPIC_NAME_TYPE: &str = "com.pyxis.greenhopper.jira:gh-epic-label";

/// Field name of the Epic Name where the catalogue carries no type.
const EPIC_NAME_NAME: &str = "epic name";

#[derive(Deserialize)]
struct FieldEntry {
    id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    schema: Option<FieldSchema>,
}

#[derive(Deserialize)]
struct FieldSchema {
    #[serde(default)]
    custom: Option<String>,
    #[serde(default, rename = "customId")]
    custom_id: Option<i64>,
}

/// Build the addressing pair from a raw field id. Accepts what a user is
/// likely to write in the config — `customfield_10006` or the bare `10006`
/// — and returns `None` for anything without a numeric id, because the JQL
/// clause cannot be formed without it.
pub(super) fn custom_field_from_id(raw: &str) -> Option<CustomField> {
    let raw = raw.trim();
    let digits = raw.rsplit('_').next().unwrap_or(raw);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(CustomField {
        id: format!("customfield_{digits}"),
        clause: format!("cf[{digits}]"),
    })
}

/// The addressing pair of a catalogue entry.
fn entry_to_field(e: &FieldEntry) -> Option<CustomField> {
    match e.schema.as_ref().and_then(|s| s.custom_id) {
        Some(id) => Some(CustomField {
            id: e.id.clone(),
            clause: format!("cf[{id}]"),
        }),
        // No `customId` in the catalogue — derive it from the id, which
        // for a custom field always carries the number.
        None => custom_field_from_id(&e.id),
    }
}

/// The first entry whose name is `wanted`, ignoring case.
fn named<'a>(fields: &'a [FieldEntry], wanted: &str) -> Option<&'a FieldEntry> {
    fields.iter().find(|e| {
        e.name
            .as_deref()
            .is_some_and(|n| n.trim().eq_ignore_ascii_case(wanted))
    })
}

/// Pick the story-points field out of a field catalogue. Name match first
/// (it is what a human configured the board with), field type second.
fn pick_story_points(fields: &[FieldEntry]) -> Option<CustomField> {
    for wanted in STORY_POINT_NAMES {
        if let Some(e) = named(fields, wanted) {
            return entry_to_field(e);
        }
    }

    fields
        .iter()
        .find(|e| {
            e.schema
                .as_ref()
                .and_then(|s| s.custom.as_deref())
                .is_some_and(|c| {
                    c.contains(STORY_POINT_TYPE_MARKER) && !c.contains("original-story-points")
                })
        })
        .and_then(entry_to_field)
}

/// Pick a custom field out of a field catalogue: field type first, name
/// second.
fn pick_by_type(fields: &[FieldEntry], type_key: &str, name: &str) -> Option<CustomField> {
    fields
        .iter()
        .find(|e| {
            e.schema
                .as_ref()
                .and_then(|s| s.custom.as_deref())
                .is_some_and(|c| c == type_key)
        })
        .or_else(|| named(fields, name))
        .and_then(entry_to_field)
}

/// Pick the Epic Link field out of a field catalogue.
fn pick_epic_link(fields: &[FieldEntry]) -> Option<CustomField> {
    pick_by_type(fields, EPIC_LINK_TYPE, EPIC_LINK_NAME)
}

/// Pick the Epic Name field out of a field catalogue.
fn pick_epic_name(fields: &[FieldEntry]) -> Option<CustomField> {
    pick_by_type(fields, EPIC_NAME_TYPE, EPIC_NAME_NAME)
}

/// Render a text custom-field value as a table cell; absent or `null` is
/// the empty cell.
pub(super) fn text_cell(value: Option<&serde_json::Value>) -> String {
    match value {
        None | Some(serde_json::Value::Null) => String::new(),
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

/// Render a numeric custom-field value as a table cell. An absent or `null`
/// value is the empty cell (most issues carry no estimate), a whole number
/// drops the `.0` serde hands back so the common estimate reads `5` rather
/// than `5.0`, and a fractional one keeps its digits (`2.5`).
pub(super) fn number_cell(value: Option<&serde_json::Value>) -> String {
    match value {
        None | Some(serde_json::Value::Null) => String::new(),
        Some(serde_json::Value::Number(n)) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 => format!("{}", f as i64),
            Some(f) => format!("{f}"),
            None => n.to_string(),
        },
        // Some deployments back the field with a text or select field.
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

impl JiraClient {
    /// The instance's story-points field, or `None` when it has none.
    ///
    /// Resolved once per client: a configured override short-circuits the
    /// lookup entirely, otherwise the field catalogue is fetched and
    /// searched. A *transport* failure is not cached — the column simply
    /// stays blank for that listing and the next one retries — while a
    /// catalogue that genuinely has no story-points field caches the
    /// negative answer.
    pub(super) async fn story_points_field(&self) -> Option<&CustomField> {
        if let Some(configured) = &self.story_points_override {
            return Some(configured);
        }
        self.story_points
            .get_or_try_init(|| async { Ok::<_, String>(pick_story_points(&self.field_catalogue().await?)) })
            .await
            .ok()
            .and_then(|f| f.as_ref())
    }

    /// The instance's Epic Link field, or `None` when it has none. Cached
    /// like [`Self::story_points_field`].
    pub(super) async fn epic_link_field(&self) -> Option<&CustomField> {
        self.epic_link
            .get_or_try_init(|| async { Ok::<_, String>(pick_epic_link(&self.field_catalogue().await?)) })
            .await
            .ok()
            .and_then(|f| f.as_ref())
    }

    /// The instance's Epic Name field, or `None` when it has none. Cached
    /// like [`Self::story_points_field`].
    pub(super) async fn epic_name_field(&self) -> Option<&CustomField> {
        self.epic_name
            .get_or_try_init(|| async {
                Ok::<_, String>(pick_epic_name(&self.field_catalogue().await?))
            })
            .await
            .ok()
            .and_then(|f| f.as_ref())
    }

    /// The field catalogue (`/rest/api/2/field`), fetched fresh: each
    /// field that needs it caches its own answer.
    async fn field_catalogue(&self) -> Result<Vec<FieldEntry>, String> {
        let url = format!("{}/rest/api/2/field", self.base_url);
        let resp = self.send("GET", &url, self.http.get(&url)).await?;
        let resp = self.check_status("GET", &url, resp).await?;
        let body_text = resp
            .text()
            .await
            .map_err(|e| format!("Failed to read response: {e}"))?;
        serde_json::from_str(&body_text)
            .map_err(|e| format!("Failed to parse Jira field catalogue: {e}"))
    }

    /// Put an issue into an epic (`Some(epic key)`) or take it out of its
    /// epic (`None`).
    pub async fn set_epic_link(&self, key: &str, epic: Option<&str>) -> Result<(), String> {
        let field = self.epic_link_field().await.ok_or_else(|| {
            "this Jira instance has no Epic Link field -- nothing written".to_string()
        })?;
        let value = match epic {
            None => serde_json::Value::Null,
            Some(e) => serde_json::json!(e),
        };
        let mut fields = serde_json::Map::new();
        fields.insert(field.id.clone(), value);
        self.update_fields(key, fields).await
    }

    /// JQL clause ordering by story points (`cf[10006]`), or `None` when the
    /// instance has no such field. Owned so the caller can hold it across
    /// the `await` that issues the search.
    pub async fn story_points_jql_clause(&self) -> Option<String> {
        self.story_points_field().await.map(|f| f.clause.clone())
    }

    /// Write the story-points estimate of an issue; `None` clears it.
    ///
    /// A PUT of its own rather than one more argument to
    /// `update_issue_full`: the field id is not known until the catalogue
    /// has been asked, and only a caller that actually names an estimate
    /// should pay for that lookup. A write that sets header fields *and*
    /// the estimate therefore costs two requests -- rare enough, and the
    /// alternative is threading an instance-specific field id through
    /// every caller of the header write.
    pub async fn set_story_points(&self, key: &str, points: Option<f64>) -> Result<(), String> {
        let field = self.story_points_field().await.ok_or_else(|| {
            "this Jira instance has no story-points field -- nothing written".to_string()
        })?;
        // Whole numbers go over as integers: a board that stores the
        // estimate as text shows `5`, not `5.0`.
        let value = match points {
            None => serde_json::Value::Null,
            Some(n) if n.fract() == 0.0 => serde_json::json!(n as i64),
            Some(n) => serde_json::json!(n),
        };
        let mut fields = serde_json::Map::new();
        fields.insert(field.id.clone(), value);
        self.update_fields(key, fields).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, name: &str, custom: &str, custom_id: Option<i64>) -> FieldEntry {
        FieldEntry {
            id: id.into(),
            name: Some(name.into()),
            schema: Some(FieldSchema {
                custom: Some(custom.into()),
                custom_id,
            }),
        }
    }

    /// The catalogue of a real Server instance carries several fields whose
    /// name contains "story points". Only the exact name may win — picking
    /// the Portfolio field would show a second, unrelated estimate.
    #[test]
    fn exact_name_beats_a_neighbouring_original_story_points() {
        let fields = vec![
            entry(
                "customfield_10500",
                "Original story points",
                "com.example.jpo:jpo-custom-field-original-story-points",
                Some(10500),
            ),
            entry(
                "customfield_10006",
                "Story Points",
                "com.atlassian.jira.plugin.system.customfieldtypes:float",
                Some(10006),
            ),
        ];
        let picked = pick_story_points(&fields).expect("story points found");
        assert_eq!(picked.id, "customfield_10006");
        assert_eq!(picked.clause, "cf[10006]");
    }

    /// Jira Cloud names the same thing "Story point estimate".
    #[test]
    fn cloud_field_name_is_recognised() {
        let fields = vec![entry(
            "customfield_10016",
            "Story point estimate",
            "com.atlassian.jira.plugin.system.customfieldtypes:float",
            Some(10016),
        )];
        assert_eq!(
            pick_story_points(&fields).expect("found").id,
            "customfield_10016"
        );
    }

    /// A localised instance renames the field but keeps the plugin type, so
    /// the type marker is the fallback — and it must still not fall for the
    /// Portfolio "original story points" type.
    #[test]
    fn falls_back_to_the_field_type_when_no_name_matches() {
        let fields = vec![
            entry(
                "customfield_10500",
                "Urspruengliche Story Punkte",
                "com.example.jpo:jpo-custom-field-original-story-points",
                Some(10500),
            ),
            entry(
                "customfield_10007",
                "Story Punkte",
                "com.pyxis.greenhopper.jira:gh-story-points",
                Some(10007),
            ),
        ];
        assert_eq!(
            pick_story_points(&fields).expect("found").id,
            "customfield_10007"
        );
    }

    /// An instance without the field must resolve to a cached `None` rather
    /// than to some arbitrary float column.
    #[test]
    fn an_instance_without_the_field_yields_none() {
        let fields = vec![entry(
            "customfield_10001",
            "Business Value",
            "com.atlassian.jira.plugin.system.customfieldtypes:float",
            Some(10001),
        )];
        assert!(pick_story_points(&fields).is_none());
    }

    /// The config override is what a user types, so both spellings parse
    /// and anything without a numeric id is rejected (no clause could be
    /// built from it).
    #[test]
    fn override_accepts_both_spellings_and_rejects_the_rest() {
        let expected = CustomField {
            id: "customfield_10006".into(),
            clause: "cf[10006]".into(),
        };
        assert_eq!(custom_field_from_id("customfield_10006"), Some(expected));
        assert_eq!(
            custom_field_from_id(" 10006 ").map(|f| f.clause),
            Some("cf[10006]".into())
        );
        assert!(custom_field_from_id("summary").is_none());
        assert!(custom_field_from_id("").is_none());
    }

    /// The Epic Link is found by its type even when the name is localised,
    /// and by its name when the catalogue carries no type.
    #[test]
    fn epic_link_by_type_then_by_name() {
        let fields = vec![
            entry(
                "customfield_10100",
                "Epic Name",
                EPIC_NAME_TYPE,
                Some(10100),
            ),
            entry("customfield_10101", "Epic-Verknuepfung", EPIC_LINK_TYPE, Some(10101)),
        ];
        assert_eq!(pick_epic_link(&fields).expect("found").id, "customfield_10101");

        let untyped = vec![FieldEntry {
            id: "customfield_10200".into(),
            name: Some("Epic Link".into()),
            schema: None,
        }];
        assert_eq!(pick_epic_link(&untyped).expect("found").clause, "cf[10200]");
        assert!(pick_epic_link(&fields[..1]).is_none());
    }

    /// The Epic Name is found by its type even when the name is localised,
    /// and by its name when the catalogue carries no type.
    #[test]
    fn epic_name_by_type_then_by_name() {
        let fields = vec![
            entry("customfield_10101", "Epic Link", EPIC_LINK_TYPE, Some(10101)),
            entry("customfield_10100", "Epic-Name", EPIC_NAME_TYPE, Some(10100)),
        ];
        assert_eq!(
            pick_epic_name(&fields).expect("found").id,
            "customfield_10100"
        );

        let untyped = vec![FieldEntry {
            id: "customfield_10200".into(),
            name: Some("Epic Name".into()),
            schema: None,
        }];
        assert_eq!(pick_epic_name(&untyped).expect("found").clause, "cf[10200]");
        assert!(pick_epic_name(&fields[..1]).is_none());
    }

    /// The Epic Link value is the epic's key as a plain string.
    #[test]
    fn text_cell_reads_the_key_and_blanks_null() {
        assert_eq!(text_cell(Some(&serde_json::json!("PROJ-7"))), "PROJ-7");
        assert_eq!(text_cell(Some(&serde_json::Value::Null)), "");
        assert_eq!(text_cell(None), "");
    }

    /// Estimates are entered as whole numbers but come back as floats; the
    /// column must not read `5.0` where the board reads `5`.
    #[test]
    fn number_cell_drops_a_trailing_zero_but_keeps_halves() {
        let n = |s: &str| serde_json::from_str::<serde_json::Value>(s).unwrap();
        assert_eq!(number_cell(Some(&n("5.0"))), "5");
        assert_eq!(number_cell(Some(&n("13"))), "13");
        assert_eq!(number_cell(Some(&n("2.5"))), "2.5");
        assert_eq!(number_cell(Some(&n("null"))), "");
        assert_eq!(number_cell(None), "");
    }
}
