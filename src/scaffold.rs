use std::fs;
use std::path::{Path, PathBuf};

use crate::core::{AocError, Result};

/// Summary of files created or updated when scaffolding a new day.
#[derive(Debug, Clone)]
pub struct ScaffoldReport {
    pub day: u8,
    pub module_path: PathBuf,
    pub input_path: PathBuf,
    pub example_path: PathBuf,
    pub registered: bool,
}

/// Generates a new day module, empty input/example placeholder files,
/// and registers the day in `src/days/mod.rs`.
pub fn create_day(project_root: &Path, day: u8, force: bool) -> Result<ScaffoldReport> {
    if !(1..=25).contains(&day) {
        return Err(AocError::InvalidDay(day));
    }

    let module_path = project_root
        .join("src")
        .join("days")
        .join(format!("day{day:02}.rs"));

    if module_path.exists() && !force {
        return Err(AocError::scaffold(format!(
            "'{}' already exists (pass --force to overwrite)",
            module_path.display()
        )));
    }

    if let Some(parent) = module_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&module_path, render_day_template(day))?;

    let input_path = project_root.join("inputs").join(format!("day{day:02}.txt"));
    let example_path = project_root
        .join("inputs")
        .join("examples")
        .join(format!("day{day:02}.txt"));

    ensure_placeholder_file(&input_path)?;
    ensure_placeholder_file(&example_path)?;

    let days_mod_path = project_root.join("src").join("days").join("mod.rs");
    let registered = register_in_days_mod(&days_mod_path, day)?;

    Ok(ScaffoldReport {
        day,
        module_path,
        input_path,
        example_path,
        registered,
    })
}

fn ensure_placeholder_file(path: &Path) -> Result<()> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, "")?;
    }
    Ok(())
}

fn render_day_template(day: u8) -> String {
    format!(
        r#"use crate::core::{{AocError, Day, Result}};

pub struct Day{day:02};

impl Day for Day{day:02} {{
    const NUMBER: u8 = {day};

    type Input = Vec<String>;
    type Output1 = usize;
    type Output2 = usize;

    fn parse(input: &str) -> Result<Self::Input> {{
        Ok(input.lines().map(str::to_owned).collect())
    }}

    fn part1(_input: &Self::Input) -> Result<Self::Output1> {{
        Err(AocError::NotImplemented)
    }}

    fn part2(_input: &Self::Input) -> Result<Self::Output2> {{
        Err(AocError::NotImplemented)
    }}
}}

#[cfg(test)]
mod tests {{
    use super::Day{day:02};
    use crate::core::testing::{{assert_part1, assert_part2}};

    const EXAMPLE: &str = "\
";

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part1_example() {{
        assert_part1::<Day{day:02}>(EXAMPLE, 0);
    }}

    #[test]
    #[ignore = "fill in EXAMPLE and expected answer"]
    fn part2_example() {{
        assert_part2::<Day{day:02}>(EXAMPLE, 0);
    }}
}}
"#
    )
}

fn register_in_days_mod(mod_path: &Path, day: u8) -> Result<bool> {
    let contents = fs::read_to_string(mod_path)?;
    let (updated, changed) = insert_registration(&contents, day)?;
    if changed {
        fs::write(mod_path, updated)?;
    }
    Ok(changed)
}

fn insert_registration(contents: &str, day: u8) -> Result<(String, bool)> {
    const MARKER: &str = "register_days! {";

    let marker_start = contents.find(MARKER).ok_or_else(|| {
        AocError::scaffold("could not find `register_days! {` block in src/days/mod.rs")
    })?;
    let body_start = marker_start + MARKER.len();
    let rel_end = contents[body_start..].find('}').ok_or_else(|| {
        AocError::scaffold("unterminated `register_days! {` block in src/days/mod.rs")
    })?;
    let body_end = body_start + rel_end;

    let new_entry = format!("day{day:02} => Day{day:02}");
    let mut entries: Vec<String> = contents[body_start..body_end]
        .lines()
        .map(|line| line.trim().trim_end_matches(',').trim())
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();

    if entries.iter().any(|entry| entry == &new_entry) {
        return Ok((contents.to_owned(), false));
    }

    entries.push(new_entry);
    entries.sort();

    let mut rebuilt = String::with_capacity(contents.len() + 32);
    rebuilt.push_str(&contents[..body_start]);
    rebuilt.push('\n');
    for entry in &entries {
        rebuilt.push_str("    ");
        rebuilt.push_str(entry);
        rebuilt.push_str(",\n");
    }
    rebuilt.push_str(&contents[body_end..]);

    Ok((rebuilt, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_days_in_sorted_order_without_duplicates() {
        let initial = "register_days! {\n    day00 => Day00,\n    day03 => Day03,\n}\n";
        let (after_one, changed) = insert_registration(initial, 1).unwrap();
        assert!(changed);
        assert_eq!(
            after_one,
            "register_days! {\n    day00 => Day00,\n    day01 => Day01,\n    day03 => Day03,\n}\n"
        );

        let (after_dup, changed_again) = insert_registration(&after_one, 1).unwrap();
        assert!(!changed_again);
        assert_eq!(after_dup, after_one);
    }

    #[test]
    fn template_contains_expected_day_identifiers() {
        let rendered = render_day_template(7);
        assert!(rendered.contains("pub struct Day07;"));
        assert!(rendered.contains("const NUMBER: u8 = 7;"));
    }
}
