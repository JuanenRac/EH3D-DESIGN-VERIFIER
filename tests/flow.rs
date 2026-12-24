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
