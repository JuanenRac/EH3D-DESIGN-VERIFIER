// =============================================================================
// EH3D-DESIGN-VERIFIER - src/compare.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! What changed between two sets of results of the same design: the findings that are new, the ones that are gone, the ones whose severity or state changed,
//! the areas that are no longer run and the verdict.
//!
//! A finding is the same one when its code, its object and its scope are the same; its message and rule may change. "Worse" is decided conservatively: the
//! verdict moved towards a failure, there is a confirmed failure that was not there before, or an area is no longer run. With an area not run, a finding
//! that is missing is only said to be gone when the report that its rule names belongs to an area that did run; any other is listed as not looked for.

use crate::config::Config;
use crate::gather::FORMATS;
use crate::report::{printable_code, Finding, Report, Scope, Severity, State, Verdict};
use crate::review::{list, one_line, severity_word, state_word, verdict_word};
use crate::words::{self, say};
use eh3d_i18n::Lang;
use std::collections::BTreeMap;

/// A finding whose severity or state changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    /// The finding before.
    pub before: Finding,
    /// The finding after.
    pub after: Finding,
}

/// The comparison of two reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    /// The verdict before.
    pub before: Verdict,
    /// The verdict after.
    pub after: Verdict,
    /// Findings that only the second report has.
    pub new: Vec<Finding>,
    /// Findings that only the first report has.
    pub gone: Vec<Finding>,
    /// Findings that only the first report has and that may not have been looked for again: an area was not run.
    pub unchecked: Vec<Finding>,
    /// Findings whose severity or state changed.
    pub changed: Vec<Changed>,
    /// Areas that the first ran and the second did not.
    pub lost_areas: Vec<String>,
    /// Whether the design got worse.
    pub worse: bool,
}

type Key<'a> = (&'a str, Option<&'a str>, bool);

fn key(f: &Finding) -> Key<'_> {
    (&f.code, f.object.as_deref(), f.scope == Scope::Design)
}

fn rank(verdict: Verdict) -> u8 {
    match verdict {
        Verdict::Pass => 0,
        Verdict::Inconclusive => 1,
        Verdict::Fail => 2,
    }
}

fn is_failure(f: &Finding, config: &Config) -> bool {
    f.state == State::Confirmed
        && (f.severity == Severity::Error
            || (config.fail_on_warning && f.severity == Severity::Warning))
}

/// Whether the check that found `f` in `first` is known to have run in `second`: its rule names the format of the report it came from
/// (`rule (phoenix-erc/1)`), and the area of that format ran both times. An area chosen by hand in `gather` is not written in the finding.
fn ran_again(f: &Finding, first: &Report, second: &Report) -> bool {
    FORMATS.iter().any(|(schema, area)| {
        f.rule.ends_with(&format!("({schema})"))
            && first.areas_run.iter().any(|a| a == area)
            && second.areas_run.iter().any(|a| a == area)
    })
}

/// Compare two reports, `first` being the older one.
pub fn compare(first: &Report, second: &Report, config: &Config) -> Comparison {
    let mut groups: BTreeMap<Key<'_>, (Vec<&Finding>, Vec<&Finding>)> = BTreeMap::new();
    for f in &first.findings {
        groups.entry(key(f)).or_default().0.push(f);
    }
    for f in &second.findings {
        groups.entry(key(f)).or_default().1.push(f);
    }
    let (mut new, mut gone, mut changed) = (Vec::new(), Vec::new(), Vec::new());
    for (mut before, mut after) in groups.into_values() {
        // what is equal in severity and state is the same finding and is not listed
        before.retain(|old| {
            match after
                .iter()
                .position(|f| f.severity == old.severity && f.state == old.state)
            {
                Some(at) => {
                    after.remove(at);
                    false
                }
                None => true,
            }
        });
        let pairs = before.len().min(after.len());
        for (old, now) in before.drain(..pairs).zip(after.drain(..pairs)) {
            changed.push(Changed {
                before: old.clone(),
                after: now.clone(),
            });
        }
        gone.extend(before.into_iter().cloned());
        new.extend(after.into_iter().cloned());
    }
    let lost_areas: Vec<String> = first
        .areas_run
        .iter()
        .filter(|a| !second.areas_run.contains(a))
        .cloned()
        .collect();
    // with every area run again, what is missing is gone
    let (gone, unchecked): (Vec<Finding>, Vec<Finding>) = gone
        .into_iter()
        .partition(|f| lost_areas.is_empty() || ran_again(f, first, second));
    let worse = rank(second.verdict) > rank(first.verdict)
        || !lost_areas.is_empty()
        || new.iter().any(|f| is_failure(f, config))
        || changed
            .iter()
            .any(|c| is_failure(&c.after, config) && !is_failure(&c.before, config));
    Comparison {
        before: first.verdict,
        after: second.verdict,
        new,
        gone,
        unchecked,
        changed,
        lost_areas,
        worse,
    }
}

fn object(f: &Finding, lang: Lang) -> String {
    if f.scope == Scope::Design {
        return lang.pick(&words::WHOLE_DESIGN).to_string();
    }
    match f.object.as_deref().map(one_line) {
        Some(o) if !o.is_empty() => o,
        _ => lang.pick(&words::NO_OBJECT).to_string(),
    }
}

/// The comparison as text in `lang`. With `redacted` the objects are left out.
pub fn render(comparison: &Comparison, lang: Lang, redacted: bool) -> String {
    let line = |mark: char, f: &Finding| {
        let mut text = format!(
            "{mark} {} {} {}",
            printable_code(&f.code),
            severity_word(f.severity, lang),
            state_word(f.state, lang)
        );
        if !redacted {
            text.push(' ');
            text.push_str(&object(f, lang));
        }
        text
    };
    let mut out = vec![
        format!("# {}", lang.pick(&words::DIFF_TITLE)),
        say(
            &words::DIFF_VERDICT,
            lang,
            &[
                verdict_word(comparison.before, lang),
                verdict_word(comparison.after, lang),
            ],
        ),
    ];
    out.push(say(
        &words::DIFF_NEW,
        lang,
        &[&comparison.new.len().to_string()],
    ));
    out.extend(comparison.new.iter().map(|f| line('+', f)));
    out.push(say(
        &words::DIFF_GONE,
        lang,
        &[&comparison.gone.len().to_string()],
    ));
    out.extend(comparison.gone.iter().map(|f| line('-', f)));
    if !comparison.unchecked.is_empty() {
        out.push(say(
            &words::DIFF_UNCHECKED,
            lang,
            &[&comparison.unchecked.len().to_string()],
        ));
        out.extend(comparison.unchecked.iter().map(|f| line('?', f)));
    }
    out.push(say(
        &words::DIFF_CHANGED,
        lang,
        &[&comparison.changed.len().to_string()],
    ));
    out.extend(comparison.changed.iter().map(|c| {
        format!(
            "{} -> {} {}",
            line('~', &c.before),
            severity_word(c.after.severity, lang),
            state_word(c.after.state, lang)
        )
    }));
    // an area name comes from the results, so only a plain one is printed
    let areas: Vec<String> = comparison
        .lost_areas
        .iter()
        .map(|a| {
            if a.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                a.clone()
            } else {
                "?".to_string()
            }
        })
        .collect();
    out.push(say(&words::DIFF_LOST, lang, &[&list(&areas, lang)]));
    out.push(
        lang.pick(if comparison.worse {
            &words::DIFF_WORSE
        } else {
            &words::DIFF_NOT_WORSE
        })
        .to_string(),
    );
    let mut text = out.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Results;

    fn finding(code: &str, severity: Severity, object: &str) -> Finding {
        Finding {
            code: code.into(),
            severity,
            state: State::Confirmed,
            object: Some(object.into()),
            scope: Scope::Object,
            message: "secret".into(),
            rule: "r".into(),
        }
    }

    fn report(findings: Vec<Finding>, areas: &[&str]) -> Report {
        Report::build(
            &Results {
                design: "d".into(),
                rule_version: "r".into(),
                areas_run: areas.iter().map(|a| a.to_string()).collect(),
                findings,
                revision: None,
            },
            &Config::default(),
        )
    }

    const ALL: [&str; 4] = ["schematic", "board", "rules", "manufacturing"];

    #[test]
    fn new_gone_and_changed_findings_are_told_apart() {
        let kept = finding("PHOENIX-DRC-001", Severity::Warning, "a");
        let fixed = finding("PHOENIX-DRC-002", Severity::Error, "b");
        let raised = finding("PHOENIX-DRC-003", Severity::Warning, "c");
        let mut now_raised = raised.clone();
        now_raised.severity = Severity::Error;
        let added = finding("PHOENIX-DRC-004", Severity::Info, "d");
        let first = report(vec![kept.clone(), fixed.clone(), raised.clone()], &ALL);
        let second = report(vec![kept, now_raised.clone(), added.clone()], &ALL);
        let c = compare(&first, &second, &Config::default());
        assert_eq!(c.new, [added]);
        assert_eq!(c.gone, [fixed]);
        assert_eq!(c.changed.len(), 1);
        assert_eq!(c.changed[0].after, now_raised);
        assert!(
            c.worse,
            "a warning that became an error is a new confirmed failure"
        );
    }

    #[test]
    fn a_fixed_design_is_not_worse_and_a_lost_area_is() {
        let bad = report(vec![finding("PHOENIX-DRC-001", Severity::Error, "a")], &ALL);
        let clean = report(vec![], &ALL);
        assert!(!compare(&bad, &clean, &Config::default()).worse);
        assert!(!compare(&clean, &clean, &Config::default()).worse);
        let short = report(vec![], &ALL[..3]);
        let c = compare(&clean, &short, &Config::default());
        assert_eq!(c.lost_areas, ["manufacturing"]);
        assert!(c.worse);
    }

    #[test]
    fn the_text_is_written_in_every_language_and_the_redacted_one_holds_no_object() {
        let clean = report(vec![], &ALL);
        let bad = report(
            vec![finding("PHOENIX-DRC-001", Severity::Error, "secret-net")],
            &ALL,
        );
        let c = compare(&clean, &bad, &Config::default());
        let mut seen = std::collections::BTreeSet::new();
        for lang in Lang::ALL {
            let text = render(&c, lang, false);
            assert!(text.contains("PHOENIX-DRC-001") && text.contains("secret-net"));
            assert!(!render(&c, lang, true).contains("secret"));
            seen.insert(text);
        }
        assert_eq!(seen.len(), 8);
    }
}
