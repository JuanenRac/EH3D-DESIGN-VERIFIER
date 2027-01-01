// =============================================================================
// EH3D-DESIGN-VERIFIER - src/cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line. It is a thin layer: parsing the arguments and printing; the checks live in the other modules.
//!
//! Exit codes: 0 pass, 1 fail (a confirmed failure), 2 the input or the arguments are unusable, 3 inconclusive (nothing confirmed wrong, but something could not be
//! decided or a required area did not run).

use crate::compare;
use crate::config::Config;
use crate::error::VerifyError;
use crate::gather::{self, Source};
use crate::report::{Report, Results, Scope, Verdict};
use crate::review::{self, one_line};
use crate::revision;
use crate::words;
use eh3d_cli_kit::out::CheckedOut;
use eh3d_i18n::Lang;
use std::io::Write;
use std::path::Path;

const USAGE: &str = "\
eh3d-design-verifier [--config FILE] <command>

  report [--redacted] <results.json>       gather the results of the checks into one report and give the verdict
                                           (--redacted prints only counts by code, severity and state, no names)
  review [--redacted] [--lang CODE] <results.json>
                                           write the review document: the verdict, the rules applied, the data used and the findings
                                           (--redacted leaves out the design, the objects, the messages and the rule names)
                                           (--lang: en, es, de, fr, it, ja, zh or pt; English when it is not given)
  gather [--history FILE [--state NAME]] <design> <rule-version> [<area>=]<report.json>...
                                           gather the JSON reports of the board tool (phoenix-erc/1, phoenix-check/1, phoenix-connectivity/1) into one results file
                                           (the areas are schematic, rules and board; <area>= names another, such as manufacturing=dfm.json)
                                           (--history names the revision that was checked: the operation of the named state of a history of
                                           EH3D-DESIGN-HISTORY, or its last operation)
  compare [--redacted] [--lang CODE] <old.json> <new.json>
                                           the findings that are new, gone or changed between two results files, the areas no longer run and the verdict
                                           (exit 1 when the design got worse)
  profile <results.json> <profile.json> <measurements.json>
                                           add to the results the findings of the measurements of the design against a manufacturing profile
                                           (a violation names the limit, its source and the remedy; a limit nobody measured is inconclusive)
                                           and print the report
  report --json <results.json>             the report as JSON, for another program to read
  hash <results.json>                     print the SHA-256 of the canonical report (the same results give the same hash)

Exit codes: 0 pass, 1 fail, 2 unusable input, 3 inconclusive. `gather` exits 0 when it wrote the results, `compare` 0 when the design did not get worse and 1 when it did.
";

/// Reads an input file by the rule of the suite (`eh3d-cli-kit`): only a regular file, never more than the limit, UTF-8.
fn read_text(path: &Path, limit: u64) -> Result<String, VerifyError> {
    eh3d_cli_kit::text::read_text(path, limit).map_err(|error| {
        let io = |kind, message: &str| VerifyError::Io {
            path: path.to_path_buf(),
            source: std::io::Error::new(kind, message.to_string()),
        };
        match error.code {
            eh3d_safepath::SafeCode::TooLarge => VerifyError::TooLarge { what: "input file" },
            eh3d_safepath::SafeCode::NotRegularFile => {
                io(std::io::ErrorKind::InvalidInput, "it is not a regular file")
            }
            eh3d_safepath::SafeCode::NotUtf8 => io(
                std::io::ErrorKind::InvalidData,
                "stream did not contain valid UTF-8",
            ),
            _ => VerifyError::Io {
                path: path.to_path_buf(),
                source: std::io::Error::other(error.detail),
            },
        }
    })
}

/// Run the command line with the given arguments (without the program name). Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut checked = CheckedOut::new(out);
    let code = run_unchecked(args, &mut checked, err);
    match checked.finish() {
        Ok(()) => code,
        Err(error) => {
            let _ = writeln!(err, "error: the result could not be written: {error}");
            2
        }
    }
}

/// The command line itself; what it prints goes through [`CheckedOut`].
fn run_unchecked(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        let _ = out.write_all(USAGE.as_bytes());
        return 0;
    }
    match dispatch(args, out) {
        Ok(code) => code,
        Err(None) => {
            let _ = err.write_all(USAGE.as_bytes());
            2
        }
        Err(Some(error)) => {
            let _ = writeln!(err, "error: {}", one_line(&error.to_string()));
            2
        }
    }
}

fn exit_code(verdict: Verdict) -> i32 {
    match verdict {
        Verdict::Pass => 0,
        Verdict::Fail => 1,
        Verdict::Inconclusive => 3,
    }
}

fn print_report(out: &mut dyn Write, report: &Report) {
    let _ = writeln!(
        out,
        "design {} (rules {}): {:?}",
        one_line(&report.design),
        one_line(&report.rule_version),
        report.verdict
    );
    for f in &report.findings {
        let _ = writeln!(
            out,
            "{} {:?} {:?} {}: {}",
            one_line(&f.code),
            f.severity,
            f.state,
            one_line(f.object.as_deref().unwrap_or(match f.scope {
                Scope::Design => "(design)",
                Scope::Object => "(no object)",
            })),
            one_line(&f.message)
        );
    }
    for p in &report.problems {
        let _ = writeln!(out, "{}: {}", p.code.as_str(), one_line(&p.message));
    }
    let _ = writeln!(out, "# hash {}", report.hash);
}

/// The options `--redacted` and `--lang CODE` in any order before the files; what is left are the files.
fn options<'a>(args: &[&'a str]) -> Result<(bool, Lang, Vec<&'a str>), Option<VerifyError>> {
    let (mut redacted, mut lang, mut files) = (false, None, Vec::new());
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        match arg {
            "--redacted" if !redacted => redacted = true,
            "--lang" if lang.is_none() => {
                let code = rest.next().ok_or(None)?;
                let found = Lang::ALL.into_iter().find(|l| l.code() == *code);
                lang = Some(found.ok_or_else(|| {
                    Some(VerifyError::BadInput(format!(
                        "`{code}` is not a language of the suite: en, es, de, fr, it, ja, zh or pt"
                    )))
                })?);
            }
            _ if arg.starts_with("--") => return Err(None),
            _ => files.push(arg),
        }
    }
    Ok((redacted, lang.unwrap_or(Lang::En), files))
}

/// The value of an option, taken out of the arguments; the option without a value is a wrong use.
fn take<'a>(args: &mut Vec<&'a str>, name: &str) -> Result<Option<&'a str>, Option<VerifyError>> {
    let Some(at) = args.iter().position(|a| *a == name) else {
        return Ok(None);
    };
    // an option that follows is not the value: `--state --config` lacks it
    if at + 1 >= args.len() || args[at + 1].starts_with("--") {
        return Err(None);
    }
    let value = args.remove(at + 1);
    args.remove(at);
    Ok(Some(value))
}

/// `area=path` chooses the area of a report; a path that only happens to hold `=` keeps it.
fn area_and_path(argument: &str) -> (Option<&str>, &str) {
    match argument.split_once('=') {
        Some((area, path)) if !area.is_empty() && area.bytes().all(|b| b.is_ascii_lowercase()) => {
            (Some(area), path)
        }
        _ => (None, argument),
    }
}

fn dispatch(args: &[String], out: &mut dyn Write) -> Result<i32, Option<VerifyError>> {
    let mut args = args.to_vec();
    let mut config = Config::default();
    if args.first().map(String::as_str) == Some("--config") {
        if args.len() < 3 {
            return Err(None);
        }
        config = Config::parse(&read_text(Path::new(&args[1]), 1024 * 1024).map_err(Some)?)
            .map_err(Some)?;
        args.drain(..2);
    }
    let load = |path: &str| -> Result<Report, Option<VerifyError>> {
        let text = read_text(Path::new(path), config.max_file_bytes).map_err(Some)?;
        let results = Results::from_json(&text, &config).map_err(Some)?;
        Ok(Report::build(&results, &config))
    };
    let rest: Vec<&str> = args.iter().map(String::as_str).collect();
    match rest.as_slice() {
        ["report", "--redacted", _] => {
            let report = load(&args[2])?;
            let _ = writeln!(out, "verdict: {:?}", report.verdict);
            for (key, count) in report.redacted_counts() {
                let _ = writeln!(out, "{key}: {count}");
            }
            for p in &report.problems {
                let _ = writeln!(out, "{}", p.code.as_str());
            }
            let _ = writeln!(out, "# hash {}", report.hash);
            Ok(exit_code(report.verdict))
        }
        ["report", _] => {
            let report = load(&args[1])?;
            print_report(out, &report);
            Ok(exit_code(report.verdict))
        }
        ["profile", _, _, _] => {
            let text = read_text(Path::new(&args[1]), config.max_file_bytes).map_err(Some)?;
            let mut results = Results::from_json(&text, &config).map_err(Some)?;
            let profile = read_text(Path::new(&args[2]), config.max_file_bytes).map_err(Some)?;
            let measurements =
                read_text(Path::new(&args[3]), config.max_file_bytes).map_err(Some)?;
            let mut found =
                crate::profile::findings(&profile, &measurements, &config).map_err(Some)?;
            if results.findings.len().saturating_add(found.len()) > config.max_findings {
                return Err(Some(VerifyError::TooLarge { what: "findings" }));
            }
            results.findings.append(&mut found);
            let report = Report::build(&results, &config);
            print_report(out, &report);
            Ok(exit_code(report.verdict))
        }
        ["review", tail @ ..] => {
            let (redacted, lang, files) = options(tail)?;
            let [path] = files.as_slice() else {
                return Err(None);
            };
            let report = load(path)?;
            let text = review::render_in(&report, &config, redacted, lang);
            let _ = write!(out, "{text}");
            Ok(exit_code(report.verdict))
        }
        ["compare", tail @ ..] => {
            let (redacted, lang, files) = options(tail)?;
            let [old, new] = files.as_slice() else {
                return Err(None);
            };
            let (old, new) = (load(old)?, load(new)?);
            if old.design != new.design {
                return Err(Some(VerifyError::BadInput(
                    "the two results files are of different designs".into(),
                )));
            }
            let comparison = compare::compare(&old, &new, &config);
            let _ = write!(out, "{}", compare::render(&comparison, lang, redacted));
            if old.rule_version != new.rule_version {
                let _ = writeln!(out, "{}", words::say(&words::RULES_DIFFER, lang, &[]));
            }
            Ok(i32::from(comparison.worse))
        }
        ["report", "--json", _] => {
            let report = load(&args[2])?;
            let text = serde_json::to_string_pretty(&report)
                .map_err(|e| Some(VerifyError::BadJson(e.to_string())))?;
            let _ = writeln!(out, "{text}");
            Ok(exit_code(report.verdict))
        }
        ["gather", tail @ ..] => {
            let mut tail = tail.to_vec();
            let history = take(&mut tail, "--history")?;
            let state = take(&mut tail, "--state")?;
            if state.is_some() && history.is_none() {
                return Err(None);
            }
            let [design, version, first, others @ ..] = tail.as_slice() else {
                return Err(None);
            };
            let mut read = Vec::new();
            for argument in std::iter::once(first).chain(others) {
                let (area, path) = area_and_path(argument);
                let text = read_text(Path::new(path), config.max_file_bytes).map_err(Some)?;
                read.push((area, text));
            }
            let sources: Vec<Source<'_>> = read
                .iter()
                .map(|(area, text)| Source { area: *area, text })
                .collect();
            let mut results = gather::gather(design, version, &sources, &config).map_err(Some)?;
            if let Some(path) = history {
                let text = read_text(Path::new(path), config.max_file_bytes).map_err(Some)?;
                results.revision =
                    Some(revision::revision_of(&text, state, &config).map_err(Some)?);
            }
            let text = serde_json::to_string_pretty(&results)
                .map_err(|e| Some(VerifyError::BadJson(e.to_string())))?;
            let _ = writeln!(out, "{text}");
            Ok(0)
        }
        ["hash", _] => {
            let report = load(&args[1])?;
            let _ = writeln!(out, "{}", report.hash);
            Ok(0)
        }
        _ => Err(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn call(list: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    const ALL: &str = r#""areas_run":["schematic","board","rules","manufacturing"]"#;

    fn file(dir: &Path, name: &str, body: String) -> String {
        let path = dir.join(name);
        fs::write(&path, body).unwrap();
        path.to_str().unwrap().to_string()
    }

    #[test]
    fn the_exit_code_follows_the_verdict() {
        let work = tempfile::tempdir().unwrap();
        let pass = file(
            work.path(),
            "pass.json",
            format!(r#"{{"design":"d","rule_version":"r",{ALL}}}"#),
        );
        let fail = file(
            work.path(),
            "fail.json",
            format!(
                r#"{{"design":"d","rule_version":"r",{ALL},"findings":[{{"code":"PHOENIX-DRC-001","severity":"error","state":"confirmed","object":"secret-net","message":"short"}}]}}"#
            ),
        );
        let unsure = file(
            work.path(),
            "unsure.json",
            r#"{"design":"d","rule_version":"r","areas_run":["board"]}"#.to_string(),
        );
        assert_eq!(call(&["report", &pass]).0, 0);
        let (code, text, _) = call(&["report", &fail]);
        assert_eq!(code, 1);
        assert!(text.contains("PHOENIX-DRC-001") && text.contains("secret-net"));
        let (code, text, _) = call(&["report", &unsure]);
        assert_eq!(code, 3);
        assert!(text.contains("PHOENIX-DVER-005"), "{text}");
        let (code, text, _) = call(&["report", "--redacted", &fail]);
        assert_eq!(code, 1);
        assert!(
            !text.contains("secret-net") && !text.contains("short"),
            "{text}"
        );
        let (code, hash, _) = call(&["hash", &pass]);
        assert_eq!((code, hash.trim().len()), (0, 64));
    }

    #[test]
    fn a_comparison_of_two_versions_of_the_rules_says_so_and_an_option_is_no_value() {
        let work = tempfile::tempdir().unwrap();
        let of = |name: &str, rules: &str| {
            file(
                work.path(),
                name,
                format!(r#"{{"design":"d","rule_version":"{rules}",{ALL}}}"#),
            )
        };
        let (old, new) = (of("a.json", "r1"), of("b.json", "r2"));
        let (_, text, _) = call(&["compare", &old, &new]);
        assert!(text.contains("different versions of the rules"), "{text}");
        let (_, text, _) = call(&["compare", "--lang", "es", &old, &new]);
        assert!(text.contains("versiones distintas de las reglas"), "{text}");
        let (_, text, _) = call(&["compare", &old, &old]);
        assert!(!text.contains("versions of the rules"), "{text}");
        assert_eq!(
            call(&["gather", "--history", "--state", "r1", "d", "r", &old]).0,
            2
        );
        let empty = of("c.json", "");
        let (code, _, err) = call(&["report", &empty]);
        assert_eq!(code, 2, "{err}");
        assert!(err.contains("must be named"), "{err}");
    }

    #[test]
    fn the_review_writes_the_document_with_the_exit_code_of_the_verdict() {
        let work = tempfile::tempdir().unwrap();
        let fail = file(
            work.path(),
            "fail.json",
            format!(
                r#"{{"design":"d-1","rule_version":"r9",{ALL},"findings":[{{"code":"PHOENIX-DRC-001","severity":"error","state":"confirmed","object":"secret-net","message":"short","rule":"gap v3"}}]}}"#
            ),
        );
        let (code, text, _) = call(&["review", &fail]);
        assert_eq!(code, 1);
        assert!(text.starts_with("# Design review\n\n- Design: d-1\n- Verdict: fail\n"));
        assert!(text.contains("| gap v3 | PHOENIX-DRC-001 | 1 |"), "{text}");
        assert!(text.contains("- `PHOENIX-DRC-001` confirmed secret-net: short"));
        let (_, hash, _) = call(&["hash", &fail]);
        assert!(text.contains(&format!("- Report hash (SHA-256): {}", hash.trim())));
        let (code, text, _) = call(&["review", "--redacted", &fail]);
        assert_eq!(code, 1);
        for secret in ["d-1", "secret-net", "short", "gap v3"] {
            assert!(!text.contains(secret), "{secret}");
        }
        assert!(text.contains("| PHOENIX-DRC-001 | error | confirmed | 1 |"));
        let cfg = file(
            work.path(),
            "c.cfg",
            "review_max_findings = 1\n".to_string(),
        );
        assert_eq!(call(&["--config", &cfg, "review", &fail]).0, 1);
        assert_eq!(call(&["review"]).0, 2);
        assert_eq!(call(&["review", "--redacted"]).0, 2);
        assert_eq!(call(&["review", "no-such-file.json"]).0, 2);
    }

    #[test]
    fn the_review_is_written_in_the_language_asked_for() {
        let work = tempfile::tempdir().unwrap();
        let pass = file(
            work.path(),
            "pass.json",
            format!(r#"{{"design":"d","rule_version":"r",{ALL}}}"#),
        );
        let (code, text, _) = call(&["review", "--lang", "es", &pass]);
        assert_eq!(code, 0);
        assert!(text.starts_with("# Revisión del diseño\n"), "{text}");
        let (code, redacted, _) = call(&["review", "--redacted", "--lang", "pt", &pass]);
        assert_eq!(code, 0);
        assert!(redacted.contains("Veredito: aprovado"), "{redacted}");
        assert!(!redacted.contains("Projeto:"), "{redacted}");
        let (code, _, err) = call(&["review", "--lang", "xx", &pass]);
        assert_eq!(code, 2);
        assert!(err.contains("not a language"), "{err}");
        assert_eq!(call(&["review", "--lang"]).0, 2);
        assert_eq!(call(&["review", &pass, &pass]).0, 2);
    }

    #[test]
    fn gathered_reports_feed_report_and_compare() {
        let work = tempfile::tempdir().unwrap();
        let clean = file(
            work.path(),
            "check.json",
            r#"{"schema":"phoenix-check/1","passes":true,"confirmed":[],"inconclusive":[]}"#
                .to_string(),
        );
        let broken = file(
            work.path(),
            "bad.json",
            r#"{"schema":"phoenix-check/1","passes":false,"confirmed":[{"rank":5,"rule":"copper_clearance","code":"PHOENIX-CHECK-005","severity":"error","location":"net-x","detail":""}],"inconclusive":[]}"#
                .to_string(),
        );
        let gathered = |report: &str| {
            let manufacturing = format!("manufacturing={clean}");
            let (code, text, err) = call(&["gather", "d", "r", report, &manufacturing]);
            assert_eq!(code, 0, "{err}");
            text
        };
        let old = file(work.path(), "old.json", gathered(&clean));
        let new = file(work.path(), "new.json", gathered(&broken));
        assert_eq!(call(&["report", &new]).0, 1);
        let (code, text, _) = call(&["compare", &old, &new]);
        assert_eq!(code, 1, "{text}");
        assert!(
            text.contains("+ PHOENIX-CHECK-005 error confirmed net-x"),
            "{text}"
        );
        assert_eq!(call(&["compare", &new, &old]).0, 0);
        let other = file(
            work.path(),
            "other.json",
            r#"{"design":"e","rule_version":"r"}"#.to_string(),
        );
        assert_eq!(call(&["compare", &old, &other]).0, 2);
        assert_eq!(call(&["compare", &old]).0, 2);
        assert_eq!(call(&["gather", "d", "r"]).0, 2);
        assert_eq!(call(&["gather", "d", "r", "no-such-file.json"]).0, 2);
    }

    #[test]
    fn bad_input_and_bad_arguments_exit_2() {
        let work = tempfile::tempdir().unwrap();
        let broken = file(work.path(), "broken.json", "{".to_string());
        let (code, _, err) = call(&["report", &broken]);
        assert_eq!(code, 2);
        assert!(err.contains("cannot be read"));
        assert_eq!(call(&[]).0, 2);
        assert_eq!(call(&["report"]).0, 2);
        assert_eq!(call(&["report", "no-such-file.json"]).0, 2);
        assert_eq!(call(&["--config", "x"]).0, 2);
    }

    #[test]
    fn files_saved_with_a_byte_order_mark_are_read() {
        let work = tempfile::tempdir().unwrap();
        let results = file(
            work.path(),
            "marked.json",
            format!("\u{feff}{{\"design\":\"d\",\"rule_version\":\"r\",{ALL}}}"),
        );
        let cfg = file(
            work.path(),
            "c.cfg",
            "\u{feff}required_areas = board\n".to_string(),
        );
        assert_eq!(call(&["report", &results]).0, 0);
        assert_eq!(call(&["--config", &cfg, "hash", &results]).0, 0);
        let (_, plain, _) = call(&["hash", &results]);
        let unmarked = file(
            work.path(),
            "plain.json",
            format!("{{\"design\":\"d\",\"rule_version\":\"r\",{ALL}}}"),
        );
        assert_eq!(call(&["hash", &unmarked]).1, plain);
    }

    #[test]
    fn only_a_regular_file_is_read_so_the_limit_cannot_be_walked_around() {
        let work = tempfile::tempdir().unwrap();
        let folder = work.path().to_str().unwrap().to_string();
        let (code, _, err) = call(&["report", &folder]);
        assert_eq!(code, 2);
        assert!(err.contains("not a regular file"), "{err}");
        let (code, _, err) = call(&["--config", &folder, "report", &folder]);
        assert_eq!(
            (code, err.contains("not a regular file")),
            (2, true),
            "{err}"
        );
        // a device reports no bytes and never ends: it is refused before it is opened
        #[cfg(unix)]
        {
            let (code, _, err) = call(&["report", "/dev/zero"]);
            assert_eq!(code, 2);
            assert!(err.contains("not a regular file"), "{err}");
        }
    }

    #[test]
    fn a_file_that_is_not_utf8_is_unusable_input() {
        let work = tempfile::tempdir().unwrap();
        let path = work.path().join("latin.json");
        fs::write(&path, b"{\"design\":\"caf\xe9\"}").unwrap();
        let (code, _, err) = call(&["report", path.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert_eq!(err.lines().count(), 1, "{err}");
    }

    #[test]
    fn a_settings_file_changes_what_is_required() {
        let work = tempfile::tempdir().unwrap();
        let unsure = file(
            work.path(),
            "unsure.json",
            r#"{"design":"d","rule_version":"r","areas_run":["board"]}"#.to_string(),
        );
        let cfg = file(work.path(), "c.cfg", "required_areas = board\n".to_string());
        assert_eq!(call(&["--config", &cfg, "report", &unsure]).0, 0);
    }

    #[test]
    fn a_line_feed_in_the_results_cannot_write_a_line_of_its_own_in_the_report() {
        let work = tempfile::tempdir().unwrap();
        let odd = file(
            work.path(),
            "odd.json",
            format!(
                r#"{{"design":"d\n# hash 0000","rule_version":"r\nverdict: Pass",{ALL},"findings":[{{"code":"x\nPHOENIX-DRC-001","severity":"error","state":"confirmed","object":"o\nforged","message":"m\n# hash 1111"}}]}}"#
            ),
        );
        let (code, text, _) = call(&["report", &odd]);
        assert_eq!(code, 1);
        // the heading, the finding, the problem of the code and the hash
        assert_eq!(text.lines().count(), 4, "{text}");
        assert_eq!(
            text.lines().filter(|l| l.starts_with("# hash ")).count(),
            1,
            "{text}"
        );
        assert!(!text.lines().any(|l| l.starts_with("verdict:")), "{text}");
    }

    #[test]
    fn the_redacted_report_of_an_odd_file_prints_no_text_of_the_file() {
        let work = tempfile::tempdir().unwrap();
        let odd = file(
            work.path(),
            "odd.json",
            r#"{"design":"SECRET","rule_version":"SECRET","findings":[{"code":"SECRET","severity":"warning","state":"inconclusive","object":"SECRET","message":"SECRET","rule":"SECRET"}]}"#.to_string(),
        );
        let (code, text, _) = call(&["report", "--redacted", &odd]);
        assert_eq!(code, 3);
        assert!(!text.to_lowercase().contains("secret"), "{text}");
        assert!(text.starts_with("verdict: Inconclusive\n"), "{text}");
    }

    #[test]
    fn names_read_from_the_input_cannot_start_a_line_of_their_own() {
        let work = tempfile::tempdir().unwrap();
        let file = |name: &str, text: &str| {
            let path = work.path().join(name);
            std::fs::write(&path, text).unwrap();
            path.to_string_lossy().into_owned()
        };
        let call = |list: &[&str]| {
            let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run(&args, &mut out, &mut err);
            let out = String::from_utf8(out).unwrap();
            let err = String::from_utf8(err).unwrap();
            for c in out.chars().chain(err.chars()) {
                assert!(
                    c == '\n' || !(c.is_control() || c == '\u{2028}' || c == '\u{2029}'),
                    "{c:?} in {out}{err}"
                );
            }
            (code, out, err)
        };
        let unknown = file("unknown.json", r#"{"x\nforged\u2028":1}"#);
        let (code, _, err) = call(&["report", &unknown]);
        assert_eq!(code, 2, "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.contains("forged"), "{err}");
    }

    const PROFILE: &str = r#"{"name":"Board house","kind":"supplier","source":"price list",
        "limits":{"min_track_mm":{"value":0.15,"remedy":"widen the tracks"}}}"#;

    #[test]
    fn the_profile_command_adds_the_findings_and_gives_the_verdict() {
        let work = tempfile::tempdir().unwrap();
        let results = file(
            work.path(),
            "results.json",
            format!(r#"{{"design":"d","rule_version":"r",{ALL}}}"#),
        );
        let profile = file(work.path(), "profile.json", PROFILE.to_string());
        let inside = file(
            work.path(),
            "inside.json",
            r#"{"track_mm":0.2}"#.to_string(),
        );
        let outside = file(
            work.path(),
            "outside.json",
            r#"{"track_mm":0.1}"#.to_string(),
        );
        let nothing = file(work.path(), "nothing.json", "{}".to_string());
        assert_eq!(call(&["profile", &results, &profile, &inside]).0, 0);
        let (code, text, _) = call(&["profile", &results, &profile, &outside]);
        assert_eq!(code, 1, "{text}");
        assert!(text.contains("PHOENIX-MPRO-006"), "{text}");
        assert!(text.contains("remedy: widen the tracks"), "{text}");
        let (code, text, _) = call(&["profile", &results, &profile, &nothing]);
        assert_eq!(code, 3, "{text}");
        assert!(text.contains("PHOENIX-DVER-008"), "{text}");
    }

    #[test]
    fn the_profile_command_refuses_unusable_input_with_exit_code_2() {
        let work = tempfile::tempdir().unwrap();
        let results = file(
            work.path(),
            "results.json",
            format!(r#"{{"design":"d","rule_version":"r",{ALL}}}"#),
        );
        let profile = file(work.path(), "profile.json", PROFILE.to_string());
        let broken = file(work.path(), "broken.json", "{".to_string());
        let nan = file(work.path(), "nan.json", r#"{"track_mm":1e999}"#.to_string());
        assert_eq!(call(&["profile", &results, &broken, &nan]).0, 2);
        assert_eq!(call(&["profile", &results, &profile, &nan]).0, 2);
        assert_eq!(call(&["profile", &results, &profile, &broken]).0, 2);
        assert_eq!(call(&["profile", &results, &profile]).0, 2);
        assert_eq!(call(&["profile", &results, &profile, "no-such-file"]).0, 2);
    }

    #[test]
    fn the_profile_command_keeps_the_limit_on_the_number_of_findings() {
        let work = tempfile::tempdir().unwrap();
        let results = file(
            work.path(),
            "results.json",
            format!(r#"{{"design":"d","rule_version":"r",{ALL}}}"#),
        );
        let profile = file(work.path(), "profile.json", PROFILE.to_string());
        let outside = file(
            work.path(),
            "outside.json",
            r#"{"track_mm":0.1}"#.to_string(),
        );
        let cfg = file(work.path(), "c.cfg", "max_findings = 1\n".to_string());
        // the one finding of the profile fits, so the verdict is a failure and not a refusal
        assert_eq!(
            call(&["--config", &cfg, "profile", &results, &profile, &outside]).0,
            1
        );
        let two = r#"{"name":"n","kind":"machine","source":"s","limits":{"min_a_mm":{"value":1},"min_b_mm":{"value":1}}}"#;
        let two = file(work.path(), "two.json", two.to_string());
        let (code, _, err) = call(&["--config", &cfg, "profile", &results, &two, &outside]);
        assert_eq!(code, 2, "{err}");
        assert!(err.contains("limit exceeded"), "{err}");
    }
}

#[cfg(test)]
mod output_and_input_tests {
    use super::*;

    /// A writer whose writes fail, as a full disk or a closed pipe.
    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "closed",
            ))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A writer that takes every byte and fails only when it is flushed.
    struct FailsOnFlush(Vec<u8>);

    impl Write for FailsOnFlush {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("no room"))
        }
    }

    #[test]
    fn a_write_that_fails_is_kept_and_the_later_ones_fail_too() {
        let mut sink = Broken;
        let mut out = CheckedOut::new(&mut sink);
        assert!(writeln!(out, "first").is_err());
        assert!(writeln!(out, "second").is_err());
        let error = out.finish().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn the_flush_at_the_end_is_checked() {
        let mut sink = FailsOnFlush(Vec::new());
        let mut out = CheckedOut::new(&mut sink);
        writeln!(out, "all of it").unwrap();
        assert!(out.finish().is_err());
        let mut fine = Vec::new();
        let mut out = CheckedOut::new(&mut fine);
        writeln!(out, "all of it").unwrap();
        out.finish().unwrap();
        assert_eq!(fine, b"all of it\n");
    }

    #[test]
    fn a_result_that_cannot_be_written_ends_with_the_exit_code_2() {
        // --help and -h are not a wrong use: the usage goes to the normal output
        for flag in ["--help", "-h"] {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            assert_eq!(run(&[flag.to_string()], &mut out, &mut err), 0, "{flag}");
            assert!(!out.is_empty() && err.is_empty(), "{flag}");
        }
        // whatever the command prints, nothing of it can be written: the exit is never 0 or 1 with a result cut short
        let mut err = Vec::new();
        let code = run(
            &["--help".to_string()],
            &mut FailsOnFlush(Vec::new()),
            &mut err,
        );
        assert_eq!(code, 2);
    }
}
