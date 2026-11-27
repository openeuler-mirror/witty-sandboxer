//! Shared CLI utilities (`utils.py`): duration parsing, `KEY=VALUE` parsing,
//! output selection and error handling.

use std::collections::HashMap;
use std::time::Duration;

use once_cell::sync::Lazy;
use regex::Regex;

static DURATION_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^(?:(?P<hours>\d+)h)?(?:(?P<minutes>\d+)m)?(?:(?P<seconds>\d+)s)?$").unwrap()
});

/// Parse a human-friendly duration (`10m`, `1h30m`, `90s`, plain seconds).
pub fn parse_duration(value: &str) -> Result<Duration, String> {
    let value = value.trim();
    if value.is_empty() {
        return Err("Duration cannot be empty".into());
    }
    if value.chars().all(|c| c.is_ascii_digit()) {
        let secs: u64 = value
            .parse()
            .map_err(|_| format!("Invalid duration '{value}'"))?;
        return Ok(Duration::from_secs(secs));
    }
    let caps = DURATION_RE
        .captures(value)
        .filter(|caps| !caps.get(0).map(|m| m.as_str().is_empty()).unwrap_or(true))
        .ok_or_else(|| format!("Invalid duration '{value}'. Use format like 10m, 1h30m, 90s."))?;
    let part = |name: &str| -> u64 {
        caps.name(name)
            .and_then(|m| m.as_str().parse::<u64>().ok())
            .unwrap_or(0)
    };
    Ok(Duration::from_secs(
        part("hours") * 3600 + part("minutes") * 60 + part("seconds"),
    ))
}

/// Parse a duration or the literal `none` (no automatic timeout).
pub fn parse_nullable_duration(value: &str) -> Result<Option<Duration>, String> {
    if value.trim().eq_ignore_ascii_case("none") {
        return Ok(None);
    }
    parse_duration(value).map(Some)
}

/// Parse a single `KEY=VALUE` token.
pub fn parse_key_value(value: &str) -> Result<(String, String), String> {
    match value.split_once('=') {
        Some((key, val)) => Ok((key.to_string(), val.to_string())),
        None => Err(format!("Expected KEY=VALUE format, got '{value}'")),
    }
}

/// Parse repeated `KEY=VALUE` tokens into a map.
pub fn parse_key_values(values: &[String]) -> Result<HashMap<String, String>, String> {
    let mut out = HashMap::new();
