pub mod analyzer;
pub mod cli;
pub mod parser;
pub mod types;

use crate::analyzer::{analyze_file, compute_summary, print_report, print_summary, write_json};
use crate::types::Options;
use std::error::Error;

/// Punto de entrada de la lógica de la librería.
/// Desde `main` llamas a `run(options)`.
pub fn run(options: Options) -> Result<(), Box<dyn Error>> {
    let result = analyze_file(&options)?;
    let summary = compute_summary(&result);

    // 1) --summary -> mostrar solo resumen
    if options.summary {
        print_summary(&summary);
    }

    // 2) --json -> escribir archivo JSON
    if let Some(path) = options.json.as_ref() {
        write_json(path, &result, &summary)?;
        eprintln!("JSON escrito en: {}", path.display());
    }

    // 3) Sin flags -> comportamiento viejo (reporte completo)
    //    Solo imprimimos el reporte estándar si NO hay summary ni json
    if !options.summary && options.json.is_none() {
        print_report(&result, &options);
    }

    Ok(())
}
