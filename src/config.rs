// =============================================================================
// EH3D-DESIGN-VERIFIER - src/config.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of the library. Every tuned value is a line of the settings file; a missing line keeps the conservative default.

use crate::error::VerifyError;

/// The settings.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// The most bytes a results file may have.
    pub max_file_bytes: u64,
    /// The most findings a results file may hold.
    pub max_findings: usize,
    /// The areas that must have been run for a verdict to be a pass (a missing one makes the verdict inconclusive).
    pub required_areas: Vec<String>,
    /// A warning that is confirmed also makes the verdict a failure.
    pub fail_on_warning: bool,
    /// A finding with a malformed code, or about an object it does not name, keeps the verdict from being a pass (it is then inconclusive).
    pub faulty_findings_block_pass: bool,
    /// The most findings the review document lists one by one; the rest are counted.
    pub review_max_findings: usize,
    /// A measurement outside a limit of a manufacturing profile by no more than this percent of the limit still passes (0: the limit is exact).
    pub profile_tolerance_percent: f64,
    /// A limit of a manufacturing profile that no measurement answers is an inconclusive warning (on) or only information (off).
    pub profile_unmeasured_is_inconclusive: bool,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            max_file_bytes: 64 * 1024 * 1024,
            max_findings: 1_000_000,
            required_areas: ["schematic", "board", "rules", "manufacturing"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            fail_on_warning: false,
            faulty_findings_block_pass: true,
            review_max_findings: 200,
            profile_tolerance_percent: 0.0,
            profile_unmeasured_is_inconclusive: true,
        }
    }
}

fn flag(text: &str) -> Option<bool> {
    match text {
        "true" | "on" | "yes" => Some(true),
        "false" | "off" | "no" => Some(false),
        _ => None,
    }
}

impl Config {
    /// The text of the example settings file (`config/verifier.cfg`): every key with its default value and what it does.
    pub fn default_file() -> String {
        let d = Config::default();
        format!(
            "\
# Settings of eh3d-design-verifier. Every line is `key = value`; a missing line keeps the value shown here.

# The most bytes a results file may have.
max_file_bytes = {}

# The most findings a results file may hold.
max_findings = {}

# The areas that must have been run for the verdict to be a pass (comma separated; empty means nothing is required).
required_areas = {}

# A warning that is confirmed also makes the verdict a failure (true or false).
fail_on_warning = {}

# A finding with a malformed code, or about an object it does not name, makes a pass inconclusive (true or false).
faulty_findings_block_pass = {}

# The most findings the review document lists one by one; the rest are only counted.
review_max_findings = {}

# A measurement outside a limit of a manufacturing profile by no more than this percent of the limit still passes (0 to 50; 0 means the limit is exact).
profile_tolerance_percent = {}

# A limit of a manufacturing profile that no measurement answers is an inconclusive warning, not a pass (true or false; false makes it information).
profile_unmeasured_is_inconclusive = {}
",
            d.max_file_bytes,
            d.max_findings,
            d.required_areas.join(", "),
            d.fail_on_warning,
            d.faulty_findings_block_pass,
            d.review_max_findings,
            d.profile_tolerance_percent,
            d.profile_unmeasured_is_inconclusive
        )
    }

    /// Parse a settings file (`key = value` lines, `#` comments).
    pub fn parse(text: &str) -> Result<Config, VerifyError> {
        // an editor may save the file with a byte order mark; it is not part of the first key
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut config = Config::default();
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let raw = raw.trim();
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let (key, value) = raw
                .split_once('=')
                .ok_or(VerifyError::ConfigSyntax { line })?;
            let (key, value) = (key.trim(), value.trim());
            let bad = || VerifyError::ConfigBadValue {
                line,
                key: key.to_string(),
            };
            match key {
                "max_file_bytes" => config.max_file_bytes = value.parse().map_err(|_| bad())?,
                "max_findings" => {
                    let n: usize = value.parse().map_err(|_| bad())?;
                    if n == 0 {
                        return Err(bad());
                    }
                    config.max_findings = n;
                }
                "required_areas" => {
                    // an empty list is allowed: nothing is then required
                    let list: Vec<String> = value
                        .split(',')
                        .map(|a| a.trim().to_ascii_lowercase())
                        .filter(|a| !a.is_empty())
                        .collect();
                    if list
                        .iter()
                        .any(|a| !a.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
                    {
                        return Err(bad());
                    }
                    config.required_areas = list;
                }
                "fail_on_warning" => config.fail_on_warning = flag(value).ok_or_else(bad)?,
                "faulty_findings_block_pass" => {
                    config.faulty_findings_block_pass = flag(value).ok_or_else(bad)?
                }
                "review_max_findings" => {
                    let n: usize = value.parse().map_err(|_| bad())?;
                    if n == 0 {
                        return Err(bad());
                    }
                    config.review_max_findings = n;
                }
                "profile_tolerance_percent" => {
                    let n: f64 = value.parse().map_err(|_| bad())?;
                    if !n.is_finite() || !(0.0..=50.0).contains(&n) {
                        return Err(bad());
                    }
                    config.profile_tolerance_percent = n;
                }
                "profile_unmeasured_is_inconclusive" => {
                    config.profile_unmeasured_is_inconclusive = flag(value).ok_or_else(bad)?
                }
                _ => {
                    return Err(VerifyError::ConfigUnknownKey {
                        line,
                        key: key.to_string(),
                    })
                }
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_conservative() {
        let c = Config::parse("").unwrap();
        assert_eq!(c.required_areas.len(), 4);
        assert!(!c.fail_on_warning);
    }

    #[test]
    fn the_example_file_is_the_default_file_and_parses_to_the_defaults() {
        let example = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/config/verifier.cfg"));
        assert_eq!(example, Config::default_file());
        assert_eq!(Config::parse(example).unwrap(), Config::default());
        assert_eq!(Config::default().review_max_findings, 200);
    }

    #[test]
    fn a_byte_order_mark_at_the_start_of_the_settings_is_ignored() {
        let c = Config::parse("\u{feff}max_findings = 5\nreview_max_findings = 3\n").unwrap();
        assert_eq!((c.max_findings, c.review_max_findings), (5, 3));
        assert_eq!(Config::parse("\u{feff}").unwrap(), Config::default());
        // only the first one: a mark further down is still a bad key
        assert!(matches!(
            Config::parse("max_findings = 5\n\u{feff}review_max_findings = 3\n"),
            Err(VerifyError::ConfigUnknownKey { line: 2, .. })
        ));
    }

    #[test]
    fn numbers_that_are_not_whole_are_refused() {
        for bad in [
            "max_file_bytes = -1\n",
            "max_file_bytes = 1.5\n",
            "max_file_bytes = NaN\n",
            "max_file_bytes = inf\n",
            "max_file_bytes = 99999999999999999999999\n",
            "max_findings = 1e3\n",
            "max_findings = NaN\n",
            "review_max_findings = -3\n",
        ] {
            assert!(
                matches!(
                    Config::parse(bad),
                    Err(VerifyError::ConfigBadValue { line: 1, .. })
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn lines_change_values_and_bad_lines_are_refused() {
        let c =
            Config::parse("# c\nrequired_areas = Board, rules\nfail_on_warning = on\n").unwrap();
        assert_eq!(c.required_areas, vec!["board", "rules"]);
        assert!(c.fail_on_warning);
        assert!(Config::parse("required_areas =\n")
            .unwrap()
            .required_areas
            .is_empty());
        assert!(matches!(
            Config::parse("x\n"),
            Err(VerifyError::ConfigSyntax { line: 1 })
        ));
        assert!(matches!(
            Config::parse("a = 1\n"),
            Err(VerifyError::ConfigUnknownKey { line: 1, .. })
        ));
        for bad in [
            "required_areas = a b\n",
            "max_findings = 0\n",
            "fail_on_warning = maybe\n",
            "review_max_findings = 0\n",
            "review_max_findings = many\n",
        ] {
            assert!(
                matches!(
                    Config::parse(bad),
                    Err(VerifyError::ConfigBadValue { line: 1, .. })
                ),
                "{bad:?}"
            );
        }
    }
}
