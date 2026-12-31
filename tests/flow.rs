// =============================================================================
// EH3D-DESIGN-VERIFIER - tests/flow.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The second step of the example of `docs/SUITE_FLOW.md`: the reports of the board tool gathered for the two revisions that `history.json` (written by
//! EH3D-DESIGN-HISTORY) names, and the reports that the explorer and the passport read.

use eh3d_design_verifier::cli::run;
use std::path::PathBuf;

fn data(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join("flow")
        .join(name)
        .to_str()
        .unwrap()
        .to_string()
}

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

fn expected(name: &str) -> String {
    std::fs::read_to_string(data(name)).unwrap()
}

#[test]
fn the_revisions_of_the_history_are_verified_and_reported() {
    let work = tempfile::tempdir().unwrap();
    for (revision, verdict) in [("r1", 1), ("r2", 0)] {
        let (code, results, err) = call(&[
            "gather",
            "--history",
            &data("history.json"),
            "--state",
            revision,
            "box",
            "example-rules-1",
            &data("report-schematic.json"),
            &data("report-board.json"),
            &data(&format!("report-rules-{revision}.json")),
            &format!("manufacturing={}", data("report-manufacturing.json")),
        ]);
        assert_eq!(code, 0, "{err}");
        assert_eq!(results, expected(&format!("results-{revision}.json")));
        let file = work.path().join("results.json");
        std::fs::write(&file, &results).unwrap();
        let file = file.to_str().unwrap();
        let (code, report, err) = call(&["report", "--json", file]);
        assert_eq!(code, verdict, "{err}");
        assert_eq!(report, expected(&format!("report-{revision}.json")));
        let (_, review, _) = call(&["review", "--lang", "es", file]);
        assert!(
            review.contains("Revisión del diseño evaluada: "),
            "{review}"
        );
    }
}

#[test]
fn a_history_that_was_edited_names_no_revision() {
    let work = tempfile::tempdir().unwrap();
    let edited = work.path().join("history.json");
    let text = expected("history.json").replace("added branch cad", "added branch pcb");
    std::fs::write(&edited, text).unwrap();
    let (edited, report) = (edited.to_str().unwrap(), data("report-board.json"));
    for history in [edited.to_string(), data("report-board.json")] {
        let (code, out, _) = call(&["gather", "--history", &history, "box", "r", &report]);
        assert_eq!((code, out.as_str()), (2, ""));
    }
    let good = data("history.json");
    let (code, _, err) = call(&[
        "gather",
        "--history",
        &good,
        "--state",
        "r9",
        "box",
        "r",
        &report,
    ]);
    assert_eq!(code, 2, "{err}");
    assert_eq!(call(&["gather", "--state", "r1", "box", "r", &report]).0, 2);
    assert_eq!(call(&["gather", "box", "r", &report, "--history"]).0, 2);
}

#[test]
fn a_comparison_with_an_area_that_was_not_run_again_is_worse_and_resolves_nothing_of_it() {
    let work = tempfile::tempdir().unwrap();
    let results = |name: &str, areas: &str, findings: &str| {
        let path = work.path().join(name);
        std::fs::write(
            &path,
            format!(
                r#"{{"design":"d","rule_version":"r","areas_run":[{areas}],"findings":[{findings}]}}"#
            ),
        )
        .unwrap();
        path.to_str().unwrap().to_string()
    };
    let short = r#"{"code":"PHOENIX-CHECK-005","severity":"error","state":"confirmed","object":"net-short","rule":"copper_clearance (phoenix-check/1)"}"#;
    let doubt = r#"{"code":"PHOENIX-CHECK-019","severity":"warning","state":"inconclusive","object":"U3","rule":"not_judged (phoenix-check/1)"}"#;
    let pin = r#"{"code":"PHOENIX-ERC-002","severity":"warning","state":"confirmed","object":"net-pin","rule":"single_pin_net (phoenix-erc/1)"}"#;

    // from a design with a proven error to one on which nothing ran
    let old = results("fail.json", r#""rules""#, short);
    let nothing = results("nothing.json", "", "");
    let (code, text, _) = call(&["compare", &old, &nothing]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("Findings no longer present: 0"), "{text}");
    assert!(
        text.contains("? PHOENIX-CHECK-005 error confirmed net-short"),
        "{text}"
    );

    // inconclusive before and after, with one area less
    let old = results("before.json", r#""rules","schematic""#, doubt);
    let new = results("after.json", r#""rules""#, doubt);
    let (code, text, _) = call(&["compare", &old, &new]);
    assert_eq!(code, 1, "{text}");

    // what belongs to an area that did run is gone; what belongs to the other one is not known
    let both = format!("{short},{pin}");
    let old = results("two.json", r#""rules","schematic""#, &both);
    let new = results("one.json", r#""rules""#, "");
    let (code, text, _) = call(&["compare", &old, &new]);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.contains("- PHOENIX-CHECK-005 error confirmed net-short"),
        "{text}"
    );
    assert!(
        text.contains("? PHOENIX-ERC-002 warning confirmed net-pin"),
        "{text}"
    );
}
