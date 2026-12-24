// =============================================================================
// EH3D-DESIGN-VERIFIER - src/profile.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of the measurements of a design against a manufacturing profile.
//!
//! The profile is the JSON file of EH3D-MANUFACTURING-PROFILE: limits named `min_<quantity>` or `max_<quantity>` with their bound, their source and the remedy. It is
//! read here without that crate (the two only share the file format), with the same strictness: a field that is not known, a key written twice, a bound or a
//! measurement that is not a finite number are all refused, because each would let a design pass for the wrong reason. A measurement outside a limit is a confirmed
//! error that names the limit, its source and the remedy; a limit that no measurement answers is not a pass, it is an inconclusive warning.

use crate::config::Config;
use crate::error::VerifyError;
use crate::report::{Finding, Scope, Severity, State};
use crate::Code;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The code of a measurement outside a limit of the profile (the code of EH3D-MANUFACTURING-PROFILE, so a finding means the same everywhere).
pub const VIOLATION_CODE: &str = "PHOENIX-MPRO-006";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LimitIn {
    value: f64,
    #[serde(default)]
    source: String,
    #[serde(default)]
    remedy: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileIn {
    name: String,
    #[allow(dead_code)]
    kind: String,
    #[serde(default)]
    source: String,
    #[allow(dead_code)]
    #[serde(default)]
    tools: Vec<serde::de::IgnoredAny>,
    #[serde(default, deserialize_with = "unique_map")]
    limits: BTreeMap<String, LimitIn>,
}

/// A JSON object read as a map that refuses a key written twice: the last one would take the place of the others without a word.
fn unique_map<'de, D, V>(deserializer: D) -> Result<BTreeMap<String, V>, D::Error>
where
    D: serde::Deserializer<'de>,
    V: Deserialize<'de>,
{
    struct Unique<V>(std::marker::PhantomData<V>);
    impl<'de, V: Deserialize<'de>> serde::de::Visitor<'de> for Unique<V> {
        type Value = BTreeMap<String, V>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an object")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Self::Value, A::Error> {
            let mut out = BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, V>()? {
                if out.contains_key(&key) {
                    return Err(serde::de::Error::custom(format!(
                        "the key `{key}` is written twice"
                    )));
                }
                out.insert(key, value);
            }
            Ok(out)
        }
    }
    deserializer.deserialize_map(Unique(std::marker::PhantomData))
}

fn bad(message: impl Into<String>) -> VerifyError {
    VerifyError::BadJson(message.into())
}

fn without_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

fn parse_profile(text: &str, config: &Config) -> Result<ProfileIn, VerifyError> {
    if text.len() as u64 > config.max_file_bytes {
        return Err(VerifyError::TooLarge {
            what: "profile bytes",
        });
    }
    let text = without_bom(text);
    if !text.trim_start().starts_with('{') {
        return Err(bad("the profile: a JSON object was expected"));
    }
    let profile: ProfileIn =
        serde_json::from_str(text).map_err(|e| bad(format!("the profile: {e}")))?;
    if profile.limits.len() > config.max_findings {
        return Err(VerifyError::TooLarge {
            what: "profile limits",
        });
    }
    Ok(profile)
}

fn parse_measurements(text: &str, config: &Config) -> Result<BTreeMap<String, f64>, VerifyError> {
    if text.len() as u64 > config.max_file_bytes {
        return Err(VerifyError::TooLarge {
            what: "measurements bytes",
        });
    }
    let mut reader = serde_json::Deserializer::from_str(without_bom(text));
    let map: BTreeMap<String, f64> = unique_map(&mut reader)
        .map_err(|e: serde_json::Error| bad(format!("the measurements: {e}")))?;
    reader
        .end()
        .map_err(|e| bad(format!("the measurements: {e}")))?;
    if let Some((quantity, _)) = map.iter().find(|(_, v)| !v.is_finite()) {
        return Err(bad(format!(
            "the measurement `{quantity}` is not a finite number"
        )));
    }
    Ok(map)
}

/// The findings of the measurements of a design against a profile, sorted by the name of the limit.
///
/// A measurement that is outside a limit is a confirmed error. A limit that no measurement answers is an inconclusive warning (unless the setting
/// `profile_unmeasured_is_inconclusive` is off, when it is information), so a design is never passed on limits that were not looked at.
pub fn findings(
    profile_text: &str,
    measurements_text: &str,
    config: &Config,
) -> Result<Vec<Finding>, VerifyError> {
    let profile = parse_profile(profile_text, config)?;
    let measurements = parse_measurements(measurements_text, config)?;
    let rule = format!("manufacturing profile `{}`", profile.name);
    let mut out = Vec::new();
    for (name, limit) in &profile.limits {
        let (is_min, quantity) = if let Some(q) = name.strip_prefix("min_") {
            (true, q)
        } else if let Some(q) = name.strip_prefix("max_") {
            (false, q)
        } else {
            return Err(bad(format!(
                "the limit `{name}` does not start with min_ or max_"
            )));
        };
        if !limit.value.is_finite() {
            return Err(bad(format!("the limit `{name}` is not a finite number")));
        }
        let object = Some(format!("limit:{name}"));
        let Some(&measured) = measurements.get(quantity) else {
            out.push(Finding {
                code: Code::LimitNotEvaluated.as_str().to_string(),
                severity: if config.profile_unmeasured_is_inconclusive {
                    Severity::Warning
                } else {
                    Severity::Info
                },
                state: if config.profile_unmeasured_is_inconclusive {
                    State::Inconclusive
                } else {
                    State::Confirmed
                },
                object,
                scope: Scope::Object,
                message: format!("no measurement of `{quantity}` answers the limit `{name}`"),
                rule: rule.clone(),
            });
            continue;
        };
        let tolerance = limit.value.abs() * config.profile_tolerance_percent / 100.0;
        let outside = if is_min {
            measured < limit.value - tolerance
        } else {
            measured > limit.value + tolerance
        };
        if !outside {
            continue;
        }
        let source = if limit.source.is_empty() {
            &profile.source
        } else {
            &limit.source
        };
        let mut message = format!(
            "{quantity} is {measured}, {} {} ({name})",
            if is_min {
                "below the minimum"
            } else {
                "above the maximum"
            },
            limit.value
        );
        if !source.is_empty() {
            message.push_str(&format!("; source: {source}"));
        }
        if !limit.remedy.is_empty() {
            message.push_str(&format!("; remedy: {}", limit.remedy));
        }
        out.push(Finding {
            code: VIOLATION_CODE.to_string(),
            severity: Severity::Error,
            state: State::Confirmed,
            object,
            scope: Scope::Object,
            message,
            rule: rule.clone(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::{Report, Results, Verdict};

    const PROFILE: &str = r#"{"name":"Board house","kind":"supplier","source":"price list",
        "limits":{"min_track_mm":{"value":0.15,"remedy":"widen the tracks"},
                  "max_spindle_rpm":{"value":24000,"source":"manual"}}}"#;

    fn cfg() -> Config {
        Config::default()
    }

    #[test]
    fn a_violation_names_the_profile_limit_and_what_to_change() {
        let found = findings(PROFILE, r#"{"track_mm":0.1,"spindle_rpm":20000}"#, &cfg()).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        let f = &found[0];
        assert_eq!(f.code, VIOLATION_CODE);
        assert_eq!((f.severity, f.state), (Severity::Error, State::Confirmed));
        assert_eq!(f.object.as_deref(), Some("limit:min_track_mm"));
        assert!(
            f.message.contains("below the minimum 0.15"),
            "{}",
            f.message
        );
        assert!(f.message.contains("source: price list"), "{}", f.message);
        assert!(f.message.contains("remedy: widen the tracks"));
        assert!(f.rule.contains("Board house"));
    }

    #[test]
    fn a_maximum_is_checked_and_its_own_source_wins() {
        let found = findings(PROFILE, r#"{"track_mm":0.2,"spindle_rpm":30000}"#, &cfg()).unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].message.contains("above the maximum 24000"));
        assert!(found[0].message.contains("source: manual"));
        assert!(!found[0].message.contains("remedy"));
    }

    #[test]
    fn a_measurement_exactly_on_the_limit_passes() {
        let found = findings(PROFILE, r#"{"track_mm":0.15,"spindle_rpm":24000}"#, &cfg()).unwrap();
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn the_tolerance_of_the_settings_lets_a_near_value_pass_and_a_far_one_not() {
        let config = Config::parse("profile_tolerance_percent = 10\n").unwrap();
        let near = r#"{"track_mm":0.14,"spindle_rpm":24000}"#;
        assert!(findings(PROFILE, near, &config).unwrap().is_empty());
        let far = r#"{"track_mm":0.13,"spindle_rpm":24000}"#;
        assert_eq!(findings(PROFILE, far, &config).unwrap().len(), 1);
        assert_eq!(findings(PROFILE, near, &cfg()).unwrap().len(), 1);
    }

    #[test]
    fn a_limit_without_a_measurement_is_inconclusive_and_never_a_pass() {
        let found = findings(PROFILE, r#"{"track_mm":0.2}"#, &cfg()).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].code, "PHOENIX-DVER-008");
        assert_eq!(
            (found[0].severity, found[0].state),
            (Severity::Warning, State::Inconclusive)
        );
        let loose = Config::parse("profile_unmeasured_is_inconclusive = off\n").unwrap();
        let found = findings(PROFILE, r#"{"track_mm":0.2}"#, &loose).unwrap();
        assert_eq!(
            (found[0].severity, found[0].state),
            (Severity::Info, State::Confirmed)
        );
    }

    #[test]
    fn an_empty_measurement_file_answers_nothing() {
        let found = findings(PROFILE, "{}", &cfg()).unwrap();
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|f| f.state == State::Inconclusive));
    }

    #[test]
    fn the_findings_come_sorted_by_the_name_of_the_limit() {
        let found = findings(PROFILE, r#"{"track_mm":0.01,"spindle_rpm":99999}"#, &cfg()).unwrap();
        let objects: Vec<_> = found.iter().map(|f| f.object.clone().unwrap()).collect();
        assert_eq!(objects, vec!["limit:max_spindle_rpm", "limit:min_track_mm"]);
    }

    #[test]
    fn what_makes_a_verdict_meaningless_is_refused() {
        let ok = r#"{"track_mm":0.2}"#;
        let refused = [
            // a key written twice in the limits
            r#"{"name":"n","kind":"machine","limits":{"min_a_mm":{"value":1},"min_a_mm":{"value":0}}}"#,
            // a field the format does not know
            r#"{"name":"n","kind":"machine","limits":{"min_a_mm":{"value":1,"unit":"mm"}}}"#,
            r#"{"name":"n","kind":"machine","colour":"red"}"#,
            // a limit that is not min_ or max_
            r#"{"name":"n","kind":"machine","limits":{"track_mm":{"value":1}}}"#,
            // a bound that is not a number
            r#"{"name":"n","kind":"machine","limits":{"min_track_mm":{"value":"wide"}}}"#,
            // not an object
            "[]",
            "",
            "{",
            "null",
        ];
        for text in refused {
            assert!(
                matches!(findings(text, ok, &cfg()), Err(VerifyError::BadJson(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn a_measurement_that_is_not_a_finite_number_or_is_written_twice_is_refused() {
        for m in [
            r#"{"track_mm":1e999}"#,
            r#"{"track_mm":"x"}"#,
            r#"{"track_mm":1,"track_mm":2}"#,
            r#"{"track_mm":1} extra"#,
            "[1]",
            "",
        ] {
            assert!(
                matches!(findings(PROFILE, m, &cfg()), Err(VerifyError::BadJson(_))),
                "{m}"
            );
        }
    }

    #[test]
    fn a_byte_order_mark_and_the_tools_of_a_profile_are_accepted() {
        let with_tools = format!(
            "\u{feff}{}",
            r#"{"name":"n","kind":"machine","tools":[{"number":1,"diameter_mm":3.0}],"limits":{"min_a_mm":{"value":1}}}"#
        );
        let found = findings(&with_tools, "\u{feff}{\"a_mm\":0.5}", &cfg()).unwrap();
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn a_file_over_the_size_limit_is_refused() {
        let config = Config::parse("max_file_bytes = 10\n").unwrap();
        assert!(matches!(
            findings(PROFILE, "{}", &config),
            Err(VerifyError::TooLarge { .. })
        ));
        let config = Config::parse("max_file_bytes = 300\n").unwrap();
        let big = format!("{{\"a_mm\":1{}}}", " ".repeat(400));
        assert!(matches!(
            findings(PROFILE, &big, &config),
            Err(VerifyError::TooLarge { .. })
        ));
    }

    #[test]
    fn the_findings_enter_a_report_and_decide_its_verdict() {
        let mut results = Results {
            design: "d".into(),
            rule_version: "r".into(),
            areas_run: ["schematic", "board", "rules", "manufacturing"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            findings: Vec::new(),
            revision: None,
        };
        let config = cfg();
        // the measurements answer every limit and are inside: pass
        results.findings =
            findings(PROFILE, r#"{"track_mm":0.2,"spindle_rpm":1}"#, &config).unwrap();
        assert_eq!(Report::build(&results, &config).verdict, Verdict::Pass);
        // a limit nobody measured: inconclusive
        results.findings = findings(PROFILE, r#"{"track_mm":0.2}"#, &config).unwrap();
        let report = Report::build(&results, &config);
        assert_eq!(report.verdict, Verdict::Inconclusive);
        // the only problem is that something could not be decided: the findings are well formed
        assert!(
            report.problems.iter().all(|p| p.code == Code::Undecided),
            "{:?}",
            report.problems
        );
        // a violation: fail, and a violation wins over an inconclusive result
        results.findings = findings(PROFILE, r#"{"track_mm":0.01}"#, &config).unwrap();
        assert_eq!(Report::build(&results, &config).verdict, Verdict::Fail);
    }

    #[test]
    fn a_random_campaign_agrees_with_the_plain_comparison_of_each_bound() {
        // fixed seed: a failure can be repeated
        let mut state = 0x1234_5678_9ABC_DEF1u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for round in 0..300 {
            let bound = (next() % 1000) as f64 / 10.0;
            let value = (next() % 1000) as f64 / 10.0;
            let is_min = next() % 2 == 0;
            let name = if is_min { "min_x_mm" } else { "max_x_mm" };
            let profile = format!(
                r#"{{"name":"n","kind":"machine","source":"s","limits":{{"{name}":{{"value":{bound}}}}}}}"#
            );
            let found = findings(&profile, &format!(r#"{{"x_mm":{value}}}"#), &cfg()).unwrap();
            let outside = if is_min { value < bound } else { value > bound };
            assert_eq!(found.len(), usize::from(outside), "round {round}");
        }
    }
}
