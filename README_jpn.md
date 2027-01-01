<!-- =============================================================================
EH3D-DESIGN-VERIFIER
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_DESIGN_VERIFIER_BANNER.svg" alt="EH3D-DESIGN-VERIFIER banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-DESIGN-VERIFIER

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | 🇯🇵 <b>日本語</b> | <a href="README_por.md">🇵🇹 Português</a></p>

### EH3D-DESIGN-VERIFIER：確定した失敗と判断できなかった結果を分けて示す、設計の総合検証レポート。初期のコードがあります。

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Markdown%20%2B%20Python-blue.svg" alt="Markdown and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-176-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.1-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**正直さの確認 - 今日実際に動くもの：** 設計の検査結果を JSON ファイルから集め、各所見が正しい形式のコードと対象を持つことを確認し、判定を出す Rust のライブラリとコマンドラインがあります。確定した失敗があれば不合格、判断できなかったものや必須の領域の未実行があれば判定不能、それ以外は合格です。レポートは正規化されており（同じ結果は同じレポートと同じハッシュになる）、件数だけの伏せ字モードでも出力できます。レビュー文書（`review`、`--redacted` も可）は、判定、適用した規則、使ったデータ、所見を、保管と署名のためのテキストとして書き出します。すべて自身のテストが作ったデータでしか動かしていません。存在しないもの：検査そのもの。 コードの形式が誤っている所見や、対象を示していない所見がある場合は合格にならず、判定は保留になります（`faulty_findings_block_pass`）。基板ツールの JSON レポートを 1 つの結果ファイルにまとめ（`gather`）、2 つの結果ファイルの違い（`compare`：新しい所見、なくなった所見、変わった所見、実行されなくなった領域、判定）を示し、レビュー文書と比較をスイートの 8 言語で書き出します（`--lang`）。レポート形式は基板ツールのコードに基づいて読み取っており、テストが書いたファイルでしか試していません。`gather --history` は、EH3D-DESIGN-HISTORY の履歴の連鎖を検査したうえで、検査した版を記録します。`report --json` はレポートを他のプログラム向けの JSON として出力します。

---

> **安全性とセキュリティの現状：** このリポジトリは最初の段階で、安全装置ではありません。ここに書かれたことが、機械とそのコントローラーの上限、インターロック、非常停止の代わりになることはありません。

## 📋 ひと目で

| | |
|---|---|
| バージョン | `0.1.1` |
| 成熟度 | 足場 |
| テスト | 176 |
| 技術スタック | Rust, Python 3.10+ |
| 実機での動作 | まだハードウェアでは実行していません |

**移動先：** [概要](#-概要) · [アーキテクチャ](#-アーキテクチャ) · [クイックスタート](#-クイックスタート) · [テスト](#-テスト) · [リポジトリの構成](#-リポジトリの構成) · [関連プロジェクト](#-関連プロジェクト)

## 🚦 プロジェクトの状況

各行はこのリポジトリの一部分で、信号は今日どこまで進んでいるかを示します。計画ではなく、リポジトリが示せるもの（テスト、ビルド、実行）に基づいて書かれています。

🟢 完了・検証済み · 🟡 動作する（既知の制限あり） · 🟠 一部のみ、または未検証 · 🔴 未実装または動作しない

| 領域 | 状態 | ここでの意味 |
|---|---|---|
| リポジトリ チェック | 🟡 | リポジトリ チェック、画像のチェック、基盤の 68 件のテストは CI で実行され、通っています。 |
| テスト | 🟡 | Rust コードの 111 件と基盤の 68 件のテストがコンピューター上で成功します。使うのはテスト自身が作ったデータだけです。固定シードによるスイートのチェックのシミュレーション（障害の注入と復旧を含む）も含まれます。 |
| 実機 | 🟠 | どの機械やボードでも実行していません。ここにあるものは、ハードウェア上で試していません。 |
| 計画中の機能 | 🟠 | 作成済み：安定したコードによる所見の分類、対象の識別、確定と判定不能の分離、正規化されたレポート、伏せ字モード、レビュー文書、測定値と製造プロファイルとの比較（`profile`）。未作成：検査そのもの。 |
| 要件 | 🟠 | 34 件の要件のうち、26 件は実装済み、8 件はプロトタイプ、0 件は計画段階です。検証済みのものはなく、すべてテストが作ったデータでしか動かしていません。 |

## 🎯 概要

* **あるもの：** ウィンドウのないライブラリとコマンドラインで、検査結果を読み、判定を出し（`report`、`--redacted` も可）、レビュー文書を書き出し（`review`、`--redacted` も可）、正規化されたレポートのハッシュを表示します（`hash`）。 設計の測定値を製造プロファイルと照らした結果も結果に追加します（`profile`）：違反は制限、その出典、対処を示し、誰も測っていない制限は判定不能になります。 `gather --history` は、EH3D-DESIGN-HISTORY の履歴の連鎖を検査したうえで、検査した版を記録します。`report --json` はレポートを他のプログラム向けの JSON として出力します。 **計画中：** 検査そのもの、設計から測定値を読み取ること、サーバーのタスクの一種。 `profile` は EH3D-PHOENIX-PCB の統計レポート（`stats --json`）から測定値を取り込むこともできます。

## 🧩 EH3D での役割

EH3D-DESIGN-VERIFIER は EH3D Fabrication Suite の PHOENIX ファミリーの一部です。何をするか、まだ何をしないか、要件、他のリポジトリとの関係は `docs/` フォルダーに書かれています。

## 🏛️ アーキテクチャ

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-DESIGN-VERIFIER のアーキテクチャ：誰が使い、何を持ち、何に依存するか" width="100%">
</p>

このリポジトリの各部分の関係：誰が使い、何を持ち、何に依存するか。図は `docs/architecture.json` から描かれ、コードと照合されます。

## 🚀 クイックスタート

チェックには Python 3.10 以降、コードには Rust ツールチェーンが必要です。リポジトリ EH3D-COMMON をこのリポジトリの隣にクローンしておく必要があります。共有クレートはそこからパスで取り込みます。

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

## 🧪 テスト

コードには 111 件のテスト（`cargo test`）、基盤には 68 件のテスト（`python -I -m unittest discover -s tools -p "test_*.py"`）があり、すべてコンピューター上で通っています。CI は、リポジトリ チェック、画像のチェック、基盤のテストに加え、Rust コードについては書式チェック、警告をエラーとする clippy、そしてテストを Linux と Windows で実行します。

## 🏗️ ビルドとリリース

バージョンは `VERSION` ファイルと `eh3d.project.json` にあり、各バージョンには [CHANGELOG.md](CHANGELOG.md) の項目があります。`cargo build --release` でライブラリと `eh3d-design-verifier` プログラムをビルドし、リリースは GitHub で公開されます。

## 📂 リポジトリの構成

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-DESIGN-VERIFIER のリポジトリ構成" width="100%">
</p>

<details>
<summary>ツリーのテキスト版</summary>

```text
EH3D-DESIGN-VERIFIER/
├── docs/
│   ├── architecture.json structure.json         2 つの図のデータ
│   ├── SCOPE.md REQUIREMENTS.md                 範囲と、要件一覧およびそれぞれのテスト
│   ├── DEPENDENCIES.md THREAT_MODEL.md          他のリポジトリとの関係と脅威モデル
│   ├── DECISIONS.md STATUS.md                   適用される決定事項と正直な状況
│   ├── NOT_YET.md RULES.md                      後回しにしたアイデアとコードの記述規則
│   ├── SUITE_FLOW.md                            5 つのプログラムを通る 1 つの例
│   └── adr/                                     承認された決定の記録
├── AGENTS.md                                    リポジトリを変更する人のための規則
├── src/                                         ライブラリとコマンドライン
├── tests/                                       テスト（要件とプログラム間の流れを含む）
├── config/                                      設定ファイルの例（各キーと既定値）
├── Cargo.toml Cargo.lock deny.toml              Rust パッケージと依存関係の方針
├── rust-toolchain.toml                          固定されたRustツールチェーン
├── tools/                                       リポジトリ チェック、そのテスト、画像のツール
├── images/                                      バナーとアーキテクチャ・リポジトリ構成の図
├── .github/                                     CI とダッシュボードのワークフロー、Issue と PR のテンプレート
├── eh3d.project.json                            マニフェスト：バージョン、役割、成熟度、ビルドコマンド
├── VERSION                                      リポジトリのバージョン
├── CHANGELOG.md                                 各バージョンの変更点
├── SECURITY.md SUPPORT.md                       脆弱性の報告方法と問い合わせ先
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   貢献方法、行動規範、ライセンス
```

</details>

## 🗺️ ロードマップと既知の制限

**現時点で分かっている制限**

* 初期のコード：自身のテストのデータでしか動かしていません。検査は自分では実行せず、設計も読みません。

**次のステップ**

* このプロジェクトが依存する契約が承認されるのを待ち（`docs/DEPENDENCIES.md` を参照）、その後テスト付きで最初のバージョンを書き、状態の行を実際の結果に置き換えます。

## 🌍 言語

README とテキストは、英語、スペイン語、フランス語、イタリア語、ドイツ語、中国語、日本語、ヨーロッパポルトガル語で提供されています。

## 🔗 関連プロジェクト

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS)：スイートの地図、アーキテクチャ、規約、共有チェック
* 計画中の関係（未構築）（EH3D-PHOENIX-PCB, EH3D-COMMON, EH3D-MANUFACTURING-PROFILE, EH3D-THERMAL-LAB, EH3D-VALIDATION-LAB）：[docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) を参照

## 📚 ドキュメント

* [スイートの規約](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [変更履歴](CHANGELOG.md)
* [スコープ](docs/SCOPE.md)： このプログラムの目的、行わないこと、決して判断しないこと。
* [要件](docs/REQUIREMENTS.md)： 機能の一覧、それぞれの状態、それを示すテスト。
* [状況](docs/STATUS.md)： 存在するもの、足りないもの、まだ未決のこと。
* [まだ対象外](docs/NOT_YET.md)： このバージョンに含めなかった良いアイデア。
* [プログラム間の流れ](docs/SUITE_FLOW.md)： 1 つの例のプロジェクトがスイートの 5 つのプログラムを順に通る流れ。
* [リポジトリ変更の規則](AGENTS.md)： リポジトリを変更する人のための規則。

## 🤝 コントリビュートとコミュニティ

* プル リクエストの前に `python -I tools/ci_validate.py` と基盤のテストを実行してください。すべて通る必要があります。[CONTRIBUTING.md](CONTRIBUTING.md) と[行動規範](CODE_OF_CONDUCT.md)を参照してください。
* README は 8 言語あります。文章を変更するときは 8 つのファイルすべてを変更し、2 つの図は `docs/architecture.json` と `docs/structure.json` から `tools/make_architecture.py` と `tools/make_structure.py` で描画します。
* 脆弱性は非公開で報告してください：[SECURITY.md](SECURITY.md)。質問、アイデア、報告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 ライセンス

ソフトウェア：GPL-3.0-or-later。[LICENSE](LICENSE) を参照。スイートのハードウェア設計には CERN OHL-S を使います。
