use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Debug)]
pub struct Options {
    pub file_path: PathBuf,
    pub level: Option<LogLevel>,
    pub limit: Option<usize>,
    pub json: Option<PathBuf>,
    pub summary: bool,
}

#[derive(Debug, Default)]
pub struct LogStats {
    pub total_lines: usize,
    pub info_count: usize,
    pub warn_count: usize,
    pub error_count: usize,
    pub unknown_count: usize,
}

#[derive(Debug, Default)]
pub struct AnalyzerResult {
    pub stats: LogStats,
    pub filtered_lines: Vec<String>, // lineas resultantes del filtro, si es que hay.
}

#[derive(Debug, Serialize, Clone)]
pub struct SummaryStats {
    pub total_lines: usize,
    pub info_count: usize,
    pub warn_count: usize,
    pub error_count: usize,
    pub unknown_count: usize,
    pub parsed_lines: usize,
    pub failed_lines: usize,
    pub by_level: HashMap<String, usize>,
}

#[derive(Debug, Serialize)]
pub struct AnalysisOutput {
    pub summary: SummaryStats,
    pub filtered_lines: Vec<String>,
}
