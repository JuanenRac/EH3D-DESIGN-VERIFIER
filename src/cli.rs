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

use crate::config::Config;
use crate::error::VerifyError;
use crate::report::{Report, Results, Verdict};
use crate::review::{self, one_line};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

const USAGE: &str = "\
eh3d-design-verifier [--config FILE] <command>

  report [--redacted] <results.json>       gather the results of the checks into one report and give the verdict
                                           (--redacted prints only counts by code, severity and state, no names)
  review [--redacted] <results.json>       write the review document: the verdict, the rules applied, the data used and the findings
                                           (--redacted leaves out the design, the objects, the messages and the rule names)
  profile <results.json> <profile.json> <measurements.json>
                                           add to the results the findings of the measurements of the design against a manufacturing profile
                                           (a violation names the limit, its source and the remedy; a limit nobody measured is inconclusive)
                                           and print the report
  hash <results.json>                     print the SHA-256 of the canonical report (the same results give the same hash)

Exit codes: 0 pass, 1 fail, 2 unusable input, 3 inconclusive.
";

fn read_text(path: &Path, limit: u64) -> Result<String, VerifyError> {
    let io = |source| VerifyError::Io {
        path: path.to_path_buf(),
        source,
    };
    let meta = fs::metadata(path).map_err(io)?;
    // a device or a pipe says it has no bytes and then never stops, so only a regular file is read
    if !meta.is_file() {
        return Err(io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "it is not a regular file",
        )));
    }
    if meta.len() > limit {
        return Err(VerifyError::TooLarge { what: "input file" });
    }
    // the limit holds also for a file that grows while it is read
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(limit.saturating_add(1)).read_to_end(&mut bytes))
        .map_err(io)?;
    if bytes.len() as u64 > limit {
        return Err(VerifyError::TooLarge { what: "input file" });
    }
    String::from_utf8(bytes).map_err(|_| {
        io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        ))
    })
}

/// Run the command line with the given arguments (without the program name). Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut checked = CheckedOut {
        inner: out,
        error: None,
    };
    let code = run_unchecked(args, &mut checked, err);
    match checked.finish() {
        Ok(()) => code,
        Err(error) => {
            let _ = writeln!(err, "error: the result could not be written: {error}");
            2
        }
    }
}

/// The output of the command line. It keeps the first error of a write and the flush at the end is checked, so a result cut short (a full disk, a
/// closed pipe) ends with the exit code 2 and is never taken for a whole one.
struct CheckedOut<'a> {
    inner: &'a mut dyn Write,
    error: Option<std::io::Error>,
}

impl CheckedOut<'_> {
    /// The first error of a write, or the error of the last flush.
    fn finish(mut self) -> std::io::Result<()> {
        match self.error.take() {
            Some(error) => Err(error),
            None => self.inner.flush(),
        }
    }

    fn keep<T>(&mut self, result: std::io::Result<T>) -> std::io::Result<T> {
        result.map_err(|error| {
            let kind = error.kind();
            self.error.get_or_insert(error);
            std::io::Error::from(kind)
        })
    }
}

impl Write for CheckedOut<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.error.is_some() {
            return Err(std::io::Error::other("an earlier write failed"));
        }
        let result = self.inner.write(buf);
        self.keep(result)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let result = self.inner.flush();
        self.keep(result)
    }
}

/// The command line itself; what it prints goes through [`CheckedOut`].
fn run_unchecked(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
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
            one_line(f.object.as_deref().unwrap_or("(design)")),
            one_line(&f.message)
        );
    }
    for p in &report.problems {
        let _ = writeln!(out, "{}: {}", p.code.as_str(), one_line(&p.message));
    }
    let _ = writeln!(out, "# hash {}", report.hash);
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
    let load = |path: &String| -> Result<Report, Option<VerifyError>> {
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
        ["review", "--redacted", _] => {
            let report = load(&args[2])?;
            let _ = write!(out, "{}", review::render(&report, &config, true));
            Ok(exit_code(report.verdict))
        }
        ["review", _] => {
            let report = load(&args[1])?;
            let _ = write!(out, "{}", review::render(&report, &config, false));
            Ok(exit_code(report.verdict))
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
        let mut out = CheckedOut {
            inner: &mut sink,
            error: None,
        };
        assert!(writeln!(out, "first").is_err());
        assert!(writeln!(out, "second").is_err());
        let error = out.finish().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn the_flush_at_the_end_is_checked() {
        let mut sink = FailsOnFlush(Vec::new());
        let mut out = CheckedOut {
            inner: &mut sink,
            error: None,
        };
        writeln!(out, "all of it").unwrap();
        assert!(out.finish().is_err());
        let mut fine = Vec::new();
        let mut out = CheckedOut {
            inner: &mut fine,
            error: None,
        };
        writeln!(out, "all of it").unwrap();
        out.finish().unwrap();
        assert_eq!(fine, b"all of it\n");
    }

    #[test]
    fn a_result_that_cannot_be_written_ends_with_the_exit_code_2() {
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
