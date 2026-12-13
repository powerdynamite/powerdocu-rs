//! Port of AppModuleEntity.cs and the model-driven app parts of
//! CustomizationsEntity.cs (getAppModules, parseAppModule, parseAppModuleSiteMap).

use super::solution::component_type;
use super::table::culture_cmp;
use crate::common::xml::{NodeExt, XNode};

#[derive(Debug, Clone, Default)]
pub struct AppModule {
    pub unique_name: String,
    pub introduced_version: String,
    pub state_code: i32,
    pub status_code: i32,
    pub form_factor: i32,
    pub client_type: i32,
    pub navigation_type: i32,
    pub web_resource_id: String,
    pub optimized_for: String,
    pub localized_names: Vec<(String, String)>,
    pub descriptions: Vec<(String, String)>,
    pub components: Vec<AppModuleComponent>,
    pub security_role_ids: Vec<String>,
    pub app_elements: Vec<AppElement>,
    pub app_settings: Vec<AppSetting>,
    pub site_map: Option<SiteMap>,
}

#[derive(Debug, Clone, Default)]
pub struct AppModuleComponent {
    pub kind: String,
    pub schema_name: String,
    pub id: String,
}

#[derive(Debug, Clone, Default)]
pub struct AppElement {
    pub unique_name: String,
    pub canvas_app_name: String,
    pub display_name: String,
    pub is_customizable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AppSetting {
    pub setting_name: String,
    pub value: String,
    pub is_customizable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SiteMap {
    pub unique_name: String,
    pub enable_collapsible_groups: bool,
    pub show_home: bool,
    pub show_pinned: bool,
    pub show_recents: bool,
    pub localized_names: Vec<(String, String)>,
    pub areas: Vec<SiteMapArea>,
}

#[derive(Debug, Clone, Default)]
pub struct SiteMapArea {
    pub id: String,
    pub title: String,
    pub show_groups: bool,
    pub groups: Vec<SiteMapGroup>,
}

#[derive(Debug, Clone, Default)]
pub struct SiteMapGroup {
    pub id: String,
    pub title: String,
    pub sub_areas: Vec<SiteMapSubArea>,
}

#[derive(Debug, Clone, Default)]
pub struct SiteMapSubArea {
    pub id: String,
    pub title: String,
    pub entity: String,
    pub page: String,
    pub url: String,
    pub icon: String,
    pub vector_icon: String,
}

impl SiteMapSubArea {
    pub fn target_description(&self) -> String {
        if !self.entity.is_empty() {
            format!("Table: {}", self.entity)
        } else if !self.page.is_empty() {
            format!("Custom Page: {}", self.page)
        } else if !self.url.is_empty() {
            format!("URL: {}", self.url)
        } else {
            String::new()
        }
    }
    pub fn title_or_id(&self) -> &str {
        if self.title.is_empty() {
            &self.id
        } else {
            &self.title
        }
    }
}

impl AppModule {
    pub fn display_name(&self) -> String {
        self.localized_names
            .first()
            .map(|l| l.1.clone())
            .unwrap_or_else(|| self.unique_name.clone())
    }
    pub fn description(&self) -> String {
        self.descriptions
            .first()
            .map(|d| d.1.clone())
            .unwrap_or_default()
    }
    pub fn is_active(&self) -> bool {
        self.state_code == 0
    }
    pub fn form_factor_display_name(&self) -> String {
        match self.form_factor {
            1 => "Web".into(),
            2 => "Tablet".into(),
            3 => "Phone".into(),
            n => n.to_string(),
        }
    }
    pub fn client_type_display_name(&self) -> String {
        match self.client_type {
            1 => "Web".into(),
            2 => "Outlook".into(),
            4 => "Unified Interface".into(),
            n => n.to_string(),
        }
    }
    pub fn tables(&self) -> Vec<&AppModuleComponent> {
        self.components
            .iter()
            .filter(|c| c.kind == "Entity")
            .collect()
    }
    pub fn views(&self) -> Vec<&AppModuleComponent> {
        self.components
            .iter()
            .filter(|c| c.kind == "Saved Query")
            .collect()
    }
}

fn text(n: &XNode, path: &str) -> String {
    n.text_at(path).unwrap_or_default()
}
fn int(n: &XNode, path: &str) -> i32 {
    n.text_at(path)
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0)
}
fn localized(n: &XNode, path: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for ln in n.select_all(path) {
        let lang = ln.attr("languagecode").unwrap_or_default();
        let desc = ln.attr("description").unwrap_or_default();
        if !lang.is_empty() && !out.iter().any(|(l, _)| *l == lang) {
            out.push((lang, desc));
        }
    }
    out
}
fn is_true(v: Option<String>) -> bool {
    v.map(|s| s.eq_ignore_ascii_case("true")).unwrap_or(false)
}
fn trim_braces(s: &str) -> String {
    s.trim_matches(|c| c == '{' || c == '}').to_string()
}

/// getFirstTitle: Title with LCID 1033, else the first Title.
fn first_title(n: &XNode) -> String {
    let Some(titles) = n.child("Titles") else {
        return String::new();
    };
    let all = titles.children_named("Title");
    all.iter()
        .find(|t| t.attr("LCID").as_deref() == Some("1033"))
        .or(all.first())
        .and_then(|t| t.attr("Title"))
        .unwrap_or_default()
}

fn parse_site_map(n: XNode) -> SiteMap {
    let mut sm = SiteMap {
        unique_name: text(&n, "SiteMapUniqueName"),
        enable_collapsible_groups: is_true(n.text_at("EnableCollapsibleGroups")),
        show_home: is_true(n.text_at("ShowHome")),
        show_pinned: is_true(n.text_at("ShowPinned")),
        show_recents: is_true(n.text_at("ShowRecents")),
        localized_names: localized(&n, "LocalizedNames/LocalizedName"),
        areas: Vec::new(),
    };
    for a in n.select_all("SiteMap/Area") {
        let mut area = SiteMapArea {
            id: a.attr("Id").unwrap_or_default(),
            show_groups: is_true(a.attr("ShowGroups")),
            title: first_title(&a),
            groups: Vec::new(),
        };
        for g in a.children_named("Group") {
            let mut group = SiteMapGroup {
                id: g.attr("Id").unwrap_or_default(),
                title: first_title(&g),
                sub_areas: Vec::new(),
            };
            for s in g.children_named("SubArea") {
                group.sub_areas.push(SiteMapSubArea {
                    id: s.attr("Id").unwrap_or_default(),
                    entity: s.attr("Entity").unwrap_or_default(),
                    page: s.attr("Page").unwrap_or_default(),
                    url: s.attr("Url").unwrap_or_default(),
                    icon: s.attr("Icon").unwrap_or_default(),
                    vector_icon: s.attr("VectorIcon").unwrap_or_default(),
                    title: first_title(&s),
                });
            }
            area.groups.push(group);
        }
        sm.areas.push(area);
    }
    sm
}

fn parse_app_module(n: XNode) -> AppModule {
    let mut m = AppModule {
        unique_name: text(&n, "UniqueName"),
        introduced_version: text(&n, "IntroducedVersion"),
        web_resource_id: text(&n, "WebResourceId"),
        optimized_for: text(&n, "OptimizedFor"),
        state_code: int(&n, "statecode"),
        status_code: int(&n, "statuscode"),
        form_factor: int(&n, "FormFactor"),
        client_type: int(&n, "ClientType"),
        navigation_type: int(&n, "NavigationType"),
        localized_names: localized(&n, "LocalizedNames/LocalizedName"),
        descriptions: localized(&n, "Descriptions/Description"),
        ..Default::default()
    };
    for c in n.select_all("AppModuleComponents/AppModuleComponent") {
        m.components.push(AppModuleComponent {
            kind: component_type(&c.attr("type").unwrap_or_default()).to_string(),
            schema_name: c.attr("schemaName").unwrap_or_default(),
            id: trim_braces(&c.attr("id").unwrap_or_default()),
        });
    }
    for r in n.select_all("AppModuleRoleMaps/Role") {
        let id = trim_braces(&r.attr("id").unwrap_or_default());
        if !id.is_empty() {
            m.security_role_ids.push(id);
        }
    }
    for e in n.select_all("appelements/appelement") {
        m.app_elements.push(AppElement {
            unique_name: e.attr("uniquename").unwrap_or_default(),
            canvas_app_name: text(&e, "canvasappid/name"),
            display_name: text(&e, "name"),
            is_customizable: e.text_at("iscustomizable").as_deref() == Some("1"),
        });
    }
    for s in n.select_all("appsettings/appsetting") {
        m.app_settings.push(AppSetting {
            setting_name: s.attr("settingdefinitionid.uniquename").unwrap_or_default(),
            value: text(&s, "value"),
            is_customizable: s.text_at("iscustomizable").as_deref() == Some("1"),
        });
    }
    m
}

/// getAppModules: app modules with their site maps, sorted by display name.
pub fn parse_app_modules(root: &XNode) -> Vec<AppModule> {
    let site_maps: Vec<SiteMap> = root
        .select_all("AppModuleSiteMaps/AppModuleSiteMap")
        .into_iter()
        .map(parse_site_map)
        .filter(|s| !s.unique_name.is_empty())
        .collect();
    let mut out: Vec<AppModule> = root
        .select_all("AppModules/AppModule")
        .into_iter()
        .map(|n| {
            let mut m = parse_app_module(n);
            // The last site map with the same unique name wins (dictionary assignment).
            m.site_map = site_maps
                .iter()
                .rev()
                .find(|s| s.unique_name.eq_ignore_ascii_case(&m.unique_name))
                .cloned();
            m
        })
        .collect();
    out.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
    out
}

/// Out-of-the-box Dataverse security role templates (SecurityRoles.cs).
pub fn ootb_role_name(id: &str) -> Option<&'static str> {
    const ROLES: &[(&str, &str)] = &[
        (
            "627090ff-40a3-4053-8790-584edc5be201",
            "System Administrator",
        ),
        ("119f245c-3cc8-4b62-b31c-d1a046ced15d", "System Customizer"),
        ("2d101bb3-5ced-4122-83f1-94d5efde4e3b", "Support User"),
        ("d892cc0b-28c7-4e88-bd92-72f2c366baed", "Delegate"),
        ("236750cd-45ae-4939-ab12-b24b920ced93", "Basic User"),
        ("85937b6b-91a1-46ed-9778-929fc9f61812", "Business Manager"),
        ("29123793-6ae5-4955-9f1a-f10ceb9705f1", "VP of Sales"),
        ("c0ed2f4f-6f92-4691-92ba-78f2931e8fba", "Sales Manager"),
        ("a4be89ff-7c35-4d69-9900-999c3f603e6f", "Salesperson"),
        (
            "ecfd0b44-5720-45e3-ae68-417ddb0fb654",
            "Customer Service Representative",
        ),
        ("1808b939-dd07-4ca7-aa99-ddd2734378f1", "CSR Manager"),
        (
            "09a25608-d28b-4d47-b57c-79271fe6a525",
            "Marketing Professional",
        ),
        ("debec338-bca7-4882-ae04-84e6ddda2984", "Schedule Manager"),
        ("6caba073-59a8-4d6b-8e7b-4ccb50c5166b", "VP of Marketing"),
        ("d9d602db-2761-4170-877f-983494567c08", "Marketing Manager"),
        ("dcd60b89-421c-44ae-bff0-dd6323df885c", "Scheduler"),
        ("b4b40b17-cf37-4ea8-b2c5-b580f2f48654", "Knowledge Manager"),
    ];
    let id = trim_braces(id);
    ROLES
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(&id))
        .map(|(_, v)| *v)
}
