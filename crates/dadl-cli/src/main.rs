use clap::{Parser, Subcommand, ValueEnum};
use dadl_analyzer::{CheckResult, check_document};
use dadl_model::{ApplicationModel, Diagnostic};
use dadl_parser::DocumentFormat;
use serde::Serialize;
use std::path::PathBuf;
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum OutputFormat {
    Human,
    Json,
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
    }
}
