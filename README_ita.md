<!-- =============================================================================
EH3D-DESIGN-VERIFIER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_VERIFIER_BANNER.svg" alt="EH3D-DESIGN-VERIFIER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DESIGN-VERIFIER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-VERIFIER: la verifica integrale di un progetto in un rapporto che separa i guasti confermati dai risultati non conclusivi. Codice iniziale.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-175-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** una libreria Rust e una riga di comando che raccolgono da un file JSON i risultati dei controlli di un progetto, verificano che ogni rilievo abbia un codice ben formato e nomini il suo oggetto, ed emettono un verdetto: fallito se un guasto è confermato, non conclusivo se qualcosa non ha potuto essere deciso o un'area richiesta non è stata eseguita, superato altrimenti. Il rapporto è canonico (gli stessi risultati danno lo stesso rapporto e lo stesso hash) e può essere stampato oscurato, con soli conteggi. Il documento di revisione (`review`, anche `--redacted`) scrive il verdetto, le regole applicate, i dati usati e i rilievi come testo da archiviare e firmare. Tutto è stato eseguito solo su dati prodotti dai propri test. Non esistono: i controlli veri e propri. Un rilievo con un codice mal formato, o su un oggetto che non nomina, non dà mai un superato: il verdetto resta allora non conclusivo (`faulty_findings_block_pass`). Raccoglie anche i rapporti JSON dello strumento per le schede in un file di risultati (`gather`), dice che cosa è cambiato tra due file di risultati (`compare`: rilievi nuovi, scomparsi e modificati, aree non più eseguite e verdetto) e scrive la revisione e il confronto nelle otto lingue della suite (`--lang`). I formati dei rapporti sono letti secondo il codice dello strumento per le schede e sono stati provati solo su file scritti dai test. `gather --history` indica la revisione controllata, presa da una cronologia di EH3D-DESIGN-HISTORY dopo averne verificato la catena, e `report --json` scrive il rapporto come JSON per un altro programma.

---

> **Stato di sicurezza funzionale e informatica:** questo repository è ai primi passi e non è un sistema di sicurezza funzionale. Nulla di quanto scritto qui sostituisce i limiti, gli interblocchi e l'arresto di emergenza della macchina e del suo controllore.

## 📋 In breve

| | |
|---|---|
| Versione | `0.1.1` |
| Maturità | Impalcatura |
| Test | 175 |
| Stack tecnologico | Rust, Python 3.10+ |
| Su hardware reale | Non ancora eseguito su hardware |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura del repository](#-struttura-del-repository) · [Progetti correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Controlli del repository | 🟡 | Il controllo del repository, quello delle immagini e i 68 test della base girano nella CI e passano. |
| Test | 🟡 | I 107 test del codice Rust e i 68 della base passano su un computer. Usano solo dati prodotti dai test stessi. Includono una simulazione a seme fisso di i controlli della suite, con guasti iniettati e ripristino. |
| Hardware reale | 🟠 | Non eseguito su nessuna macchina né scheda: nulla qui è stato provato su hardware. |
| Funzione pianificata | 🟠 | Scritto: la classificazione dei rilievi con codici stabili, l'identità dell'oggetto, la separazione di confermato e non conclusivo, il rapporto canonico, la modalità oscurata, il documento di revisione e il confronto delle misure con un profilo di produzione (`profile`). Non scritto: i controlli stessi. |
| Requisiti | 🟠 | Dei 34 requisiti, 26 sono implementati, 8 a livello di prototipo e 0 pianificati; nessuno è validato e tutto è stato eseguito solo su dati prodotti dai test. |

## 🎯 Panoramica

* **Cosa esiste:** una libreria e una riga di comando, senza finestra, che leggono i risultati dei controlli, emettono il verdetto (`report`, anche `--redacted`), scrivono il documento di revisione (`review`, anche `--redacted`) e stampano l'hash del rapporto canonico (`hash`). Aggiunge anche ai risultati gli esiti delle misure di un progetto rispetto a un profilo di produzione (`profile`): una violazione indica il limite, la sua fonte e il rimedio, e un limite che nessuno ha misurato è non conclusivo. `gather --history` indica la revisione controllata, presa da una cronologia di EH3D-DESIGN-HISTORY dopo averne verificato la catena, e `report --json` scrive il rapporto come JSON per un altro programma. **Pianificato:** i controlli, la lettura delle misure da un progetto e un tipo di attività del server. `profile` può anche prendere le misure dal rapporto statistico di EH3D-PHOENIX-PCB (`stats --json`).

## 🧩 Ruolo in EH3D

EH3D-DESIGN-VERIFIER fa parte della famiglia PHOENIX della EH3D Fabrication Suite. Cosa farà, cosa non farà ancora, i suoi requisiti e le sue relazioni con altri repository sono scritti nella cartella `docs/`.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-DESIGN-VERIFIER: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>

Come si incastrano le parti di questo repository: chi lo usa, che cosa contiene e da che cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata rispetto al codice.

## 🚀 Avvio rapido

Servono Python 3.10 o successivo per i controlli e una toolchain Rust per il codice. Il repository EH3D-COMMON deve essere clonato accanto a questo: i crate condivisi vengono presi da lì tramite percorso.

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

## 🧪 Test

Il codice ha 107 test (`cargo test`) e la base ne ha 68 (`python -I -m unittest discover -s tools -p "test_*.py"`); tutti passano su un computer. La CI esegue il controllo del repository, quello delle immagini, i test della base e, per il codice Rust, il controllo del formato, clippy con gli avvisi trattati come errori e i test su Linux e Windows.

## 🏗️ Compilazione e rilascio

La versione sta nel file `VERSION` e in `eh3d.project.json`, e ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila la libreria e il programma `eh3d-design-verifier`; le versioni vengono pubblicate su GitHub.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-DESIGN-VERIFIER" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-DESIGN-VERIFIER/
├── docs/
│   ├── architecture.json structure.json         i dati delle due immagini
│   ├── SCOPE.md REQUIREMENTS.md                 l'ambito e il registro dei requisiti con il test di ciascuno
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relazioni con altri repository e modello delle minacce
│   ├── DECISIONS.md STATUS.md                   decisioni applicabili qui e stato onesto
│   ├── NOT_YET.md RULES.md                      idee per dopo e regole per scrivere il codice
│   ├── SUITE_FLOW.md                            un progetto di esempio attraverso cinque programmi
│   └── adr/                                     i registri delle decisioni accettate
├── AGENTS.md                                    regole per chi modifica il repository
├── src/                                         la libreria e la riga di comando
├── tests/                                       test, tra cui requisiti e flusso
├── config/                                      il file di impostazioni di esempio, ogni chiave con il suo valore predefinito
├── Cargo.toml Cargo.lock deny.toml              pacchetto Rust e politica delle dipendenze
├── rust-toolchain.toml                          la toolchain Rust fissata
├── tools/                                       il controllo del repository, i suoi test e gli strumenti delle immagini
├── images/                                      banner e le immagini di Architettura e Struttura del repository
├── .github/                                     workflow di CI e della dashboard, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── VERSION                                      la versione del repository
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* Codice iniziale: eseguito solo su dati dei propri test; non esegue alcun controllo da sé e non legge un progetto.

**Prossimi passi**

* Attendere che i contratti da cui dipende questo progetto siano accettati (vedi `docs/DEPENDENCIES.md`), poi scrivere la prima versione con test e sostituire le righe di stato con risultati reali.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): la mappa della suite, la sua architettura, le convenzioni e i controlli condivisi
* Relazioni pianificate, non ancora costruite (EH3D-PHOENIX-PCB, EH3D-COMMON, EH3D-MANUFACTURING-PROFILE, EH3D-THERMAL-LAB, EH3D-VALIDATION-LAB): vedi [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentazione

* [Le convenzioni della suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Registro delle modifiche](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Flusso tra i programmi](docs/SUITE_FLOW.md): un progetto di esempio attraverso cinque programmi della suite, passo per passo.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.

## 🤝 Contribuire e comunità

* Prima di una pull request esegui `python -I tools/ci_validate.py` e i test della base: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Segnala una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
