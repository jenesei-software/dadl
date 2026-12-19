//! Developer tooling shared by the DADL CLI and Studio dev API.

mod error;
mod eval;
mod graph;
mod inspect;
mod plugin_scaffold;
mod templates;

pub use error::ToolError;
pub use eval::{EvalReport, evaluate_expression};
pub use graph::{EntityGraphReport, GraphNodeReport, GraphReport, dependency_graph};
pub use inspect::{
    EntityInspect, FieldInspect, InspectReport, NavigationInspect, PermissionsInspect,
    TransitionInspect, ViewPageInspect, ViewsInspect, WorkflowInspect, inspect_model,
};
pub use plugin_scaffold::{
    PluginBuildReport, ScaffoldFile, build_plugin_wat, plugin_scaffold_files, plugin_scaffold_wat,
    write_plugin_scaffold,
};
pub use templates::{TEMPLATES, Template, template_by_name};
