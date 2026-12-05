use std::fmt::Display;
use std::str::FromStr;

use crate::core::{AocError, Result};

/// Yields trimmed, non-empty lines from `input`.
pub fn non_empty_lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines().map(str::trim).filter(|line| !line.is_empty())
}

/// Splits `input` into blank-line-separated sections (blocks).
///
/// Handles inputs with either `\n` or `\r\n` line endings cleanly.
pub fn blocks(input: &str) -> impl Iterator<Item = &str> {
    let trimmed = input.trim();
    let delimiter = if trimmed.contains("\r\n\r\n") {
        "\r\n\r\n"
    } else {
        "\n\n"
    };
    trimmed
        .split(delimiter)
        .map(str::trim)
        .filter(|block| !block.is_empty())
}

/// Parses every non-empty line into `T`, reporting the 1-based line number on failure.
pub fn parse_lines<T>(input: &str) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: Display,
{
    input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(idx, line)| {
            line.trim().parse::<T>().map_err(|err| {
                AocError::parse(format!(
                    "line {}: failed to parse '{}': {err}",
                    idx + 1,
                    line.trim()
                ))
            })
        })
        .collect()
}

/// Splits `s` once on `delim` and trims both halves.
pub fn split_once_trimmed<'a>(s: &'a str, delim: &str) -> Result<(&'a str, &'a str)> {
    s.split_once(delim)
        .map(|(left, right)| (left.trim(), right.trim()))
        .ok_or_else(|| AocError::parse(format!("expected delimiter '{delim}' in '{s}'")))
}

/// Extracts all unsigned integer tokens from an arbitrary string.
///
/// Example: `"Card 1: 41 48 | 83"` -> `[1, 41, 48, 83]`.
pub fn extract_unsigned<T>(input: &str) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: Display,
{
    let mut result = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let token = &input[start..i];
            let value = token
                .parse::<T>()
                .map_err(|err| AocError::parse(format!("invalid number '{token}': {err}")))?;
            result.push(value);
        } else {
            i += 1;
        }
    }

    Ok(result)
}

/// Extracts all signed integer tokens (optional leading `-`) from an arbitrary string.
///
/// Example: `"pos=<-3, 12>, vel=<0, -5>"` -> `[-3, 12, 0, -5]`.
pub fn extract_signed<T>(input: &str) -> Result<Vec<T>>
where
    T: FromStr,
    T::Err: Display,
{
    let mut result = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let is_negative = bytes[i] == b'-' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit();

        if is_negative || bytes[i].is_ascii_digit() {
            let start = i;
            if is_negative {
                i += 1;
            }
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let token = &input[start..i];
            let value = token.parse::<T>().map_err(|err| {
                AocError::parse(format!("invalid signed number '{token}': {err}"))
            })?;
            result.push(value);
        } else {
            i += 1;
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lines_and_blocks() {
        let input = "10\n\n20\n30\n";
        let nums: Vec<i32> = parse_lines(input).unwrap();
        assert_eq!(nums, vec![10, 20, 30]);

        let sections: Vec<&str> = blocks(input).collect();
        assert_eq!(sections, vec!["10", "20\n30"]);
    }

    #[test]
    fn extracts_unsigned_and_signed_numbers() {
        let unsigned: Vec<u32> = extract_unsigned("Card 1: 41 48 | 83").unwrap();
        assert_eq!(unsigned, vec![1, 41, 48, 83]);

        let signed: Vec<i32> = extract_signed("pos=<-3, 12>, vel=<0, -5>, dash-only - x").unwrap();
        assert_eq!(signed, vec![-3, 12, 0, -5]);
    }

    #[test]
    fn splits_once_trimmed() {
        let (k, v) = split_once_trimmed("  alpha : 42  ", ":").unwrap();
        assert_eq!((k, v), ("alpha", "42"));
    }
}
