mod args;
mod commands;
mod error;
mod render;

use std::io::Write;

use clap::Parser;
use serde_json::json;

use args::Cli;
use error::CliError;
use render::messages::{detect_lang, Messages};
use render::{json as render_json, text as render_text};

fn main() {
    std::process::exit(run());
}

fn run() -> i32 {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => return handle_parse_error(error),
    };
    let messages = Messages::get(cli.lang.unwrap_or_else(detect_lang));
    match commands::run(&cli, messages) {
        Ok(output) => {
            let text = if cli.json {
                let mut value = json!({
                    "command": cli.command.name(),
                    "variant": cli.variant.name(),
                    "ok": true,
                    "data": output.data,
                });
                if let Some(rule_config) = &output.rule_config {
                    value["rule_config"] = rule_config.clone();
                }
                value.to_string()
            } else {
                output.text
            };
            match write_stdout(&text) {
                Ok(()) => 0,
                Err(error) => {
                    eprintln!("Error: {}", error.message);
                    error.kind.exit_code()
                }
            }
        }
        Err(error) => {
            if cli.json {
                let mut detail = json!({
                    "kind": error.kind.as_str(),
                    "message": error.message,
                });
                if !error.limitations.is_empty() {
                    detail["limitations"] = render_json::limitations(&error.limitations);
                }
                let value = json!({
                    "command": cli.command.name(),
                    "variant": cli.variant.name(),
                    "ok": false,
                    "error": detail,
                });
                let _ = write_stdout(&value.to_string());
            } else {
                eprintln!("Error: {}", error.message);
                if !error.limitations.is_empty() {
                    eprint!("{}", render_text::limitations(&error.limitations, messages));
                }
            }
            error.kind.exit_code()
        }
    }
}

fn handle_parse_error(error: clap::Error) -> i32 {
    if error.exit_code() == 0 {
        let _ = error.print();
        return 0;
    }
    let wants_json = std::env::args().any(|arg| arg == "--json");
    let _ = error.print();
    if wants_json {
        let value = json!({
            "command": null,
            "variant": null,
            "ok": false,
            "error": {
                "kind": "usage",
                "message": error.to_string(),
            },
        });
        let _ = write_stdout(&value.to_string());
    }
    2
}

fn write_stdout(text: &str) -> Result<(), CliError> {
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    lock.write_all(text.as_bytes())
        .and_then(|_| lock.write_all(b"\n"))
        .map_err(|error| CliError::runtime(format!("写入 stdout 失败：{error}")))
}
