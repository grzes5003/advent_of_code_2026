use std::fs;
use std::path::{Path, PathBuf};

use super::error::{AocError, Result};

/// Where to read a day's puzzle input from on disk.
///
/// Inputs are always read locally — never fetched over the network.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum InputSource {
    /// Personal puzzle input at `<base_dir>/dayXX.txt`.
    #[default]
    Real,
    /// Example puzzle input at `<base_dir>/examples/dayXX.txt`.
    Example,
    /// Explicit file path supplied by the user.
    Custom(PathBuf),
}

/// Loads local puzzle input files and normalizes line endings to `\n`.
#[derive(Debug, Clone)]
pub struct InputLoader {
    base_dir: PathBuf,
}

impl Default for InputLoader {
    fn default() -> Self {
        Self::new("inputs")
    }
}

impl InputLoader {
    pub fn new(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    /// Resolves the filesystem path for a given day and input source.
    pub fn resolve_path(&self, day: u8, source: &InputSource) -> PathBuf {
        match source {
            InputSource::Real => self.base_dir.join(format!("day{day:02}.txt")),
            InputSource::Example => self
                .base_dir
                .join("examples")
                .join(format!("day{day:02}.txt")),
            InputSource::Custom(path) => path.clone(),
        }
    }

    /// Reads and normalizes (`\r\n` -> `\n`) the input file for `day`.
    pub fn load(&self, day: u8, source: &InputSource) -> Result<String> {
        let path = self.resolve_path(day, source);
        if !path.exists() {
            return Err(AocError::MissingInput { path, day });
        }

        let raw = fs::read_to_string(&path)?;
        let normalized = normalize_newlines(&raw);

        if normalized.trim().is_empty() {
            return Err(AocError::EmptyInput { path, day });
        }

        Ok(normalized)
    }
}

/// Normalizes Windows (`\r\n`) and legacy Mac (`\r`) line endings to `\n`.
pub fn normalize_newlines(input: &str) -> String {
    if input.contains('\r') {
        input.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        input.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_expected_paths() {
        let loader = InputLoader::new("inputs");
        assert_eq!(
            loader.resolve_path(1, &InputSource::Real),
            PathBuf::from("inputs").join("day01.txt")
        );
        assert_eq!(
            loader.resolve_path(12, &InputSource::Example),
            PathBuf::from("inputs").join("examples").join("day12.txt")
        );
        assert_eq!(
            loader.resolve_path(3, &InputSource::Custom(PathBuf::from("tmp/custom.txt"))),
            PathBuf::from("tmp/custom.txt")
        );
    }

    #[test]
    fn normalizes_crlf_line_endings() {
        assert_eq!(normalize_newlines("a\r\nb\r\nc\r\n"), "a\nb\nc\n");
        assert_eq!(normalize_newlines("a\nb\n"), "a\nb\n");
    }
}
