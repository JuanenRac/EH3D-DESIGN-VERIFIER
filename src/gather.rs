// =============================================================================
// EH3D-DESIGN-VERIFIER - src/gather.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The reports of the board tool (EH3D-PHOENIX-PCB) gathered into one results file.
//!
//! Three report formats are read, the ones the board tool writes with `--json`: `phoenix-erc/1` (the schematic), `phoenix-check/1` (the design rules) and
//! `phoenix-connectivity/1` (the board against the schematic). Each has two lists, never mixed: `confirmed` becomes confirmed findings and `inconclusive`
//! becomes inconclusive ones, with the code and the severity as they were written. Each report marks the area it covers as run; the area can be chosen for a
//! report (`manufacturing=file` for a check run with the profile of a maker). The reading is strict: an unknown format or field is refused, and so is a report
//! that says it passes while it holds a proven error. The formats are read here from their description; the program that writes them is not run.

use crate::config::Config;
use crate::error::VerifyError;
use crate::report::{Finding, Results, Scope, Severity, State};
use serde::Deserialize;
use std::collections::BTreeSet;

/// The formats that are read, with the area each one covers when the person names none.
pub const FORMATS: [(&str, &str); 3] = [
    ("phoenix-erc/1", "schematic"),
    ("phoenix-check/1", "rules"),
    ("phoenix-connectivity/1", "board"),
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReportIn {
    schema: String,
    passes: bool,
    confirmed: Vec<FindingIn>,
    inconclusive: Vec<FindingIn>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FindingIn {
    #[allow(dead_code)]
    #[serde(default)]
    rank: u64,
    rule: String,
    code: String,
    severity: Severity,
    location: String,
    #[allow(dead_code)]
    #[serde(default)]
    at_nm: Option<[i64; 2]>,
    #[serde(default)]
    measured_nm: Option<i64>,
    #[serde(default)]
    limit_nm: Option<i64>,
    #[serde(default)]
    detail: String,
}

/// One report to gather: its text and, when the person chose it, the area it covers.
#[derive(Debug, Clone)]
pub struct Source<'a> {
    /// The area the report covers; `None` takes the area of its format.
    pub area: Option<&'a str>,
    /// The JSON text of the report.
    pub text: &'a str,
}

fn bad(message: impl Into<String>) -> VerifyError {
    VerifyError::BadInput(message.into())
}

fn message(finding: &FindingIn) -> String {
    let mut parts = Vec::new();
    if let Some(measured) = finding.measured_nm {
        parts.push(format!("measured {measured} nm"));
    }
    if let Some(limit) = finding.limit_nm {
        parts.push(format!("limit {limit} nm"));
    }
    if !finding.detail.is_empty() {
        parts.push(finding.detail.clone());
    }
    parts.join(", ")
}

/// Gather reports into the results of one design. At least one report is needed; the design and the version of the rules must be named, because the reports
/// do not say them.
pub fn gather(
    design: &str,
    rule_version: &str,
    sources: &[Source<'_>],
    config: &Config,
) -> Result<Results, VerifyError> {
    if design.trim().is_empty() || rule_version.trim().is_empty() {
        return Err(bad(
            "the design and the version of the rules must be named: the reports do not say them",
        ));
    }
    if sources.is_empty() {
        return Err(bad("there is no report to gather"));
    }
    let mut areas = BTreeSet::new();
    let mut findings = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        let number = index + 1;
        if source.text.len() as u64 > config.max_file_bytes {
            return Err(VerifyError::TooLarge {
                what: "report bytes",
            });
        }
        let text = source.text.strip_prefix('\u{feff}').unwrap_or(source.text);
        if !text.trim_start().starts_with('{') {
            return Err(VerifyError::BadJson(format!(
                "report {number}: a JSON object was expected"
            )));
        }
        let report: ReportIn = serde_json::from_str(text)
            .map_err(|e| VerifyError::BadJson(format!("report {number}: {e}")))?;
        let default_area = FORMATS
            .iter()
            .find(|(schema, _)| *schema == report.schema)
            .map(|(_, area)| *area)
            .ok_or_else(|| {
                bad(format!(
                    "report {number}: the format `{}` is not one of phoenix-erc/1, phoenix-check/1 and phoenix-connectivity/1",
                    report.schema
                ))
            })?;
        if report.passes
            && report
                .confirmed
                .iter()
                .any(|f| f.severity == Severity::Error)
        {
            return Err(bad(format!(
                "report {number}: it says that it passes and holds a proven error"
            )));
        }
        if !report.passes
            && !report
                .confirmed
                .iter()
                .any(|f| f.severity == Severity::Error)
        {
            return Err(bad(format!(
                "report {number}: it says that it does not pass and holds no proven error"
            )));
        }
        let area = source.area.unwrap_or(default_area).to_ascii_lowercase();
        // a report covers what its format checks: it cannot mark another of the areas of the suite as run. A name of the person (manufacturing, ...) is free.
        let own = report.schema != "phoenix-erc/1" || area != "manufacturing";
        if !own || (FORMATS.iter().any(|(_, other)| *other == area) && area != default_area) {
            return Err(bad(format!(
                "report {number}: the format `{}` does not cover the area `{area}`",
                report.schema
            )));
        }
        areas.insert(area);
        let total = findings.len() + report.confirmed.len() + report.inconclusive.len();
        if total > config.max_findings {
            return Err(VerifyError::TooLarge { what: "findings" });
        }
        let lists = [
            (State::Confirmed, &report.confirmed),
            (State::Inconclusive, &report.inconclusive),
        ];
        for (state, list) in lists {
            for finding in list {
                findings.push(Finding {
                    code: finding.code.clone(),
                    severity: finding.severity,
                    state,
                    object: Some(finding.location.clone()).filter(|l| !l.trim().is_empty()),
                    scope: Scope::Object,
                    message: message(finding),
                    rule: format!("{} ({})", finding.rule, report.schema),
                });
            }
        }
    }
    findings.sort();
    Ok(Results {
        design: design.to_string(),
        rule_version: rule_version.to_string(),
        areas_run: areas.into_iter().collect(),
        findings,
        revision: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::{Report, Verdict};

    /// A report in the layout the board tool writes with `--json`.
    const CHECK: &str = r#"{"schema":"phoenix-check/1","passes":false,
      "confirmed":[{"rank":5,"rule":"copper_clearance","code":"PHOENIX-CHECK-005","severity":"error","location":"R1.2 and net GND",
        "at_nm":[1000,2000],"measured_nm":100,"limit_nm":200,"detail":""}],
      "inconclusive":[{"rank":19,"rule":"not_judged","code":"PHOENIX-CHECK-019","severity":"warning","location":"U3","at_nm":null,
        "measured_nm":null,"limit_nm":null,"detail":"a shape that is not supported"}]}"#;
    const ERC: &str = r#"{"schema":"phoenix-erc/1","passes":true,
      "confirmed":[{"rank":2,"rule":"single_pin_net","code":"PHOENIX-ERC-002","severity":"warning","location":"net A","detail":""}],
      "inconclusive":[]}"#;
    const CONNECTIVITY: &str =
        r#"{"schema":"phoenix-connectivity/1","passes":true,"confirmed":[],"inconclusive":[]}"#;

    fn of(text: &str) -> Source<'_> {
        Source { area: None, text }
    }

    #[test]
    fn a_report_cannot_mark_an_area_that_its_format_does_not_check() {
        let with = |area: &'static str, text: &'static str| {
            gather(
                "d",
                "r",
                &[Source {
                    area: Some(area),
                    text,
                }],
                &Config::default(),
            )
        };
        assert!(with("schematic", CHECK).is_err());
        assert!(with("board", CHECK).is_err());
        assert!(with("manufacturing", ERC).is_err());
        assert!(with("manufacturing", CHECK).is_ok());
        assert!(with("schematic", ERC).is_ok());
    }

    #[test]
    fn a_board_report_in_the_format_of_the_board_tool_gives_the_expected_verdict() {
        let results = gather(
            "board-7",
            "rules 2",
            &[of(ERC), of(CHECK), of(CONNECTIVITY)],
            &Config::default(),
        )
        .unwrap();
        assert_eq!(results.areas_run, ["board", "rules", "schematic"]);
        assert_eq!(results.findings.len(), 3);
        let report = Report::build(&results, &Config::default());
        // a proven error wins over the missing manufacturing area
        assert_eq!(report.verdict, Verdict::Fail);
        let error = results
            .findings
            .iter()
            .find(|f| f.code == "PHOENIX-CHECK-005")
            .unwrap();
        assert_eq!(error.state, State::Confirmed);
        assert_eq!(error.object.as_deref(), Some("R1.2 and net GND"));
        assert_eq!(error.message, "measured 100 nm, limit 200 nm");
        assert_eq!(error.rule, "copper_clearance (phoenix-check/1)");
        let unsure = results
            .findings
            .iter()
            .find(|f| f.code == "PHOENIX-CHECK-019")
            .unwrap();
        assert_eq!(unsure.state, State::Inconclusive);
    }

    #[test]
    fn a_clean_run_of_every_area_is_a_pass_and_an_area_can_be_chosen() {
        let clean =
            r#"{"schema":"phoenix-check/1","passes":true,"confirmed":[],"inconclusive":[]}"#;
        let erc = r#"{"schema":"phoenix-erc/1","passes":true,"confirmed":[],"inconclusive":[]}"#;
        let results = gather(
            "d",
            "r",
            &[
                of(erc),
                of(clean),
                of(CONNECTIVITY),
                Source {
                    area: Some("Manufacturing"),
                    text: clean,
                },
            ],
            &Config::default(),
        )
        .unwrap();
        assert_eq!(
            Report::build(&results, &Config::default()).verdict,
            Verdict::Pass
        );
        let without = gather("d", "r", &[of(erc)], &Config::default()).unwrap();
        assert_eq!(
            Report::build(&without, &Config::default()).verdict,
            Verdict::Inconclusive
        );
    }

    #[test]
    fn the_results_file_that_is_gathered_is_read_back_the_same() {
        let results = gather("d", "r", &[of(CHECK)], &Config::default()).unwrap();
        let text = serde_json::to_string(&results).unwrap();
        assert_eq!(
            Results::from_json(&text, &Config::default()).unwrap(),
            results
        );
    }

    #[test]
    fn a_report_that_cannot_be_trusted_is_refused_with_the_reason() {
        let config = Config::default();
        let refused = |design: &str, text: &str| {
            gather(design, "r", &[of(text)], &config)
                .unwrap_err()
                .to_string()
        };
        assert!(refused("d", "[]").contains("JSON object"));
        assert!(refused(
            "d",
            r#"{"schema":"phoenix-drc/1","passes":true,"confirmed":[],"inconclusive":[]}"#
        )
        .contains("phoenix-drc/1"));
        assert!(
            refused("d", &CHECK.replace("\"passes\":false", "\"passes\":true"))
                .contains("proven error")
        );
        assert!(
            refused("d", &ERC.replace("\"passes\":true", "\"passes\":false"))
                .contains("no proven error")
        );
        assert!(refused(
            "d",
            &ERC.replace("\"detail\":\"\"", "\"detail\":\"\",\"extra\":1")
        )
        .contains("report 1"));
        assert!(refused(" ", ERC).contains("must be named"));
        assert!(gather("d", "r", &[], &config).is_err());
        let small = Config {
            max_findings: 1,
            ..Config::default()
        };
        assert!(gather("d", "r", &[of(CHECK)], &small).is_err());
    }
}
