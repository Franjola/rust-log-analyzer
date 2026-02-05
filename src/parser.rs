use crate::types::LogLevel;

pub fn detect_level(line: &str) -> Option<LogLevel> {
    if line.contains("ERROR") {
        Some(LogLevel::Error)
    } else if line.contains("WARN") {
        Some(LogLevel::Warn)
    } else if line.contains("INFO") {
        Some(LogLevel::Info)
    } else {
        None
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::types::LogLevel;

    #[test]
    fn detect_error_level() {
        let line = "2024-01-01 10:00:00 [ERROR] Something failed";
        assert_eq!(detect_level(line), Some(LogLevel::Error));
    }

    #[test]
    fn detect_info_level() {
        let line = "2024-01-01 10:00:00 [INFO] Started";
        assert_eq!(detect_level(line), Some(LogLevel::Info));
    }

    #[test]
    fn detect_warn_level() {
        let line = "2024-01-01 10:00:00 [WARN] server is overloading";
        assert_eq!(detect_level(line), Some(LogLevel::Warn));
    }

    #[test]
    fn detect_unknown_level() {
        let line = "This is just text";
        assert_eq!(detect_level(line), None);
    }
}
