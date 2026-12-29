<!-- =============================================================================
EH3D-DESIGN-VERIFIER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_VERIFIER_BANNER.svg" alt="EH3D-DESIGN-VERIFIER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DESIGN-VERIFIER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-VERIFIER: die integrale Prüfung eines Entwurfs in einem Bericht, der bestätigte Fehler von nicht entscheidbaren Ergebnissen trennt. Früher Code.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-175-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute tatsächlich läuft:** eine Rust-Bibliothek und eine Befehlszeile, die die Ergebnisse der Prüfungen eines Entwurfs aus einer JSON-Datei sammeln, prüfen, dass jeder Befund einen wohlgeformten Code hat und sein Objekt nennt, und ein Urteil fällen: fehlgeschlagen bei einem bestätigten Fehler, nicht entscheidbar, wenn etwas nicht entschieden werden konnte oder ein verlangter Bereich nicht lief, sonst bestanden. Der Bericht ist kanonisch (gleiche Ergebnisse ergeben denselben Bericht und denselben Hash) und kann geschwärzt, nur mit Zählungen, ausgegeben werden. Das Prüfdokument (`review`, auch `--redacted`) schreibt das Urteil, die angewandten Regeln, die verwendeten Daten und die Befunde als Text zum Ablegen und Unterschreiben. Alles lief nur mit Daten, die die eigenen Tests erzeugen. Es fehlen: die Prüfungen selbst. Ein Befund mit fehlerhaftem Code, oder über ein Objekt, das er nicht nennt, ergibt nie ein Bestanden: das Urteil ist dann nicht entscheidbar (`faulty_findings_block_pass`). Außerdem sammelt es die JSON-Berichte des Leiterplattenwerkzeugs in einer Ergebnisdatei (`gather`), sagt, was sich zwischen zwei Ergebnisdateien geändert hat (`compare`: neue, verschwundene und geänderte Befunde, nicht mehr ausgeführte Bereiche und das Urteil), und schreibt Prüfdokument und Vergleich in den acht Sprachen der Suite (`--lang`). Die Berichtsformate sind nach dem Code des Leiterplattenwerkzeugs gelesen und nur mit Dateien erprobt, die die Tests geschrieben haben. `gather --history` nennt die geprüfte Revision, entnommen einer Historie von EH3D-DESIGN-HISTORY nach Prüfung ihrer Kette, und `report --json` schreibt den Bericht als JSON für ein anderes Programm.

---

> **Stand von Sicherheit und IT-Sicherheit:** dieses Repository steht am Anfang und ist kein Sicherheitssystem (Safety). Nichts hier Geschriebenes ersetzt die Grenzen, Verriegelungen und den Not-Aus der Maschine und ihrer Steuerung.

## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.1.1` |
| Reifegrad | Gerüst |
| Tests | 175 |
| Technologie-Stack | Rust, Python 3.10+ |
| Auf echter Hardware | Noch nicht auf Hardware ausgeführt |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur des Repositorys](#-struktur-des-repositorys) · [Verwandte Projekte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Repository-Prüfungen | 🟡 | Die Repository-Prüfung, die Prüfung der Bilder und die 68 Tests der Basis laufen in der CI und bestehen. |
| Tests | 🟡 | Die 107 Tests des Rust-Codes und die 68 der Basis bestehen auf einem Rechner. Sie verwenden nur Daten, die die Tests selbst erzeugen. Dazu gehört eine Simulation mit festem Seed für die Prüfungen der Suite, mit eingespeisten Fehlern und Wiederherstellung. |
| Echte Hardware | 🟠 | Auf keiner Maschine und keiner Platine ausgeführt: nichts hier wurde auf Hardware ausprobiert. |
| Geplante Funktion | 🟠 | Geschrieben: die Einordnung der Befunde mit stabilen Codes, die Identität des Objekts, die Trennung von bestätigt und nicht entscheidbar, der kanonische Bericht, der geschwärzte Modus, das Prüfdokument und der Vergleich von Messwerten mit einem Fertigungsprofil (`profile`). Nicht geschrieben: die Prüfungen selbst. |
| Anforderungen | 🟠 | Von den 34 Anforderungen sind 26 umgesetzt, 8 im Prototyp und 0 geplant; keine ist validiert, und alles lief bisher nur mit von den Tests erzeugten Daten. |

## 🎯 Überblick

* **Was es gibt:** eine Bibliothek und eine Befehlszeile ohne Fenster, die die Ergebnisse der Prüfungen lesen, das Urteil fällen (`report`, auch `--redacted`), das Prüfdokument schreiben (`review`, auch `--redacted`) und den Hash des kanonischen Berichts ausgeben (`hash`). Es fügt den Ergebnissen auch die Befunde der Messwerte eines Entwurfs gegen ein Fertigungsprofil hinzu (`profile`): eine Verletzung nennt die Grenze, ihre Quelle und die Abhilfe, und eine Grenze, die niemand gemessen hat, ist nicht entscheidbar. `gather --history` nennt die geprüfte Revision, entnommen einer Historie von EH3D-DESIGN-HISTORY nach Prüfung ihrer Kette, und `report --json` schreibt den Bericht als JSON für ein anderes Programm. **Geplant:** die Prüfungen, das Lesen der Messwerte aus einem Entwurf und eine Art Serveraufgabe. `profile` kann die Messwerte auch aus dem Statistikbericht von EH3D-PHOENIX-PCB (`stats --json`) übernehmen.

## 🧩 Rolle in EH3D

EH3D-DESIGN-VERIFIER gehört zur PHOENIX-Familie der EH3D Fabrication Suite. Was es tun wird, was es noch nicht tun wird, seine Anforderungen und seine Beziehungen zu anderen Repositories stehen im Ordner `docs/`.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-DESIGN-VERIFIER: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>

Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🚀 Schnellstart

Für die Prüfungen brauchst du Python 3.10 oder neuer, für den Code eine Rust-Toolchain. Das Repository EH3D-COMMON muss neben diesem geklont sein: die gemeinsamen Crates werden von dort über den Pfad bezogen.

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

## 🧪 Tests

Der Code hat 107 Tests (`cargo test`), die Basis hat 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); alle bestehen auf einem Rechner. Die CI führt die Repository-Prüfung, die Prüfung der Bilder, die Tests der Basis und für den Rust-Code die Formatprüfung, clippy mit Warnungen als Fehlern und die Tests unter Linux und Windows aus.

## 🏗️ Build und Veröffentlichung

Die Version steht in der Datei `VERSION` und in `eh3d.project.json`, und jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` baut die Bibliothek und das Programm `eh3d-design-verifier`; Releases werden auf GitHub veröffentlicht.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-DESIGN-VERIFIER" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-DESIGN-VERIFIER/
├── docs/
│   ├── architecture.json structure.json         die Daten der beiden Bilder
│   ├── SCOPE.md REQUIREMENTS.md                 der Umfang und das Anforderungsregister mit dem Test jeder Anforderung
│   ├── DEPENDENCIES.md THREAT_MODEL.md          Beziehungen zu anderen Repositories und Bedrohungsmodell
│   ├── DECISIONS.md STATUS.md                   hier geltende Entscheidungen und ehrlicher Status
│   ├── NOT_YET.md RULES.md                      Ideen für später und Regeln zum Schreiben von Code
│   ├── SUITE_FLOW.md                            ein Beispielprojekt durch fünf Programme
│   └── adr/                                     die angenommenen Entscheidungsprotokolle
├── AGENTS.md                                    Regeln für alle, die das Repository ändern
├── src/                                         die Bibliothek und die Befehlszeile
├── tests/                                       Tests, auch für Anforderungen und Ablauf
├── config/                                      die Beispiel-Einstellungsdatei, jeder Schlüssel mit seinem Standardwert
├── Cargo.toml Cargo.lock deny.toml              Rust-Paket und Richtlinie der Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── tools/                                       die Repository-Prüfung, ihre Tests und die Bild-Werkzeuge
├── images/                                      Banner und die Bilder von Architektur und Repository-Struktur
├── .github/                                     CI- und Dashboard-Workflows, Vorlagen für Issues und Pull Requests
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── VERSION                                      die Version des Repositorys
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Früher Code: nur mit Daten der eigenen Tests ausgeführt; er führt selbst keine Prüfung aus und liest keinen Entwurf.

**Als Nächstes**

* Warten, bis die Verträge, von denen dieses Projekt abhängt, akzeptiert sind (siehe `docs/DEPENDENCIES.md`), dann die erste Version mit Tests schreiben und die Statuszeilen durch echte Ergebnisse ersetzen.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): die Karte der Suite, ihre Architektur, die Konventionen und die gemeinsamen Prüfungen
* Geplante Beziehungen, noch nicht gebaut (EH3D-PHOENIX-PCB, EH3D-COMMON, EH3D-MANUFACTURING-PROFILE, EH3D-THERMAL-LAB, EH3D-VALIDATION-LAB): siehe [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Dokumentation

* [Die Konventionen der Suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Änderungsprotokoll](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Ablauf zwischen den Programmen](docs/SUITE_FLOW.md): ein Beispielprojekt durch fünf Programme der Suite, Schritt für Schritt.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.

## 🤝 Mitwirken und Community

* Führe vor einem Pull Request `python -I tools/ci_validate.py` und die Tests der Basis aus: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Das README gibt es in acht Sprachen: Eine Textänderung wird in allen acht Dateien gemacht, und die beiden Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Melde eine Schwachstelle privat: [SECURITY.md](SECURITY.md). Fragen, Ideen und Meldungen: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
