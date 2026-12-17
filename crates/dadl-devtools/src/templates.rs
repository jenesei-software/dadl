/// Embedded DADL project template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Template {
    pub name: &'static str,
    pub description: &'static str,
    pub source: &'static str,
}

/// Built-in templates exposed by `dadl init` and the Studio API.
pub const TEMPLATES: &[Template] = &[
    Template {
        name: "blank",
        description: "Minimal single-entity DADL model",
        source: include_str!("../../../templates/blank/dadl.yaml"),
    },
    Template {
        name: "issue-tracker",
        description: "Issue Tracker example with computed fields, permissions, workflows, and views",
        source: include_str!("../../../templates/issue-tracker/dadl.yaml"),
    },
];

/// Find a template by canonical name.
pub fn template_by_name(name: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|template| template.name == name)
}
