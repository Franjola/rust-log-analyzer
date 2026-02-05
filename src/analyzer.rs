use crate::parser;
use crate::types::{AnalysisOutput, AnalyzerResult, LogLevel, LogStats, Options, SummaryStats};

use serde_json;
use std::collections::HashMap;
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn analyze_file(options: &Options) -> Result<AnalyzerResult, Box<dyn Error>> {
    let file = File::open(&options.file_path)?;
    let reader = BufReader::new(file);

    let mut stats = LogStats::default();
    let mut filtered_lines = Vec::new();

    for line_result in reader.lines() {
        let line = line_result?;
        stats.total_lines += 1;

        let level = parser::detect_level(&line);

        match level {
            Some(LogLevel::Info) => stats.info_count += 1,
            Some(LogLevel::Warn) => stats.warn_count += 1,
            Some(LogLevel::Error) => stats.error_count += 1,
            None => stats.unknown_count += 1,
        }

        // Solo si hay filtro de nivel
        if let Some(filter_level) = options.level {
            // Coincide el nivel de la línea con el filtro
            if level == Some(filter_level) {
                // O no hay límite, o aún no llegaste al límite
                if options
                    .limit
                    .map(|limit| filtered_lines.len() < limit)
                    .unwrap_or(true)
                {
                    filtered_lines.push(line);
                }
            }
        }
    }

    Ok(AnalyzerResult {
        stats,
        filtered_lines,
    })
}

pub fn compute_summary(result: &AnalyzerResult) -> SummaryStats {
    let s = &result.stats;
    let parsed_lines = s.info_count + s.warn_count + s.error_count;
    let failed_lines = s.unknown_count;

    let mut by_level = HashMap::new();
    if s.info_count > 0 {
        by_level.insert("INFO".to_string(), s.info_count);
    }
    if s.warn_count > 0 {
        by_level.insert("WARN".to_string(), s.warn_count);
    }
    if s.error_count > 0 {
        by_level.insert("ERROR".to_string(), s.error_count);
    }
    if s.unknown_count > 0 {
        by_level.insert("UNKNOWN".to_string(), s.unknown_count);
    }

    SummaryStats {
        total_lines: s.total_lines,
        info_count: s.info_count,
        warn_count: s.warn_count,
        error_count: s.error_count,
        unknown_count: s.unknown_count,
        parsed_lines,
        failed_lines,
        by_level,
    }
}

pub fn print_summary(summary: &SummaryStats) {
    println!("Resumen (summary):");
    println!("  Total de líneas:   {}", summary.total_lines);
    println!("  INFO:              {}", summary.info_count);
    println!("  WARN:              {}", summary.warn_count);
    println!("  ERROR:             {}", summary.error_count);
    println!("  Desconocidas:      {}", summary.unknown_count);
    println!("  Parseadas (INFO+WARN+ERROR): {}", summary.parsed_lines);
    println!("  Fallidas (UNKNOWN):          {}", summary.failed_lines);

    println!("\n  Por nivel (by_level):");
    let mut levels: Vec<_> = summary.by_level.iter().collect();
    levels.sort_by(|a, b| b.1.cmp(a.1));
    for (level, count) in levels {
        println!("    {}: {}", level, count);
    }
}

pub fn write_json<P: AsRef<Path>>(
    path: P,
    result: &AnalyzerResult,
    summary: &SummaryStats,
) -> Result<(), Box<dyn Error>> {
    let output = AnalysisOutput {
        summary: summary.clone(),
        filtered_lines: result.filtered_lines.clone(),
    };

    let json = serde_json::to_string_pretty(&output)?;
    fs::write(&path, json)?;
    Ok(())
}

pub fn print_report(result: &AnalyzerResult, options: &Options) {
    println!("\nAnálisis de logs: {:?}", options.file_path);

    if let Some(level) = options.level {
        println!("Filtrando por nivel: {:?}", level);
        if let Some(limit) = options.limit {
            println!("Mostrando hasta {limit} líneas\n");
        } else {
            println!("Mostrando todas las líneas que coinciden\n");
        }

        for line in &result.filtered_lines {
            println!("{line}");
        }

        println!();
    }

    println!("Resumen:");
    println!("  Total de líneas:  {}", result.stats.total_lines);
    println!("  INFO:             {}", result.stats.info_count);
    println!("  WARN:             {}", result.stats.warn_count);
    println!("  ERROR:            {}", result.stats.error_count);
    println!("  Desconocidas:     {}", result.stats.unknown_count);
}
