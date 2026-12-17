use clap::{Parser, Subcommand, ValueEnum};
use dadl_analyzer::{CheckResult, check_document};
use dadl_devtools::{
    GraphReport, InspectReport, ToolError, dependency_graph, evaluate_expression, inspect_model,
    template_by_name,
};
use dadl_model::{ApplicationModel, Diagnostic};
use dadl_parser::DocumentFormat;
use serde::Serialize;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "dadl", version, about = "DADL language toolchain")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate a DADL document and report diagnostics
    Check {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
        format: OutputFormat,
        /// Print the normalized Application Model as canonical JSON
        #[arg(long)]
        print_model: bool,
    },
    /// Inspect a model: entities, fields, computed fields, permissions, workflows, views
    Inspect {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
        format: OutputFormat,
    },
    /// Show computed-field dependency graphs
    Graph {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// Output format
        #[arg(long, value_enum, default_value_t = GraphFormat::Human)]
        format: GraphFormat,
    },
    /// Compile and evaluate an expression against an entity model
    Eval {
        /// Path to a .yaml, .yml, or .json DADL document
        path: PathBuf,
        /// Entity whose type environment is used
        #[arg(long)]
        entity: String,
        /// Expression to evaluate
        #[arg(long, short = 'e')]
        expression: String,
        /// JSON object with context field values
        #[arg(long, default_value = "{}")]
        context: String,
        /// Output format
        #[arg(long, value_enum, default_value_t = OutputFormat::Human)]
        format: OutputFormat,
    },
    /// Create a new DADL project from a template
    Init {
        /// Target directory
        directory: PathBuf,
        /// Project template
        #[arg(long, value_enum, default_value_t = TemplateName::Blank)]
        template: TemplateName,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum OutputFormat {
    Human,
    Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum GraphFormat {
    Human,
    Json,
    Mermaid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum TemplateName {
    Blank,
    IssueTracker,
}

impl TemplateName {
    fn as_str(self) -> &'static str {
        match self {
            Self::Blank => "blank",
            Self::IssueTracker => "issue-tracker",
        }
    }
}

#[derive(Serialize)]
struct JsonResult<'a> {
    valid: bool,
    diagnostics: &'a [Diagnostic],
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<&'a ApplicationModel>,
}

fn check_path(path: &PathBuf) -> CheckResult {
    let Some(document_format) = DocumentFormat::from_path(path) else {
        return CheckResult {
            valid: false,
            model: None,
            diagnostics: vec![Diagnostic::error(
                "DADL_UNSUPPORTED_FORMAT",
                "$",
                format!(
                    "unsupported file extension for `{}`; expected .yaml, .yml, or .json",
                    path.display()
                ),
            )],
        };
    };
    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            return CheckResult {
                valid: false,
                model: None,
                diagnostics: vec![Diagnostic::error(
                    "DADL_IO_ERROR",
                    "$",
                    format!("cannot read `{}`: {error}", path.display()),
                )],
            };
        }
    };
    check_document(&source, document_format)
}

fn emit_valid(model: &ApplicationModel, format: OutputFormat, print_model: bool) {
    match format {
        OutputFormat::Human => {
            if print_model {
                println!("{}", model.to_canonical_json());
            } else {
                println!(
                    "OK: {} ({} entities)",
                    model.application.id,
                    model.entities.len()
                );
            }
        }
        OutputFormat::Json => {
            let result = JsonResult {
                valid: true,
                diagnostics: &[],
                model: print_model.then_some(model),
            };
            println!(
                "{}",
                serde_json::to_string(&result).expect("result is always serializable")
            );
        }
    }
}

fn emit_invalid(diagnostics: &[Diagnostic], format: OutputFormat) {
    match format {
        OutputFormat::Human => {
            for diagnostic in diagnostics {
                eprintln!(
                    "{}: {} ({})",
                    diagnostic.path, diagnostic.message, diagnostic.code
                );
            }
        }
        OutputFormat::Json => {
            let result = JsonResult {
                valid: false,
                diagnostics,
                model: None,
            };
            println!(
                "{}",
                serde_json::to_string(&result).expect("result is always serializable")
            );
        }
    }
}

fn emit_tool_error(error: &ToolError, format: OutputFormat) {
    match format {
        OutputFormat::Human => eprintln!("{}: {}", error.code, error.message),
        OutputFormat::Json => println!(
            "{}",
            json!({
                "valid": false,
                "error": {
                    "code": error.code,
                    "message": error.message,
                }
            })
        ),
    }
}

fn load_valid_model(path: &PathBuf, format: OutputFormat) -> Result<ApplicationModel, ExitCode> {
    let result = check_path(path);
    if result.valid {
        Ok(result.model.expect("valid result has a model"))
    } else {
        emit_invalid(&result.diagnostics, format);
        Err(ExitCode::from(1))
    }
}

fn join_or_none(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_string()
    } else {
        items.join(", ")
    }
}

fn print_inspect_human(report: &InspectReport) {
    println!("{} ({})", report.application_id, report.application_name);
    println!(
        "Entities: {} | Fields: {} | Computed fields: {}",
        report.entity_count, report.field_count, report.computed_field_count
    );
    for entity in &report.entities {
        println!("- {} ({})", entity.name, entity.id);
        for field in &entity.fields {
            let mut details = vec![field.field_type.clone()];
            if field.required {
                details.push("required".to_string());
            }
            if field.unique {
                details.push("unique".to_string());
            }
            if let Some(target) = &field.target {
                details.push(format!("target={target}"));
            }
            if let Some(values) = &field.values {
                details.push(format!("values=[{}]", values.join(", ")));
            }
            if let Some(default) = &field.default {
                details.push(format!("default={default}"));
            }
            if let Some(computed) = &field.computed {
                details.push(format!("computed=`{computed}`"));
            }
            println!("  - {}: {}", field.name, details.join(" "));
        }
    }
    if let Some(permissions) = &report.permissions {
        println!(
            "Permissions: user_entity={} role_field={} role_name_field={}",
            permissions.user_entity, permissions.role_field, permissions.role_name_field
        );
        for (entity, actions) in &permissions.policies {
            let action_summary: Vec<String> = actions
                .iter()
                .map(|(action, roles)| format!("{action}=[{}]", roles.join(", ")))
                .collect();
            println!("  - {entity}: {}", action_summary.join(" "));
        }
    }
    if !report.workflows.is_empty() {
        println!("Workflows:");
        for workflow in &report.workflows {
            println!(
                "  - {}: field={} initial={}",
                workflow.entity, workflow.field, workflow.initial
            );
            for transition in &workflow.transitions {
                let roles = transition
                    .roles
                    .as_ref()
                    .map(|roles| format!(" roles=[{}]", roles.join(", ")))
                    .unwrap_or_default();
                let set = if transition.set.is_empty() {
                    String::new()
                } else {
                    let assignments: Vec<String> = transition
                        .set
                        .iter()
                        .map(|(field, value)| format!("{field}={value}"))
                        .collect();
                    format!(" set={{{}}}", assignments.join(", "))
                };
                println!(
                    "      {} -> {}{}{}",
                    transition.from, transition.to, roles, set
                );
            }
        }
    }
    if let Some(views) = &report.views {
        println!(
            "Views: default={} pages={} navigation={}",
            views.default_view,
            views.pages.len(),
            views
                .navigation
                .iter()
                .map(|item| format!("{}->{}", item.label, item.view))
                .collect::<Vec<_>>()
                .join(", ")
        );
        for page in &views.pages {
            println!(
                "  - {} ({}, entity={}, title={}): fields=[{}] filters=[{}] actions=[{}]",
                page.id,
                page.kind,
                page.entity,
                page.title,
                page.fields.join(", "),
                page.filters.join(", "),
                page.actions.join(", ")
            );
        }
    }
}

fn print_graph_human(report: &GraphReport) {
    if report.entities.is_empty() {
        println!("No computed fields.");
        return;
    }
    for entity in &report.entities {
        println!("Entity {}:", entity.entity);
        println!(
            "  evaluation order: {}",
            join_or_none(&entity.evaluation_order)
        );
        for node in &entity.nodes {
            println!("  - {} = {}", node.field, node.expression);
            println!("    dependencies: {}", join_or_none(&node.dependencies));
            println!(
                "    external inputs: {}",
                join_or_none(&node.external_inputs)
            );
        }
    }
}

fn print_graph_mermaid(report: &GraphReport) {
    let mut output = String::from("flowchart LR\n");
    for entity in &report.entities {
        output.push_str(&format!(
            "  subgraph {}[\"{}\"]\n",
            entity.entity, entity.entity
        ));
        for node in &entity.nodes {
            let id = format!("{}_{}", entity.entity, node.field);
            let label = node.expression.replace('"', "'").replace('\n', " ");
            output.push_str(&format!("    {id}[\"{} = {label}\"]\n", node.field));
        }
        for node in &entity.nodes {
            let target = format!("{}_{}", entity.entity, node.field);
            for dependency in &node.dependencies {
                let source = format!("{}_{}", entity.entity, dependency);
                output.push_str(&format!("    {source} --> {target}\n"));
            }
        }
        output.push_str("  end\n");
    }
    print!("{output}");
}

fn run_inspect(path: &PathBuf, format: OutputFormat) -> ExitCode {
    let model = match load_valid_model(path, format) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let report = inspect_model(&model);
    match format {
        OutputFormat::Human => print_inspect_human(&report),
        OutputFormat::Json => println!(
            "{}",
            serde_json::to_string(&report).expect("inspect report is serializable")
        ),
    }
    ExitCode::SUCCESS
}

fn run_graph(path: &PathBuf, format: GraphFormat) -> ExitCode {
    let diagnostic_format = match format {
        GraphFormat::Json => OutputFormat::Json,
        GraphFormat::Human | GraphFormat::Mermaid => OutputFormat::Human,
    };
    let model = match load_valid_model(path, diagnostic_format) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let report = match dependency_graph(&model) {
        Ok(report) => report,
        Err(error) => {
            emit_tool_error(&error, diagnostic_format);
            return ExitCode::from(1);
        }
    };
    match format {
        GraphFormat::Human => print_graph_human(&report),
        GraphFormat::Json => println!(
            "{}",
            serde_json::to_string(&report).expect("graph report is serializable")
        ),
        GraphFormat::Mermaid => print_graph_mermaid(&report),
    }
    ExitCode::SUCCESS
}

fn run_eval(
    path: &PathBuf,
    entity: &str,
    expression: &str,
    context: &str,
    format: OutputFormat,
) -> ExitCode {
    let model = match load_valid_model(path, format) {
        Ok(model) => model,
        Err(code) => return code,
    };
    let context_json: serde_json::Value = match serde_json::from_str(context) {
        Ok(value) => value,
        Err(error) => {
            emit_tool_error(
                &ToolError::new(
                    "DADL_INVALID_CONTEXT",
                    format!("invalid JSON context: {error}"),
                ),
                format,
            );
            return ExitCode::from(1);
        }
    };
    match evaluate_expression(&model, entity, expression, &context_json) {
        Ok(report) => {
            match format {
                OutputFormat::Human => {
                    println!("type: {}", report.result_type);
                    println!("references: {}", join_or_none(&report.references));
                    println!(
                        "result: {}",
                        serde_json::to_string(&report.value)
                            .expect("expression value is serializable")
                    );
                }
                OutputFormat::Json => println!(
                    "{}",
                    json!({
                        "valid": true,
                        "entity": report.entity,
                        "expression": report.expression,
                        "type": report.result_type,
                        "references": report.references,
                        "value": report.value,
                    })
                ),
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            emit_tool_error(&error, format);
            ExitCode::from(1)
        }
    }
}

fn run_init(directory: &Path, template_name: TemplateName) -> ExitCode {
    let template = template_by_name(template_name.as_str()).expect("declared template exists");
    if directory.exists() && !directory.is_dir() {
        eprintln!(
            "error: `{}` exists and is not a directory",
            directory.display()
        );
        return ExitCode::from(1);
    }
    let target = directory.join("dadl.yaml");
    if target.exists() {
        eprintln!(
            "error: `{}` already exists; refusing to overwrite",
            target.display()
        );
        return ExitCode::from(1);
    }
    if let Err(error) = std::fs::create_dir_all(directory) {
        eprintln!("error: cannot create `{}`: {error}", directory.display());
        return ExitCode::from(1);
    }
    if let Err(error) = std::fs::write(&target, template.source) {
        eprintln!("error: cannot write `{}`: {error}", target.display());
        return ExitCode::from(1);
    }
    println!("Created {} (template: {})", target.display(), template.name);
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Commands::Check {
            path,
            format,
            print_model,
        } => {
            let result = check_path(&path);
            if result.valid {
                emit_valid(
                    result.model.as_ref().expect("valid result has a model"),
                    format,
                    print_model,
                );
                ExitCode::SUCCESS
            } else {
                emit_invalid(&result.diagnostics, format);
                ExitCode::from(1)
            }
        }
        Commands::Inspect { path, format } => run_inspect(&path, format),
        Commands::Graph { path, format } => run_graph(&path, format),
        Commands::Eval {
            path,
            entity,
            expression,
            context,
            format,
        } => run_eval(&path, &entity, &expression, &context, format),
        Commands::Init {
            directory,
            template,
        } => run_init(&directory, template),
    }
}
