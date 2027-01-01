# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.1.2] - Checks that were not run are not an improvement

**Comparison:** an area that is no longer checked is not presented as a better design, and results of other rule versions are warned about.

**New:** `profile` reads the measurements from the statistics report of the board tool.

### Fixed

- A history with a state name written twice is refused instead of taking the last one.
- A report can no longer be gathered under an area of the suite that its format does not check.
- `compare` warns when the two results were made with different versions of the rules.
- A finding without an object prints as `(no object)`, an option is not taken as the value of another, and a results file without a design or a rule version is refused.
- The documents no longer say that there is no code, name the dependency on EH3D-COMMON and read correctly in three languages.
- A change of documents only runs the tests, because they read those documents.

### Fixed

- **A check that was not run again is not an improvement (changes what `compare` gives):** going from a failing design to one on which nothing ran said that the design did not get worse, with exit code 0. An area that is no longer run now makes the comparison worse (exit code 1), and a finding that may not have been looked for again is listed apart, not among the ones that are gone.

### Added

- A zizmor check of the GitHub workflows runs on every pull request and push that changes them; it is advice, only findings of high severity or above fail the run.

- **`profile` takes the measurements from the statistics report of the board tool:** the file of measurements can be the report of `stats --json` of EH3D-PHOENIX-PCB (`phoenix-stats/1`). The narrowest track, the smallest drill and the smallest pad without a drill (`track_mm`, `drill_mm`, `smd_pad_mm`) answer `min_` limits only, and the width, the height and the number of copper layers (`board_width_mm`, `board_height_mm`, `layers_count`) answer both; an empty figure is no measurement and a report with an error finding is refused.

## [0.1.1] - The flow between the five traceability programs

### Added

- **The review names the revision it checked:** `gather --history` takes it from a history of EH3D-DESIGN-HISTORY after checking its chain; the results, the report, its hash and the review document carry it.
- **`report --json`:** the report as JSON, for another program to read.
- **An example of the flow between the programs of the suite** (`docs/SUITE_FLOW.md`), with a test of the step of this program.

### Changed

- **The documents follow the flow between the programs:** the eight README files, the documents in `docs/` and the repository tree state what the repository does now, with the current numbers of tests and requirements.
- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.

## [0.1.0] - Gather the reports of the board tool, compare two results and read them in eight languages

### Added

- `gather` puts the JSON reports of the board tool (`phoenix-erc/1`, `phoenix-check/1` and `phoenix-connectivity/1`) into one results file: each report marks its area as run, an area can be chosen for a report, and a report with an unknown format or field, or one that says it passes while it holds a proven error, is refused. The formats are read from the code of the board tool; no report of a real run has been gathered.
- `compare` says what changed between two results files of the same design (new, gone and changed findings, areas no longer run and the verdict) and exits with 1 when the design got worse; `--redacted` leaves out the objects.
- `review` and `compare` write their words in the eight languages of the suite with `--lang` (en, es, de, fr, it, ja, zh, pt of Portugal); the messages, rule names and objects stay as the checks wrote them. The translations have not been reviewed by a native speaker.

### Fixed

- **`--help` and `-h` print the usage and end with 0 (fix).** They printed it on the error output as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

- The documents no longer say that the comparison with a manufacturing profile is not written.

## [0.0.9] - Shared command kit, one lint block and refreshed documents

### Changed

- Documentation: the At a glance table and the tests badge count the Rust tests together with the base tests, the stack names Rust, and the quick start, testing and build sections describe the Rust code (including that EH3D-COMMON must be cloned beside the repository)

- The project status says that the comparison with a manufacturing profile (`profile`) is written; only the checks themselves are not; The requirement row of the project status in the eight READMEs gives the numbers of the register of requirements (implemented, prototype and planned).

- The README now starts with the name and e-mail of the author.

- The third-party notices list every dependency of this version again.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The checked output and the bounded read of an input file come from the shared command kit:** `eh3d-cli-kit` of EH3D-COMMON holds what the command line carried as its own copy; the exit codes are the convention of the whole suite and do not change: 0 done, 1 a check that did not pass, 2 a wrong use or an input that cannot be used (`3` inconclusive stays as it is).

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.0.8] - Files are read with their size limit held, and a result that cannot be written is told, and the measurements of a design can be checked against a manufacturing profile

- **`profile` checks the measurements of a design against a manufacturing profile:** `profile <results.json> <profile.json> <measurements.json>` reads the JSON profile of EH3D-MANUFACTURING-PROFILE (the limits `min_<quantity>` and `max_<quantity>` with their bound, source and remedy) and the measurements of the design (quantity to number), adds to the results one confirmed error `PHOENIX-MPRO-006` for each measurement outside a limit, naming the limit, its source and the remedy, and one inconclusive warning `PHOENIX-DVER-008` for each limit that no measurement answers (so a design is never passed on limits that nobody looked at), and prints the report. The file is read as strictly as the profile tool reads it: a field that is not known, a key written twice, a bound or a measurement that is not a finite number, a name that is not `min_` or `max_`, and a file that is over the size limit are refused with exit code 2. New settings `profile_tolerance_percent` (0 by default, the limit is exact) and `profile_unmeasured_is_inconclusive` (on by default; off makes an unmeasured limit information).
- **16 more tests** of the Rust code for the above, among them a seeded campaign that agrees with the plain comparison of every bound, and the refusal of every file that would make the verdict meaningless. Written on a branch and run on one computer only (`cargo clippy -D warnings` and `cargo test`).

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **A result that cannot be written ends with the exit code 2:** an error writing the result (a full disk, a closed pipe) was ignored and the program ended with 0 and a JSON cut short; every write and the flush at the end are now checked.
- **3 more tests** of the Rust code, for the above.

## [0.0.7] - Files with a byte order mark and devices are handled safely

- **A finding that cannot be identified is no longer a pass:** a finding with a malformed code, or about an object it does not name, was listed as a problem while the verdict stayed `pass`, so a faulty check could be taken for a good design. The verdict is now `inconclusive` (a confirmed failure still wins). The new setting `faulty_findings_block_pass` (`true`) can turn it back. The hash of a report does not change.
- **1 more test** of the Rust code, for the above.
- **A results file or a settings file saved with a byte order mark is read:** an editor that adds the mark made the file unusable (the first settings key was unknown). Only one mark at the start is skipped, and the hash of the report is the same with or without it.
- **Only a regular file is read, and never more than the limit:** a device or a pipe reports no bytes and has no end, so the size limit did not apply to it. It is refused with exit code 2, and a file that grows while it is read is stopped at the limit.
- **A backslash in the name of a rule can no longer open a cell of the review table:** `a\|b` was written as `a\\|b`, which a reader takes as a bar between cells. The backslash is escaped first.
- **7 more tests** of the Rust code, for the above, including numbers in the settings that are not whole (`NaN`, `inf`, `1.5`, too large) and a file that is not UTF-8.

## [0.0.6] - A name read from a file can no longer forge a line of the output

- **A name read from a file can no longer forge a line of the output:** line breaks and control characters in the error messages (and Unicode line separators in the reports) are printed as spaces. What is compared, hashed and the exit codes do not change.
- **1 more test** of the Rust code, for the above.

## [0.0.5] - Reports cannot be forged from the results file, and many more tests

- **A text of the results file can no longer write lines of its own in `report`:** a line feed in the design, the rules, a code, an object or a message could add a false verdict or hash line. Control characters are printed as spaces, as `review` already did.
- **The simulated recovery removes every code the report calls malformed**, such as one in lower case.
- **7 more tests** of the Rust code: a seeded set judged by the plain rule of the verdict, a results file cut at every place, words that are not a severity or a state and the limit of the review.
- **More tests, for the shared tools of the base and for the report of the verifier:** `tools/test_shared_tools.py` adds 65 tests that run the lessons linter, the workflow check, the CHANGELOG check of a pull request and the banner check on small inputs made by the test itself (findings, baselines, exit codes and the shape of what they print). The Rust code gets 14 more: which codes are printed as they are and which as a fixed marker, a confirmed failure wins over an undecided finding and an undecided error is not a failure, information never fails, the areas are compared without the case, a change of the design, the rules or one finding changes the hash, ten thousand findings are judged and counted without a panic, the redacted counts never carry the text of a bad code, a text that is not a results file is an error, the most findings is read and one more is not, and the severity and the state are written in lower case.
- **The register of requirements names a test for each row:** `docs/REQUIREMENTS.md` has one row for each capability with an identifier (`DVER-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence (simulator, host-test or none), the test that shows it and its limits; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. `docs/SCOPE.md`, `docs/STATUS.md` and `docs/NOT_YET.md` are rewritten to the same shape and the eight READMEs link the five documents.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.0.4] - A threat model, a pinned report hash and a simulation that never removes a confirmed error

- **A test fixes the known value of the hash of a fixed report:** until now the tests compared two calculations of the same code, so an accidental change of the order of the fields or of the way the content is written would have changed every hash that was ever quoted without a test failing. The test writes the expected hash of a fixed case.

- **The threat model says what the code already does:** the rows of `docs/THREAT_MODEL.md` that have a mitigation in the code and a test for it are marked `partial` and name the tests and what is still not covered; the rows without either stay `planned`.

- **The recovery of the simulation never removes a confirmed error:** a finding that is an error and confirmed stays even when its code is malformed or it names no object, so the verdict of a design with such a finding stays `fail`; a test combines the two faults.
- **A version of the rules or an area that is not a plain name is never printed:** the review prints the fixed text `(malformed value)` instead of a rule version or an area run that is empty, longer than 64 characters or has anything but letters, digits, dots, dashes, underscores and plus signs.
- **A code that is not a code is never printed:** the redacted counts, the redacted review and the findings of the review print the fixed text `(malformed code)` instead of a finding code that does not have the form of a rule code, so text written there by a faulty check can neither leave the machine in the redacted outputs nor break the layout of the review. Tested with a code made of private text and line breaks.

- **Simulation mode:** add `src/simulation.rs`, a host twin of the checks of the suite: a seeded checker (the same seed gives the same results and the same hash), five injectable faults (a crashed area, an undecided finding, a malformed code, a finding without an object, a confirmed error) and a recovery that runs the area again and never hides a confirmed error. Nine deterministic tests cover them. The manifest now says `evidence: simulator`; nothing has run against the real checks.

## [0.0.3] - Review document and a report that keeps the areas run

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **Pilot of the shared validation workflow:** the CI also calls the reusable validation of the documentation hub next to its own validation job, so both can be compared on the same commit.
- **The CI is split in two workflows:** the validation of the repository (manifest, documentation, pictures, tools) stays in `ci.yml` and the Rust jobs move to `rust.yml`, which does not run for a change that only touches Markdown files or pictures, so a change of the documentation no longer builds the code on two systems, and they keep a cache of the build. The names of the jobs are the same.
- **The Rust toolchain is pinned:** `rust-toolchain.toml` fixes the version of Rust (the same one in every repository of the suite) with `rustfmt` and `clippy`, the workflows install that version and not `stable`, so a new release of Rust cannot turn the CI red by itself.
- **Review document:** add the `review` command (also `review --redacted`), which writes the report as text to file and sign: the verdict, the rule version, the hash of the report, the version of the tool, the areas that were run, required and missing, the rules applied with the number of findings of each, the findings by severity and the problems found in the results. The same report always gives the same text, text from the results cannot break its layout, and the redacted form carries only codes, severities, states and counts.
- **New setting:** `review_max_findings` (default 200) limits the findings listed one by one in the review; the rest are counted. `config/verifier.cfg` is the example settings file and a test requires it to equal the defaults of the code.
- **The report keeps the areas that were run**, in lower case and in order, so that the review can say which required areas are missing.

## [0.0.2] - First release: the library, the command line, the stable error codes and the tests

- **Brand:** Add the application icon and the logos of the program.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.

- Add the library: the results of the checks of a design as findings with a stable code, a severity, a state (confirmed or inconclusive) and the identity of the object, the report with a verdict, and the canonical order and hash of the report.
- Report, with stable codes `PHOENIX-DVER-001`, `-002`, `-004` and `-005`: a code that is not `PHOENIX-<AREA>-<NNN>`, a finding without an object, findings that could not be decided and a required area that was not run.
- Add the command line (`report`, `report --redacted`, `hash`) and a settings file; exit code 3 means inconclusive. Run format, lints and tests of the Rust code on Linux and Windows in the CI.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.

## [0.0.1] - The base of the repository

- **The base that every repository of the suite has:** the manifest, the README files in eight languages, this changelog, the CI workflow, the issue and pull-request templates, and the shared checks of EH3D-DOCS (the repository check and the drawers of the two README pictures).
- **A planned project, described honestly:** the scope, the requirements (all planned), the relations with other repositories, the threat model, the decisions that apply and the rules for writing code are in `docs/`; there is no code yet.
