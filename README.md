<!-- =============================================================================
EH3D-DESIGN-VERIFIER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_VERIFIER_BANNER.svg" alt="EH3D-DESIGN-VERIFIER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DESIGN-VERIFIER

<p align="center">🇺🇸 <b>English</b> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-VERIFIER: the integral verification of a design in one report that keeps confirmed failures apart from inconclusive results. Early code.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-176-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Honesty check - what actually runs today:** a Rust library and a command line that gather the results of the checks of a design from a JSON file, check that every finding has a well-formed code and names its object, and give a verdict: fail when a failure is confirmed, inconclusive when something could not be decided or a required area did not run, pass otherwise. The report is canonical (the same results give the same report and the same hash) and can be printed redacted, with counts only. The review document (`review`, also `--redacted`) writes the verdict, the rules applied, the data used and the findings as text to file and sign. All of it has run only on data made by its own tests. What does not exist: the checks themselves. A finding with a malformed code, or about an object it does not name, never gives a pass: the verdict is then inconclusive (`faulty_findings_block_pass`). It also gathers the JSON reports of the board tool into one results file (`gather`), says what changed between two results files (`compare`: new, gone and changed findings, areas no longer run and the verdict) and writes the review and the comparison in the eight languages of the suite (`--lang`). The report formats are read from the code of the board tool and have only been tried on files written by the tests. `gather --history` names the revision that was checked, taken from a history of EH3D-DESIGN-HISTORY after checking its chain, and `report --json` writes the report as JSON for another program.

---

> **Safety and security status:** this repository is at its first steps and is not a safety system. Nothing written here replaces the limits, interlocks and emergency stop of the machine and its controller.

## 📋 At a glance

| | |
|---|---|
| Version | `0.1.1` |
| Maturity | Scaffolding |
| Tests | 176 |
| Stack | Rust, Python 3.10+ |
| On real hardware | Not run on hardware yet |

**Jump to:** [Overview](#-overview) · [Architecture](#-architecture) · [Quick start](#-quick-start) · [Testing](#-testing) · [Repository Structure](#-repository-structure) · [Related Projects](#-related-projects)

## 🚦 Project status

Each line is one part of this repository and the light says how far it is today. It is written from what the repository can show (tests, builds, runs), not from what is planned.

🟢 Done and verified · 🟡 Works, with known limits · 🟠 Partly done or not verified yet · 🔴 Not done or not working

| Area | State | What it means here |
|---|---|---|
| Repository checks | 🟡 | The repository check, the check of the pictures and the 68 tests of the base run in CI and pass. |
| Tests | 🟡 | 108 tests of the Rust code and the 68 of the base pass on a computer. They use only data made by the tests themselves. They include a seeded simulation of the checks of the suite with injected faults and recovery. |
| Real hardware | 🟠 | Not run on any machine or board: nothing here has been tried on hardware. |
| Planned function | 🟠 | Written: the classification of findings with stable codes, the identity of the object, the separation of confirmed from inconclusive, the canonical report, the redacted mode, the review document and the comparison of measurements with a manufacturing profile (`profile`). Not written: the checks themselves. |
| Requirements | 🟠 | Of the 34 requirements, 26 are implemented, 8 are at prototype and 0 are planned; none is validated, and everything has only run on data made by the tests. |

## 🎯 Overview

* **What exists:** a library and a command line, without a window, that read the results of the checks, give the verdict (`report`, also `--redacted`), write the review document (`review`, also `--redacted`) and print the hash of the canonical report (`hash`). It also adds to the results the findings of the measurements of a design against a manufacturing profile (`profile`): a violation names the limit, its source and the remedy, and a limit that nobody measured is inconclusive. `gather --history` names the revision that was checked, taken from a history of EH3D-DESIGN-HISTORY after checking its chain, and `report --json` writes the report as JSON for another program. **Planned:** the checks, reading the measurements from a design and a kind of server task. `profile` can also take the measurements from the statistics report of EH3D-PHOENIX-PCB (`stats --json`).

## 🧩 Role in EH3D

EH3D-DESIGN-VERIFIER is part of the PHOENIX family of the EH3D Fabrication Suite. What it will do, what it will not do yet, its requirements and its relations with other repositories are written in the `docs/` folder.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-DESIGN-VERIFIER architecture: who uses it, what it holds and what it depends on" width="100%">
</p>

How the parts of this repository fit together: who uses it, what it holds and what it depends on. The picture is drawn from `docs/architecture.json` and checked against the code.

## 🚀 Quick start

You need Python 3.10 or newer for the checks and a Rust toolchain for the code. The repository EH3D-COMMON must be cloned beside this one: the shared crates are taken from it by path.

```bash
cargo build --release
cargo test
cargo run -- report <results.json>
cargo run -- report --json <results.json>
cargo run -- gather --history <history.json> <design> <rule-version> <report.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Testing

The code has 108 tests (`cargo test`) and the base has 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); all pass on a computer. The CI runs the repository check, the check of the pictures, the tests of the base and, for the Rust code, the format check, clippy with warnings as errors and the tests on Linux and Windows.

## 🏗️ Build & Release

The version lives in the `VERSION` file and in `eh3d.project.json`, and each version has its entry in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` builds the library and the `eh3d-design-verifier` program; releases are published on GitHub.

## 📂 Repository Structure

<p align="center">
  <img src="images/repository-structure.svg" alt="Repository structure of EH3D-DESIGN-VERIFIER" width="100%">
</p>

<details>
<summary>Text version of the tree</summary>

```text
EH3D-DESIGN-VERIFIER/
├── docs/
│   ├── architecture.json structure.json         the data of the two pictures
│   ├── SCOPE.md REQUIREMENTS.md                 the scope, and the register of requirements with the test of each
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relations with other repositories and the threat model
│   ├── DECISIONS.md STATUS.md                   decisions that apply here and the honest status
│   ├── NOT_YET.md RULES.md                      ideas left for later and rules for writing code
│   ├── SUITE_FLOW.md                            one example project through five programs
│   └── adr/                                     the accepted decision records
├── AGENTS.md                                    rules for anyone who changes the repository
├── src/                                         the library and the command line
├── tests/                                       tests, among them requirements and the flow
├── config/                                      the example settings file, every key with its default
├── Cargo.toml Cargo.lock deny.toml              Rust package and policy of the dependencies
├── rust-toolchain.toml                          the pinned Rust toolchain
├── tools/                                       the repository check, its tests and the picture tools
├── images/                                      banner and the Architecture and Repository Structure pictures
├── .github/                                     CI and dashboard workflows, issue and pull-request templates
├── eh3d.project.json                            manifest: version, role, maturity and build command
├── VERSION                                      the version of the repository
├── CHANGELOG.md                                 what changed in each version
├── SECURITY.md SUPPORT.md                       how to report a vulnerability and where to ask
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   how to contribute, the code of conduct and the licence
```

</details>

## 🗺️ Roadmap & Known limits

**Known limits today**

* Early code: it has only run on data made by its own tests; it runs no check itself and does not read a design.

**Next**

* Wait until the contracts this project depends on are accepted (see `docs/DEPENDENCIES.md`), then write the first version with tests and replace the status rows with real results.

## 🌍 Languages

README and texts exist in English, Spanish, French, Italian, German, Chinese, Japanese and European Portuguese.

## 🔗 Related Projects

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): the map of the suite, its architecture, the conventions and the shared checks
* Planned relations, not built yet (EH3D-PHOENIX-PCB, EH3D-COMMON, EH3D-MANUFACTURING-PROFILE, EH3D-THERMAL-LAB, EH3D-VALIDATION-LAB): see [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentation

* [The conventions of the suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Changelog](CHANGELOG.md)
* [Scope](docs/SCOPE.md): what the program is for, what it will not do and what it never decides.
* [Requirements](docs/REQUIREMENTS.md): the register of capabilities, the state of each and the test that shows it.
* [Status](docs/STATUS.md): what exists, what is missing and what is still open.
* [Not yet](docs/NOT_YET.md): good ideas that are left out of this version.
* [Flow between the programs](docs/SUITE_FLOW.md): one example project through five programs of the suite, step by step.
* [Rules for changing the repository](AGENTS.md): the rules for anyone who changes the repository.

## 🤝 Contributing & Community

* Before a pull request run `python -I tools/ci_validate.py` and the tests of the base: all must pass. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
* The README exists in eight languages: a change to the text is made in all eight files, and the two pictures are drawn from `docs/architecture.json` and `docs/structure.json` by `tools/make_architecture.py` and `tools/make_structure.py`.
* Report a vulnerability privately: [SECURITY.md](SECURITY.md). Questions, ideas and reports: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTHOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENSE

Software: GPL-3.0-or-later. See [LICENSE](LICENSE). Hardware designs of the suite use CERN OHL-S.
