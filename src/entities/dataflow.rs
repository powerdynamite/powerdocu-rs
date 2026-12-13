//! Port of DataflowEntity.cs and CustomizationsEntity.getDataflows.

use serde_json::Value;

use super::table::culture_cmp;
use crate::common::xml::{NodeExt, XNode};

#[derive(Debug, Clone, Default)]
pub struct Dataflow {
    pub dataflow_id: Option<String>,
    pub name: Option<String>,
    pub original_dataflow_id: Option<String>,
    pub internal_version: Option<String>,
    pub is_customizable: bool,
    pub state_code: i32,
    pub status_code: i32,
    /// Raw Power Query M code.
    pub mashup_document: Option<String>,

    pub document_locale: Option<String>,
    pub fast_combine: bool,
    pub allow_native_queries: bool,
    pub skip_automatic_type_and_header_detection: bool,
    pub disable_auto_anonymous_connection_upsert: bool,
    pub host_context_type: Option<String>,
    pub host_environment_id: Option<String>,
    pub queries: Vec<DataflowQuery>,

    pub dataflow_type: Option<String>,
    pub owner_name: Option<String>,
    pub created_time: Option<String>,
    pub last_update_time: Option<String>,
    pub publish_status: Option<String>,
    pub connection_overrides: Vec<ConnectionOverride>,

    pub output_file_format: Option<String>,
    pub refresh_settings: Option<RefreshSettings>,
}

#[derive(Debug, Clone, Default)]
pub struct DataflowQuery {
    pub query_id: Option<String>,
    pub query_name: Option<String>,
    pub entity_name: Option<String>,
    pub load_enabled: bool,
    pub delete_existing_data_on_load: bool,
    pub is_calculated_entity: bool,
    pub is_linked_entity: bool,
    pub result_type_name: Option<String>,
    pub field_mappings: Vec<FieldMapping>,
}

#[derive(Debug, Clone, Default)]
pub struct FieldMapping {
    pub destination_field_name: String,
    pub source_column_name: Option<String>,
    pub destination_field_type: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ConnectionOverride {
    pub path: Option<String>,
    pub kind: Option<String>,
    pub provider: Option<String>,
    pub environment_name: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RefreshSettings {
    pub refresh_period: Option<String>,
    pub schedule_refresh_type: Option<String>,
    pub start_date_time: Option<String>,
    pub time_based_refresh_period: Option<String>,
    pub time_zone_id: Option<String>,
}

impl Dataflow {
    pub fn display_name(&self) -> String {
        match self.name.as_deref() {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => self.dataflow_id.clone().unwrap_or_default(),
        }
    }

    pub fn state_label(&self) -> &'static str {
        match self.state_code {
            0 => "Active",
            1 => "Inactive",
            _ => "Unknown",
        }
    }

    pub fn status_label(&self) -> &'static str {
        match self.status_code {
            1 => "Active",
            2 => "Inactive",
            _ => "Unknown",
        }
    }
}

/// `JToken.Value<string>()` of Newtonsoft.Json. `JObject.Parse` reads ISO
/// date strings as DateTime; their string form is then the invariant culture
/// form "MM/dd/yyyy HH:mm:ss". Times with an offset become local time; we
/// use UTC so that the output does not depend on the machine.
fn jstr(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::Null => None,
        Value::String(s) => Some(newtonsoft_date(s).unwrap_or_else(|| s.clone())),
        Value::Bool(b) => Some(if *b { "True" } else { "False" }.to_string()),
        Value::Number(n) => Some(n.to_string()),
        other => Some(other.to_string()),
    }
}

fn newtonsoft_date(s: &str) -> Option<String> {
    let b = s.as_bytes();
    if b.len() < 19 || !b[0].is_ascii_digit() || b[4] != b'-' || b[10] != b'T' {
        return None;
    }
    const FMT: &str = "%m/%d/%Y %H:%M:%S";
    if let Ok(d) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(d.with_timezone(&chrono::Utc).format(FMT).to_string());
    }
    chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f")
        .ok()
        .map(|d| d.format(FMT).to_string())
}

fn jbool(v: Option<&Value>) -> bool {
    v.and_then(Value::as_bool).unwrap_or(false)
}

fn parse_json(s: &str) -> Option<serde_json::Map<String, Value>> {
    match serde_json::from_str::<Value>(s).ok()? {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

fn apply_mashup_settings(df: &mut Dataflow, json: &str) {
    let Some(settings) = parse_json(json) else {
        return;
    };
    df.document_locale = jstr(settings.get("DocumentLocale"));
    df.fast_combine = jbool(settings.get("FastCombine"));
    df.allow_native_queries = jbool(settings.get("AllowNativeQueries"));
    df.skip_automatic_type_and_header_detection =
        jbool(settings.get("SkipAutomaticTypeAndHeaderDetection"));
    df.disable_auto_anonymous_connection_upsert =
        jbool(settings.get("DisableAutoAnonymousConnectionUpsert"));
    if let Some(hc) = settings.get("HostContext").filter(|v| !v.is_null()) {
        df.host_context_type = jstr(hc.get("Type"));
        df.host_environment_id = jstr(hc.get("Details").and_then(|d| d.get("EnvironmentId")));
    }
    if let Some(Value::Object(qm)) = settings.get("QueriesMetadata") {
        for (key, q) in qm {
            let Value::Object(q) = q else { continue };
            let mut query = DataflowQuery {
                query_id: jstr(q.get("QueryId")),
                query_name: jstr(q.get("QueryName")).or_else(|| Some(key.clone())),
                entity_name: jstr(q.get("EntityName")),
                load_enabled: jbool(q.get("LoadEnabled")),
                delete_existing_data_on_load: jbool(q.get("DeleteExistingDataOnLoad")),
                is_calculated_entity: jbool(q.get("LastKnownIsCalculatedEntity")),
                is_linked_entity: jbool(q.get("LastKnownIsLinkedEntity")),
                result_type_name: jstr(q.get("LastKnownResultTypeName")),
                field_mappings: Vec::new(),
            };
            if let Some(Value::Object(fm)) = q.get("FieldsMetadata") {
                for (fk, f) in fm {
                    if !f.is_object() {
                        continue;
                    }
                    query.field_mappings.push(FieldMapping {
                        destination_field_name: fk.clone(),
                        source_column_name: jstr(f.get("SourceColumnName")),
                        destination_field_type: jstr(f.get("DestinationFieldType")),
                    });
                }
            }
            df.queries.push(query);
        }
    }
    if let Some(m) = jstr(settings.get("DataflowMetadata"))
        .filter(|s| !s.is_empty())
        .and_then(|s| parse_json(&s))
    {
        df.dataflow_type = jstr(m.get("DataflowType"));
        df.owner_name = jstr(m.get("OwnerName"));
        df.created_time = jstr(m.get("CreatedTime"));
        df.last_update_time = jstr(m.get("LastUpdateTime"));
        df.publish_status = jstr(
            m.get("DataflowPublishMetadata")
                .and_then(|p| p.get("PublishStatus")),
        );
        if let Some(Value::Array(cos)) = m.get("ConnectionOverrides") {
            for co in cos {
                df.connection_overrides.push(ConnectionOverride {
                    path: jstr(co.get("Path")),
                    kind: jstr(co.get("Kind")),
                    provider: jstr(co.get("Provider")),
                    environment_name: jstr(co.get("EnvironmentName")),
                });
            }
        }
    }
    if let Some(d) = jstr(settings.get("Dataflow"))
        .filter(|s| !s.is_empty())
        .and_then(|s| parse_json(&s))
    {
        df.output_file_format = jstr(d.get("ppdf:outputFileFormat"));
    }
}

pub fn parse_dataflows(root: &XNode) -> Vec<Dataflow> {
    let mut out = Vec::new();
    for n in root.select_all("msdyn_dataflows/msdyn_dataflow") {
        let int = |p: &str| {
            n.text_at(p)
                .and_then(|t| t.trim().parse().ok())
                .unwrap_or(0)
        };
        let mut df = Dataflow {
            dataflow_id: n.attr("msdyn_dataflowid"),
            name: n.text_at("msdyn_name"),
            original_dataflow_id: n.text_at("msdyn_originaldataflowid"),
            internal_version: n.text_at("msdyn_internalversion"),
            is_customizable: n.is_one("iscustomizable"),
            state_code: int("statecode"),
            status_code: int("statuscode"),
            mashup_document: n.text_at("msdyn_mashupdocument"),
            ..Default::default()
        };
        if let Some(s) = n.text_at("msdyn_mashupsettings").filter(|s| !s.is_empty()) {
            apply_mashup_settings(&mut df, &s);
        }
        if let Some(r) = n
            .text_at("msdyn_refreshsettings")
            .filter(|s| !s.is_empty())
            .and_then(|s| parse_json(&s))
        {
            df.refresh_settings = Some(RefreshSettings {
                refresh_period: jstr(r.get("RefreshPeriod")),
                schedule_refresh_type: jstr(r.get("ScheduleRefreshType")),
                start_date_time: jstr(r.get("StartDateTime")),
                time_based_refresh_period: jstr(r.get("TimeBasedRefreshPeriod")),
                time_zone_id: jstr(r.get("TimeZoneId")),
            });
        }
        out.push(df);
    }
    out.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_like_newtonsoft() {
        assert_eq!(
            newtonsoft_date("2025-01-20T04:25:09.5227554+00:00").as_deref(),
            Some("01/20/2025 04:25:09")
        );
        assert_eq!(newtonsoft_date("Sample"), None);
        assert_eq!(jstr(Some(&Value::Bool(true))).as_deref(), Some("True"));
    }

    #[test]
    fn parses_dataflow_xml() {
        let settings = serde_json::json!({
            "DocumentLocale": "en-US",
            "FastCombine": true,
            "HostContext": {"Type": "CdsT", "Details": {"EnvironmentId": "env"}},
            "QueriesMetadata": {"Q1": {"QueryId": "id1", "EntityName": "account", "LoadEnabled": true,
                "FieldsMetadata": {"name": {"SourceColumnName": "Name", "DestinationFieldType": "Text"}}}},
            "DataflowMetadata": "{\"DataflowType\":\"Cdst\",\"ConnectionOverrides\":[{\"Kind\":\"OData\",\"Path\":\"p\"}]}",
            "Dataflow": "{\"ppdf:outputFileFormat\":\"Csv\"}"
        })
        .to_string();
        let xml = format!(
            "<ImportExportXml><msdyn_dataflows><msdyn_dataflow msdyn_dataflowid=\"d1\"><msdyn_name>B</msdyn_name><statecode>1</statecode><statuscode>2</statuscode><msdyn_mashupsettings>{}</msdyn_mashupsettings><msdyn_refreshsettings>{{\"RefreshPeriod\":\"1\"}}</msdyn_refreshsettings></msdyn_dataflow><msdyn_dataflow msdyn_dataflowid=\"a0\"/></msdyn_dataflows></ImportExportXml>",
            settings.replace('&', "&amp;").replace('<', "&lt;")
        );
        let doc = crate::common::xml::parse(xml).unwrap();
        let dfs = parse_dataflows(&doc.root_element());
        assert_eq!(dfs.len(), 2);
        assert_eq!(dfs[0].display_name(), "a0");
        let d = &dfs[1];
        assert_eq!(d.state_label(), "Inactive");
        assert_eq!(d.status_label(), "Inactive");
        assert!(d.fast_combine);
        assert_eq!(d.host_environment_id.as_deref(), Some("env"));
        assert_eq!(d.queries[0].query_name.as_deref(), Some("Q1"));
        assert_eq!(
            d.queries[0].field_mappings[0].source_column_name.as_deref(),
            Some("Name")
        );
        assert_eq!(d.dataflow_type.as_deref(), Some("Cdst"));
        assert_eq!(d.connection_overrides.len(), 1);
        assert_eq!(d.output_file_format.as_deref(), Some("Csv"));
        assert_eq!(
            d.refresh_settings
                .as_ref()
                .unwrap()
                .refresh_period
                .as_deref(),
            Some("1")
        );
    }
}
