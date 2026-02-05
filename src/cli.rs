use crate::types::{LogLevel, Options};

use std::env;
use std::error::Error;
use std::path::PathBuf;

// Uso esperado:
//   log-analyzer <archivo> [--level INFO|WARN|ERROR] [--limit N] [--summary] [--json [output.json]]

pub fn parse_args() -> Result<Options, Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    // args[0] = binario
    // args[1] = <file>
    if args.len() < 2 {
        return Err("Uso: log-analyzer <archivo> [--level INFO|WARN|ERROR] [--limit N] [--summary] [--json [output.json]]".into());
    }

    let file_path = PathBuf::from(&args[1]);
    let mut level: Option<LogLevel> = None;
    let mut limit: Option<usize> = None;
    let mut json: Option<PathBuf> = None;
    let mut summary = false;

    let mut i = 2; // recorrer args desde el indice 2;
    while i < args.len() {
        match args[i].as_str() {
            "--level" => {
                if i + 1 >= args.len() {
                    return Err("--level requiere un valor (INFO, WARN, ERROR)".into());
                }
                let lvl_str = &args[i + 1];
                level = Some(parse_level(lvl_str)?);
                i += 2;
            }
            "--limit" => {
                if i + 1 >= args.len() {
                    return Err("--limit requiere un numero mayor a 0".into());
                }
                let limit_str = &args[i + 1];
                let n: usize = limit_str.parse().map_err(|_| {
                    format!(
                        "el valor de --limit debe ser un numero, recibi {}",
                        limit_str
                    )
                })?;
                limit = Some(n);
                i += 2;
            }
            "--json" => {
                if i + 1 >= args.len() || args[i + 1].starts_with("--") {
                    json = Some(PathBuf::from("analysis.json"));
                    i += 1;
                } else {
                    json = Some(PathBuf::from(&args[i + 1]));
                    i += 2;
                }
            }
            "--summary" => {
                summary = true;
                i += 1;
            }
            other => {
                return Err(format!("Flag deconocido: {}", other).into());
            }
        }
    }

    Ok(Options {
        file_path,
        level,
        limit,
        json,
        summary,
    })
}

fn parse_level(s: &str) -> Result<LogLevel, Box<dyn Error>> {
    match s.to_uppercase().as_str() {
        "INFO" => Ok(LogLevel::Info),
        "WARN" => Ok(LogLevel::Warn),
        "ERROR" => Ok(LogLevel::Error),
        other => Err(format!("Nivel inválido '{other}'. Usa INFO, WARN o ERROR").into()),
    }
}
