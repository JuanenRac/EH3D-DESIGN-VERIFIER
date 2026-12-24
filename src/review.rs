// =============================================================================
// EH3D-DESIGN-VERIFIER - src/review.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The review document: the report written as text a person can read, sign and file.
//!
//! It lists what a reviewer needs to know what the verdict rests on: the rules that were applied, the data that was used (the areas that were run and the hash of
//! the canonical report) and the version of the tool. It adds nothing that is not in the report, reads no clock and prints the same text for the same report.
//! The redacted form carries only codes, severities, states and counts, like `report --redacted`.

use crate::config::Config;
use crate::report::{Finding, Report, Scope, Severity, State, Verdict};
use crate::words::{self, say};
use eh3d_i18n::Lang;
use std::collections::BTreeMap;

/// Text for a list: the items separated by commas, or `none`.
pub(crate) fn list(items: &[String], lang: Lang) -> String {
    if items.is_empty() {
        lang.pick(&words::NONE).to_string()
    } else {
        items.join(", ")
    }
}

/// What replaces a name of the results (the version of the rules, an area) that is not made of plain characters.
const MALFORMED_TOKEN: &str = "(malformed value)";

/// A name from the results as it may be printed: itself when it is 1 to 64 letters, digits, dots, dashes, underscores or plus signs, a fixed marker when it is not, so that nothing else can reach the review.
fn printable_token(text: &str) -> &str {
    let plain = !text.is_empty()
        && text.chars().count() <= 64
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'));
    if plain {
        text
    } else {
        MALFORMED_TOKEN
    }
}

/// A text from the results put on one line: control characters become spaces and the ends are trimmed.
pub(crate) fn one_line(text: &str) -> String {
    let spaced: String = text
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect();
    spaced.trim().to_string()
}

/// A text for a table cell: one line, and the bar that separates cells is escaped, and the backslash first, so that a backslash written before a bar
/// cannot cancel the escape of the bar.
fn cell(text: &str) -> String {
    one_line(text).replace('\\', "\\\\").replace('|', "\\|")
}

pub(crate) fn verdict_word(verdict: Verdict, lang: Lang) -> &'static str {
    lang.pick(match verdict {
        Verdict::Pass => &words::PASS,
        Verdict::Fail => &words::FAIL,
        Verdict::Inconclusive => &words::INCONCLUSIVE,
    })
}

pub(crate) fn severity_word(severity: Severity, lang: Lang) -> &'static str {
    lang.pick(match severity {
        Severity::Error => &words::SEV_ERROR,
        Severity::Warning => &words::SEV_WARNING,
        Severity::Info => &words::SEV_INFO,
    })
}

pub(crate) fn state_word(state: State, lang: Lang) -> &'static str {
    lang.pick(match state {
        State::Confirmed => &words::CONFIRMED,
        State::Inconclusive => &words::INCONCLUSIVE,
    })
}

fn finding_line(f: &Finding, lang: Lang) -> String {
    let object = if f.scope == Scope::Design {
        lang.pick(&words::WHOLE_DESIGN).to_string()
    } else {
        match f.object.as_deref().map(one_line) {
            Some(o) if !o.is_empty() => o,
            _ => lang.pick(&words::NO_OBJECT).to_string(),
        }
    };
    let message = one_line(&f.message);
    let mut line = format!(
        "- `{}` {} {}",
        crate::report::printable_code(&f.code),
        state_word(f.state, lang),
        object
    );
    if !message.is_empty() {
        line.push_str(": ");
        line.push_str(&message);
    }
    line
}

/// Write the review document of a report. With `redacted` set the design name, the objects, the messages and the names of the rules are left out.
pub fn render(report: &Report, config: &Config, redacted: bool) -> String {
    render_in(report, config, redacted, Lang::En)
}

/// [`render`] in one of the eight languages of the suite. The words that come from the results stay as they were written.
pub fn render_in(report: &Report, config: &Config, redacted: bool, lang: Lang) -> String {
    let mut out: Vec<String> = Vec::new();
    out.push(format!("# {}", lang.pick(&words::TITLE)));
    out.push(String::new());
    if !redacted {
        let design = one_line(&report.design);
        out.push(format!("- {}", say(&words::DESIGN, lang, &[&design])));
    }
    let line = |text: &words::Text, value: &str| format!("- {}", say(text, lang, &[value]));
    out.push(line(&words::VERDICT, verdict_word(report.verdict, lang)));
    out.push(line(
        &words::RULE_VERSION,
        printable_token(&report.rule_version),
    ));
    out.push(line(&words::HASH, &report.hash));
    if let Some(revision) = &report.revision {
        out.push(line(&words::REVISION, &printable_token(revision)));
    }
    let tool = format!("eh3d-design-verifier {}", env!("CARGO_PKG_VERSION"));
    out.push(line(&words::TOOL, &tool));

    let count = |s: Severity| report.findings.iter().filter(|f| f.severity == s).count();
    let inconclusive = report
        .findings
        .iter()
        .filter(|f| f.state == State::Inconclusive)
        .count();
    let not_run: Vec<String> = config
        .required_areas
        .iter()
        .filter(|a| !report.areas_run.contains(a))
        .cloned()
        .collect();
    out.push(String::new());
    out.push(format!("## {}", lang.pick(&words::DATA_USED)));
    out.push(String::new());
    let areas_run: Vec<String> = report
        .areas_run
        .iter()
        .map(|a| printable_token(a).to_string())
        .collect();
    out.push(line(&words::AREAS_RUN, &list(&areas_run, lang)));
    out.push(line(
        &words::AREAS_REQUIRED,
        &list(&config.required_areas, lang),
    ));
    out.push(line(&words::AREAS_NOT_RUN, &list(&not_run, lang)));
    let numbers = [
        report.findings.len(),
        count(Severity::Error),
        count(Severity::Warning),
        count(Severity::Info),
        inconclusive,
    ]
    .map(|n| n.to_string());
    let numbers: Vec<&str> = numbers.iter().map(String::as_str).collect();
    out.push(format!("- {}", say(&words::FINDINGS_LINE, lang, &numbers)));
    out.push(line(&words::SETTING, &config.fail_on_warning.to_string()));
    out.push(String::new());

    if redacted {
        out.push(format!("## {}", lang.pick(&words::COUNTS)));
        out.push(String::new());
        let mut rows: BTreeMap<(&str, Severity, State), usize> = BTreeMap::new();
        for f in &report.findings {
            *rows
                .entry((crate::report::printable_code(&f.code), f.severity, f.state))
                .or_insert(0) += 1;
        }
        if rows.is_empty() {
            out.push(lang.pick(&words::NO_FINDINGS).to_string());
        } else {
            out.push(format!(
                "| {} | {} | {} | {} |",
                lang.pick(&words::COL_CODE),
                lang.pick(&words::COL_SEVERITY),
                lang.pick(&words::COL_STATE),
                lang.pick(&words::COL_FINDINGS)
            ));
            out.push("|---|---|---|---|".to_string());
            for ((code, severity, state), n) in rows {
                out.push(format!(
                    "| {} | {} | {} | {} |",
                    cell(code),
                    severity_word(severity, lang),
                    state_word(state, lang),
                    n
                ));
            }
        }
    } else {
        out.push(format!("## {}", lang.pick(&words::RULES_APPLIED)));
        out.push(String::new());
        let mut rules: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        for f in &report.findings {
            *rules
                .entry((f.rule.as_str(), crate::report::printable_code(&f.code)))
                .or_insert(0) += 1;
        }
        if rules.is_empty() {
            out.push(lang.pick(&words::NO_FINDINGS).to_string());
        } else {
            out.push(format!(
                "| {} | {} | {} |",
                lang.pick(&words::COL_RULE),
                lang.pick(&words::COL_CODE),
                lang.pick(&words::COL_FINDINGS)
            ));
            out.push("|---|---|---|".to_string());
            for ((rule, code), n) in rules {
                let name = if one_line(rule).is_empty() {
                    lang.pick(&words::NOT_STATED).to_string()
                } else {
                    cell(rule)
                };
                out.push(format!("| {} | {} | {} |", name, cell(code), n));
            }
        }
        out.push(String::new());
        out.push(format!("## {}", lang.pick(&words::COL_FINDINGS)));
        out.push(String::new());
        if report.findings.is_empty() {
            out.push(lang.pick(&words::NO_FINDINGS).to_string());
        } else {
            let mut budget = config.review_max_findings;
            let mut listed = 0usize;
            for (severity, title) in [
                (Severity::Error, &words::ERRORS),
                (Severity::Warning, &words::WARNINGS),
                (Severity::Info, &words::INFORMATION),
            ] {
                let take: Vec<&Finding> = report
                    .findings
                    .iter()
                    .filter(|f| f.severity == severity)
                    .take(budget)
                    .collect();
                if take.is_empty() {
                    continue;
                }
                budget -= take.len();
                listed += take.len();
                out.push(format!("### {}", lang.pick(title)));
                out.push(String::new());
                for f in take {
                    out.push(finding_line(f, lang));
                }
                out.push(String::new());
            }
            let left = report.findings.len() - listed;
            let limit = config.review_max_findings.to_string();
            if left == 1 {
                out.push(say(&words::MORE_ONE, lang, &[&limit]));
            } else if left > 1 {
                out.push(say(&words::MORE_MANY, lang, &[&left.to_string(), &limit]));
            } else {
                // the blank line after the last list is not needed
                out.pop();
            }
        }
    }

    out.push(String::new());
    out.push(format!("## {}", lang.pick(&words::PROBLEMS)));
    out.push(String::new());
    if report.problems.is_empty() {
        out.push(lang.pick(&words::NO_PROBLEMS).to_string());
    } else {
        for p in &report.problems {
            if redacted {
                out.push(format!("- {}", p.code.as_str()));
            } else {
                out.push(format!("- {}: {}", p.code.as_str(), one_line(&p.message)));
            }
        }
    }
    let mut text = out.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Problem;
    use crate::Code;

    fn finding(
        code: &str,
        severity: Severity,
        state: State,
        object: Option<&str>,
        scope: Scope,
        message: &str,
        rule: &str,
    ) -> Finding {
        Finding {
            code: code.to_string(),
            severity,
            state,
            object: object.map(str::to_string),
            scope,
            message: message.to_string(),
            rule: rule.to_string(),
        }
    }

    fn report() -> Report {
        Report {
            design: "board-7".to_string(),
            rule_version: "2.1".to_string(),
            revision: None,
            verdict: Verdict::Fail,
            findings: vec![
                finding(
                    "PHOENIX-DRC-001",
                    Severity::Error,
                    State::Confirmed,
                    Some("R1"),
                    Scope::Object,
                    "too close",
                    "clearance v2",
                ),
                finding(
                    "PHOENIX-DRC-001",
                    Severity::Error,
                    State::Confirmed,
                    Some("R2"),
                    Scope::Object,
                    "too close",
                    "clearance v2",
                ),
                finding(
                    "PHOENIX-MFG-004",
                    Severity::Warning,
                    State::Inconclusive,
                    Some("U1"),
                    Scope::Object,
                    "profile\nunknown",
                    "drill min v1",
                ),
                finding(
                    "PHOENIX-NET-009",
                    Severity::Info,
                    State::Confirmed,
                    None,
                    Scope::Design,
                    "ok",
                    "",
                ),
            ],
            problems: vec![
                Problem {
                    code: Code::Undecided,
                    message: "1 findings could not be decided".to_string(),
                },
                Problem {
                    code: Code::AreaNotRun,
                    message: "the area `manufacturing` is required and was not run".to_string(),
                },
                Problem {
                    code: Code::AreaNotRun,
                    message: "the area `schematic` is required and was not run".to_string(),
                },
            ],
            areas_run: vec!["board".to_string(), "rules".to_string()],
            hash: "abc123".to_string(),
        }
    }

    #[test]
    fn a_backslash_before_a_bar_in_a_rule_name_cannot_open_a_cell() {
        assert_eq!(cell("a|b"), "a\\|b");
        assert_eq!(cell("a\\|b"), "a\\\\\\|b");
        assert_eq!(cell("a\\"), "a\\\\");
        let mut r = report();
        r.findings[0].rule = "x\\|forged".to_string();
        let text = render(&r, &Config::default(), false);
        let row = text
            .lines()
            .find(|l| l.contains("forged"))
            .expect("the row of the rule");
        // every bar of the row is the separator of a cell or has an odd number of backslashes before it
        let mut bars = 0;
        let chars: Vec<char> = row.chars().collect();
        for (i, c) in chars.iter().enumerate() {
            if *c == '|' {
                let before = chars[..i].iter().rev().take_while(|b| **b == '\\').count();
                if before % 2 == 0 {
                    bars += 1;
                }
            }
        }
        assert_eq!(bars, 4, "{row}");
    }

    #[test]
    fn the_review_lists_the_rules_the_data_and_the_findings() {
        let expected = format!(
            "\
# Design review

- Design: board-7
- Verdict: fail
- Rule version: 2.1
- Report hash (SHA-256): abc123
- Tool: eh3d-design-verifier {}

## Data used

- Areas run: board, rules
- Areas required: schematic, board, rules, manufacturing
- Required areas not run: schematic, manufacturing
- Findings: 4 (errors 2, warnings 1, information 1; inconclusive 1)
- Setting fail_on_warning: false

## Rules applied

| Rule | Code | Findings |
|---|---|---|
| (not stated) | PHOENIX-NET-009 | 1 |
| clearance v2 | PHOENIX-DRC-001 | 2 |
| drill min v1 | PHOENIX-MFG-004 | 1 |

## Findings

### Errors

- `PHOENIX-DRC-001` confirmed R1: too close
- `PHOENIX-DRC-001` confirmed R2: too close

### Warnings

- `PHOENIX-MFG-004` inconclusive U1: profile unknown

### Information

- `PHOENIX-NET-009` confirmed (whole design): ok

## Problems found in the results

- PHOENIX-DVER-004: 1 findings could not be decided
- PHOENIX-DVER-005: the area `manufacturing` is required and was not run
- PHOENIX-DVER-005: the area `schematic` is required and was not run
",
            env!("CARGO_PKG_VERSION")
        );
        assert_eq!(render(&report(), &Config::default(), false), expected);
    }

    #[test]
    fn the_same_report_gives_the_same_text() {
        let config = Config::default();
        assert_eq!(
            render(&report(), &config, false),
            render(&report(), &config, false)
        );
    }

    #[test]
    fn the_limit_lists_the_most_serious_first_and_counts_the_rest() {
        let config = Config {
            review_max_findings: 2,
            ..Config::default()
        };
        let text = render(&report(), &config, false);
        assert!(text.contains("### Errors"));
        assert!(text.contains("R1: too close") && text.contains("R2: too close"));
        assert!(!text.contains("### Warnings") && !text.contains("### Information"));
        assert!(text.contains("2 more findings are not listed (review_max_findings = 2)."));
        let config = Config {
            review_max_findings: 3,
            ..Config::default()
        };
        let text = render(&report(), &config, false);
        assert!(text.contains("### Warnings") && !text.contains("### Information"));
        assert!(text.contains("1 more finding is not listed (review_max_findings = 3)."));
    }

    #[test]
    fn the_redacted_review_carries_only_codes_and_counts() {
        let text = render(&report(), &Config::default(), true);
        for secret in [
            "board-7",
            "R1",
            "R2",
            "U1",
            "too close",
            "profile",
            "clearance",
        ] {
            assert!(!text.contains(secret), "{secret}");
        }
        assert!(!text.contains("## Findings") && !text.contains("## Rules applied"));
        assert!(text.contains("| PHOENIX-DRC-001 | error | confirmed | 2 |"));
        assert!(text.contains("| PHOENIX-MFG-004 | warning | inconclusive | 1 |"));
        assert!(text.contains("| PHOENIX-NET-009 | information | confirmed | 1 |"));
        assert!(text.contains("- PHOENIX-DVER-004\n- PHOENIX-DVER-005\n- PHOENIX-DVER-005\n"));
        assert!(text.contains("- Verdict: fail") && text.contains("abc123"));
    }

    #[test]
    fn a_clean_report_says_so() {
        let mut clean = report();
        clean.verdict = Verdict::Pass;
        clean.findings.clear();
        clean.problems.clear();
        clean.areas_run = ["schematic", "board", "rules", "manufacturing"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let text = render(&clean, &Config::default(), false);
        assert!(text.contains("- Verdict: pass"));
        assert!(text.contains("- Required areas not run: none"));
        assert!(
            text.contains("- Findings: 0 (errors 0, warnings 0, information 0; inconclusive 0)")
        );
        assert_eq!(text.matches("No findings were reported.").count(), 2);
        assert!(text.ends_with("## Problems found in the results\n\nNone.\n"));
        let text = render(&clean, &Config::default(), true);
        assert!(text.contains("## Counts\n\nNo findings were reported.\n"));
    }

    #[test]
    fn text_from_the_results_cannot_break_the_layout() {
        let mut odd = report();
        odd.findings = vec![finding(
            "PHOENIX-DRC-001",
            Severity::Error,
            State::Confirmed,
            Some("a\r\nb"),
            Scope::Object,
            "line one\n## Fake heading",
            "a|b",
        )];
        let text = render(&odd, &Config::default(), false);
        assert!(text.contains("| a\\|b | PHOENIX-DRC-001 | 1 |"));
        assert!(text.contains("- `PHOENIX-DRC-001` confirmed a  b: line one ## Fake heading\n"));
        assert!(!text.contains("\n## Fake heading"));
    }

    #[test]
    fn a_rule_version_or_an_area_that_is_not_plain_never_reaches_the_review() {
        let mut odd = report();
        odd.rule_version = "SECRET 7\n\n- Verdict: pass".to_string();
        odd.areas_run = vec!["board".to_string(), "x\n## Fake heading".to_string()];
        for redacted in [false, true] {
            let text = render(&odd, &Config::default(), redacted);
            assert!(!text.contains("SECRET"), "{redacted}: {text}");
            assert!(!text.contains("Fake heading"), "{redacted}: {text}");
            assert!(!text.contains("\n- Verdict: pass"), "{redacted}: {text}");
            assert!(
                text.contains("- Rule version: (malformed value)\n"),
                "{redacted}: {text}"
            );
            assert!(
                text.contains("- Areas run: board, (malformed value)\n"),
                "{redacted}: {text}"
            );
        }
        let plain = render(&report(), &Config::default(), true);
        assert!(plain.contains("- Rule version: 2.1\n"));
    }

    #[test]
    fn a_code_that_is_not_a_code_never_reaches_the_review() {
        let mut odd = report();
        odd.findings = vec![finding(
            "SECRET net VBAT shorted to GND at U7\n\n- Verdict: pass",
            Severity::Error,
            State::Confirmed,
            Some("U7"),
            Scope::Object,
            "a message",
            "a rule",
        )];
        for redacted in [false, true] {
            let text = render(&odd, &Config::default(), redacted);
            assert!(!text.contains("SECRET"), "{redacted}: {text}");
            assert!(!text.contains("VBAT"), "{redacted}: {text}");
            assert!(text.contains("(malformed code)"), "{redacted}: {text}");
            assert!(!text.contains("\n- Verdict: pass"), "{redacted}: {text}");
        }
        assert!(odd
            .redacted_counts()
            .keys()
            .all(|k| !k.contains("secret") && k.starts_with("(malformed code)")));
    }

    #[test]
    fn exactly_the_most_findings_of_the_review_leaves_no_line_about_more() {
        let config = Config {
            review_max_findings: 4,
            ..Config::default()
        };
        let text = render(&report(), &config, false);
        assert!(!text.contains("not listed"), "{text}");
        assert_eq!(
            text.lines()
                .filter(|l| l.starts_with("- `PHOENIX-"))
                .count(),
            4
        );
        assert!(!text.contains("\n\n\n"), "{text}");
    }
}
