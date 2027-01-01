// =============================================================================
// EH3D-DESIGN-VERIFIER - src/words.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words of the review document and of the comparison of results, in the eight languages of the suite (English, Spanish, German, French, Italian, Japanese,
//! Chinese and Portuguese of Portugal). The words that come from the checks (messages, rule names, object identities) are printed as they were given.

use eh3d_i18n::{fill, Lang, COUNT};

/// A text in the eight languages.
pub(crate) type Text = [&'static str; COUNT];

/// The text in `lang` with the values put in its places.
pub(crate) fn say(text: &Text, lang: Lang, values: &[&str]) -> String {
    fill(lang.pick(text), values)
}

pub(crate) const TITLE: Text = [
    "Design review",
    "Revisión del diseño",
    "Entwurfsprüfung",
    "Revue de conception",
    "Revisione del progetto",
    "設計レビュー",
    "设计评审",
    "Revisão do projeto",
];
pub(crate) const DESIGN: Text = [
    "Design: {0}",
    "Diseño: {0}",
    "Entwurf: {0}",
    "Conception : {0}",
    "Progetto: {0}",
    "設計: {0}",
    "设计：{0}",
    "Projeto: {0}",
];
pub(crate) const VERDICT: Text = [
    "Verdict: {0}",
    "Veredicto: {0}",
    "Urteil: {0}",
    "Verdict : {0}",
    "Verdetto: {0}",
    "判定: {0}",
    "结论：{0}",
    "Veredito: {0}",
];
pub(crate) const PASS: Text = [
    "pass",
    "apto",
    "bestanden",
    "conforme",
    "superato",
    "合格",
    "通过",
    "aprovado",
];
pub(crate) const FAIL: Text = [
    "fail",
    "no apto",
    "nicht bestanden",
    "non conforme",
    "non superato",
    "不合格",
    "未通过",
    "reprovado",
];
pub(crate) const INCONCLUSIVE: Text = [
    "inconclusive",
    "sin decidir",
    "nicht entscheidbar",
    "non concluant",
    "non conclusivo",
    "判定不能",
    "无法判定",
    "inconclusivo",
];
pub(crate) const RULE_VERSION: Text = [
    "Rule version: {0}",
    "Versión de las reglas: {0}",
    "Regelversion: {0}",
    "Version des règles : {0}",
    "Versione delle regole: {0}",
    "ルールの版: {0}",
    "规则版本：{0}",
    "Versão das regras: {0}",
];
pub(crate) const REVISION: Text = [
    "Revision of the design: {0}",
    "Revisión del diseño evaluada: {0}",
    "Stand des Entwurfs: {0}",
    "Version de la conception : {0}",
    "Versione del progetto: {0}",
    "設計のリビジョン: {0}",
    "设计版本：{0}",
    "Versão do projeto: {0}",
];
pub(crate) const HASH: Text = [
    "Report hash (SHA-256): {0}",
    "Huella del informe (SHA-256): {0}",
    "Prüfsumme des Berichts (SHA-256): {0}",
    "Empreinte du rapport (SHA-256) : {0}",
    "Impronta del rapporto (SHA-256): {0}",
    "レポートのハッシュ (SHA-256): {0}",
    "报告哈希 (SHA-256)：{0}",
    "Resumo do relatório (SHA-256): {0}",
];
pub(crate) const TOOL: Text = [
    "Tool: {0}",
    "Herramienta: {0}",
    "Werkzeug: {0}",
    "Outil : {0}",
    "Strumento: {0}",
    "ツール: {0}",
    "工具：{0}",
    "Ferramenta: {0}",
];
pub(crate) const DATA_USED: Text = [
    "Data used",
    "Datos usados",
    "Verwendete Daten",
    "Données utilisées",
    "Dati usati",
    "使用したデータ",
    "使用的数据",
    "Dados utilizados",
];
pub(crate) const AREAS_RUN: Text = [
    "Areas run: {0}",
    "Áreas ejecutadas: {0}",
    "Ausgeführte Bereiche: {0}",
    "Domaines exécutés : {0}",
    "Aree eseguite: {0}",
    "実行した領域: {0}",
    "已运行的领域：{0}",
    "Áreas executadas: {0}",
];
pub(crate) const AREAS_REQUIRED: Text = [
    "Areas required: {0}",
    "Áreas obligatorias: {0}",
    "Erforderliche Bereiche: {0}",
    "Domaines requis : {0}",
    "Aree richieste: {0}",
    "必須の領域: {0}",
    "必需的领域：{0}",
    "Áreas obrigatórias: {0}",
];
pub(crate) const AREAS_NOT_RUN: Text = [
    "Required areas not run: {0}",
    "Áreas obligatorias sin ejecutar: {0}",
    "Nicht ausgeführte erforderliche Bereiche: {0}",
    "Domaines requis non exécutés : {0}",
    "Aree richieste non eseguite: {0}",
    "実行していない必須の領域: {0}",
    "未运行的必需领域：{0}",
    "Áreas obrigatórias não executadas: {0}",
];
pub(crate) const NONE: Text = [
    "none", "ninguna", "keine", "aucun", "nessuna", "なし", "无", "nenhuma",
];
pub(crate) const FINDINGS_LINE: Text = [
    "Findings: {0} (errors {1}, warnings {2}, information {3}; inconclusive {4})",
    "Hallazgos: {0} (errores {1}, avisos {2}, información {3}; sin decidir {4})",
    "Befunde: {0} (Fehler {1}, Warnungen {2}, Hinweise {3}; nicht entscheidbar {4})",
    "Constats : {0} (erreurs {1}, avertissements {2}, informations {3} ; non concluants {4})",
    "Rilievi: {0} (errori {1}, avvisi {2}, informazioni {3}; non conclusivi {4})",
    "指摘: {0}（エラー {1}、警告 {2}、情報 {3}、判定不能 {4}）",
    "发现项：{0}（错误 {1}，警告 {2}，信息 {3}；无法判定 {4}）",
    "Constatações: {0} (erros {1}, avisos {2}, informação {3}; inconclusivas {4})",
];
pub(crate) const SETTING: Text = [
    "Setting fail_on_warning: {0}",
    "Ajuste fail_on_warning: {0}",
    "Einstellung fail_on_warning: {0}",
    "Réglage fail_on_warning : {0}",
    "Impostazione fail_on_warning: {0}",
    "設定 fail_on_warning: {0}",
    "设置 fail_on_warning：{0}",
    "Definição fail_on_warning: {0}",
];
pub(crate) const COUNTS: Text = [
    "Counts",
    "Recuentos",
    "Anzahlen",
    "Décomptes",
    "Conteggi",
    "件数",
    "计数",
    "Contagens",
];
pub(crate) const NO_FINDINGS: Text = [
    "No findings were reported.",
    "No se ha notificado ningún hallazgo.",
    "Es wurden keine Befunde gemeldet.",
    "Aucun constat n'a été signalé.",
    "Nessun rilievo segnalato.",
    "指摘は報告されていません。",
    "没有报告任何发现项。",
    "Não foi comunicada nenhuma constatação.",
];
pub(crate) const COL_CODE: Text = [
    "Code",
    "Código",
    "Code",
    "Code",
    "Codice",
    "コード",
    "代码",
    "Código",
];
pub(crate) const COL_SEVERITY: Text = [
    "Severity",
    "Gravedad",
    "Schweregrad",
    "Gravité",
    "Gravità",
    "重大度",
    "严重程度",
    "Gravidade",
];
pub(crate) const COL_STATE: Text = [
    "State", "Estado", "Status", "État", "Stato", "状態", "状态", "Estado",
];
pub(crate) const COL_FINDINGS: Text = [
    "Findings",
    "Hallazgos",
    "Befunde",
    "Constats",
    "Rilievi",
    "指摘数",
    "发现项数",
    "Constatações",
];
pub(crate) const COL_RULE: Text = [
    "Rule",
    "Regla",
    "Regel",
    "Règle",
    "Regola",
    "ルール",
    "规则",
    "Regra",
];
pub(crate) const RULES_APPLIED: Text = [
    "Rules applied",
    "Reglas aplicadas",
    "Angewandte Regeln",
    "Règles appliquées",
    "Regole applicate",
    "適用したルール",
    "应用的规则",
    "Regras aplicadas",
];
pub(crate) const NOT_STATED: Text = [
    "(not stated)",
    "(no indicada)",
    "(nicht angegeben)",
    "(non indiquée)",
    "(non indicata)",
    "（記載なし）",
    "（未注明）",
    "(não indicada)",
];
pub(crate) const ERRORS: Text = [
    "Errors",
    "Errores",
    "Fehler",
    "Erreurs",
    "Errori",
    "エラー",
    "错误",
    "Erros",
];
pub(crate) const WARNINGS: Text = [
    "Warnings",
    "Avisos",
    "Warnungen",
    "Avertissements",
    "Avvisi",
    "警告",
    "警告",
    "Avisos",
];
pub(crate) const INFORMATION: Text = [
    "Information",
    "Información",
    "Hinweise",
    "Informations",
    "Informazioni",
    "情報",
    "信息",
    "Informação",
];
pub(crate) const SEV_ERROR: Text = [
    "error",
    "error",
    "Fehler",
    "erreur",
    "errore",
    "エラー",
    "错误",
    "erro",
];
pub(crate) const SEV_WARNING: Text = [
    "warning",
    "aviso",
    "Warnung",
    "avertissement",
    "avviso",
    "警告",
    "警告",
    "aviso",
];
pub(crate) const SEV_INFO: Text = [
    "information",
    "información",
    "Hinweis",
    "information",
    "informazione",
    "情報",
    "信息",
    "informação",
];
pub(crate) const CONFIRMED: Text = [
    "confirmed",
    "confirmado",
    "bestätigt",
    "confirmé",
    "confermato",
    "確定",
    "已确认",
    "confirmado",
];
pub(crate) const WHOLE_DESIGN: Text = [
    "(whole design)",
    "(todo el diseño)",
    "(gesamter Entwurf)",
    "(toute la conception)",
    "(intero progetto)",
    "（設計全体）",
    "（整个设计）",
    "(todo o projeto)",
];
pub(crate) const RULES_DIFFER: Text = [
    "Warning: the two results were made with different versions of the rules; a finding that no longer shows may belong to a rule that is gone.",
    "Aviso: los dos resultados se hicieron con versiones distintas de las reglas; un hallazgo que ya no aparece puede ser de una regla que ya no existe.",
    "Warnung: die beiden Ergebnisse entstanden mit verschiedenen Fassungen der Regeln; ein Befund, der nicht mehr erscheint, kann zu einer entfallenen Regel gehören.",
    "Avertissement : les deux résultats ont été produits avec des versions différentes des règles ; un constat disparu peut venir d'une règle supprimée.",
    "Avviso: i due risultati sono stati prodotti con versioni diverse delle regole; un rilievo che non compare più può essere di una regola eliminata.",
    "警告: 2 つの結果は異なるバージョンのルールで作られています。表示されなくなった指摘は、廃止されたルールのものである可能性があります。",
    "警告：两个结果使用了不同版本的规则；不再出现的发现可能属于已被删除的规则。",
    "Aviso: os dois resultados foram feitos com versões diferentes das regras; uma constatação que já não aparece pode ser de uma regra que deixou de existir.",
];
pub(crate) const NO_OBJECT: Text = [
    "(no object)",
    "(sin objeto)",
    "(kein Objekt)",
    "(aucun objet)",
    "(nessun oggetto)",
    "（対象なし）",
    "（无对象）",
    "(sem objeto)",
];
pub(crate) const MORE_ONE: Text = [
    "1 more finding is not listed (review_max_findings = {0}).",
    "Hay 1 hallazgo más sin listar (review_max_findings = {0}).",
    "1 weiterer Befund ist nicht aufgeführt (review_max_findings = {0}).",
    "1 autre constat n'est pas listé (review_max_findings = {0}).",
    "1 altro rilievo non è elencato (review_max_findings = {0}).",
    "ほかに 1 件の指摘は表示していません (review_max_findings = {0})。",
    "另有 1 个发现项未列出 (review_max_findings = {0})。",
    "Há mais 1 constatação não listada (review_max_findings = {0}).",
];
pub(crate) const MORE_MANY: Text = [
    "{0} more findings are not listed (review_max_findings = {1}).",
    "Hay {0} hallazgos más sin listar (review_max_findings = {1}).",
    "{0} weitere Befunde sind nicht aufgeführt (review_max_findings = {1}).",
    "{0} autres constats ne sont pas listés (review_max_findings = {1}).",
    "Altri {0} rilievi non sono elencati (review_max_findings = {1}).",
    "ほかに {0} 件の指摘は表示していません (review_max_findings = {1})。",
    "另有 {0} 个发现项未列出 (review_max_findings = {1})。",
    "Há mais {0} constatações não listadas (review_max_findings = {1}).",
];
pub(crate) const PROBLEMS: Text = [
    "Problems found in the results",
    "Problemas encontrados en los resultados",
    "In den Ergebnissen gefundene Probleme",
    "Problèmes trouvés dans les résultats",
    "Problemi trovati nei risultati",
    "結果で見つかった問題",
    "结果中发现的问题",
    "Problemas encontrados nos resultados",
];
pub(crate) const NO_PROBLEMS: Text = [
    "None.",
    "Ninguno.",
    "Keine.",
    "Aucun.",
    "Nessuno.",
    "ありません。",
    "无。",
    "Nenhum.",
];
pub(crate) const DIFF_TITLE: Text = [
    "Changes between two sets of results",
    "Cambios entre dos conjuntos de resultados",
    "Änderungen zwischen zwei Ergebnissätzen",
    "Changements entre deux jeux de résultats",
    "Modifiche tra due insiemi di risultati",
    "2 つの結果の間の変更点",
    "两组结果之间的变化",
    "Alterações entre dois conjuntos de resultados",
];
pub(crate) const DIFF_VERDICT: Text = [
    "Verdict: {0} -> {1}",
    "Veredicto: {0} -> {1}",
    "Urteil: {0} -> {1}",
    "Verdict : {0} -> {1}",
    "Verdetto: {0} -> {1}",
    "判定: {0} -> {1}",
    "结论：{0} -> {1}",
    "Veredito: {0} -> {1}",
];
pub(crate) const DIFF_NEW: Text = [
    "New findings: {0}",
    "Hallazgos nuevos: {0}",
    "Neue Befunde: {0}",
    "Nouveaux constats : {0}",
    "Rilievi nuovi: {0}",
    "新しい指摘: {0}",
    "新增发现项：{0}",
    "Constatações novas: {0}",
];
pub(crate) const DIFF_GONE: Text = [
    "Findings no longer present: {0}",
    "Hallazgos que ya no están: {0}",
    "Nicht mehr vorhandene Befunde: {0}",
    "Constats disparus : {0}",
    "Rilievi non più presenti: {0}",
    "なくなった指摘: {0}",
    "已消失的发现项：{0}",
    "Constatações que já não existem: {0}",
];
pub(crate) const DIFF_UNCHECKED: Text = [
    "Findings that may not have been looked for again (an area was not run): {0}",
    "Hallazgos que quizá no se han vuelto a buscar (un área no se ha ejecutado): {0}",
    "Befunde, nach denen vielleicht nicht erneut gesucht wurde (ein Bereich wurde nicht ausgeführt): {0}",
    "Constats qui n'ont peut-être pas été recherchés à nouveau (un domaine n'a pas été exécuté) : {0}",
    "Rilievi che forse non sono stati cercati di nuovo (un'area non è stata eseguita): {0}",
    "再確認されていない可能性がある指摘（実行されなかった領域があります）: {0}",
    "可能没有再次检查的发现项（有领域未运行）：{0}",
    "Constatações que talvez não tenham sido procuradas de novo (uma área não foi executada): {0}",
];
pub(crate) const DIFF_CHANGED: Text = [
    "Findings that changed severity or state: {0}",
    "Hallazgos que cambiaron de gravedad o estado: {0}",
    "Befunde mit geändertem Schweregrad oder Status: {0}",
    "Constats dont la gravité ou l'état a changé : {0}",
    "Rilievi con gravità o stato cambiati: {0}",
    "重大度または状態が変わった指摘: {0}",
    "严重程度或状态改变的发现项：{0}",
    "Constatações que mudaram de gravidade ou estado: {0}",
];
pub(crate) const DIFF_LOST: Text = [
    "Areas no longer run: {0}",
    "Áreas que ya no se ejecutan: {0}",
    "Nicht mehr ausgeführte Bereiche: {0}",
    "Domaines qui ne sont plus exécutés : {0}",
    "Aree non più eseguite: {0}",
    "実行されなくなった領域: {0}",
    "不再运行的领域：{0}",
    "Áreas que deixaram de ser executadas: {0}",
];
pub(crate) const DIFF_WORSE: Text = [
    "The design got worse.",
    "El diseño ha empeorado.",
    "Der Entwurf hat sich verschlechtert.",
    "La conception s'est dégradée.",
    "Il progetto è peggiorato.",
    "設計は悪化しています。",
    "设计变差了。",
    "O projeto piorou.",
];
pub(crate) const DIFF_NOT_WORSE: Text = [
    "The design did not get worse.",
    "El diseño no ha empeorado.",
    "Der Entwurf hat sich nicht verschlechtert.",
    "La conception ne s'est pas dégradée.",
    "Il progetto non è peggiorato.",
    "設計は悪化していません。",
    "设计没有变差。",
    "O projeto não piorou.",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_has_its_eight_languages_with_the_same_places() {
        let all: &[Text] = &[
            TITLE,
            DESIGN,
            VERDICT,
            PASS,
            FAIL,
            INCONCLUSIVE,
            RULE_VERSION,
            REVISION,
            HASH,
            TOOL,
            DATA_USED,
            AREAS_RUN,
            AREAS_REQUIRED,
            AREAS_NOT_RUN,
            NONE,
            FINDINGS_LINE,
            SETTING,
            COUNTS,
            NO_FINDINGS,
            COL_CODE,
            COL_SEVERITY,
            COL_STATE,
            COL_FINDINGS,
            COL_RULE,
            RULES_APPLIED,
            NOT_STATED,
            ERRORS,
            WARNINGS,
            INFORMATION,
            SEV_ERROR,
            SEV_WARNING,
            SEV_INFO,
            CONFIRMED,
            WHOLE_DESIGN,
            NO_OBJECT,
            RULES_DIFFER,
            MORE_ONE,
            MORE_MANY,
            PROBLEMS,
            NO_PROBLEMS,
            DIFF_TITLE,
            DIFF_VERDICT,
            DIFF_NEW,
            DIFF_GONE,
            DIFF_UNCHECKED,
            DIFF_CHANGED,
            DIFF_LOST,
            DIFF_WORSE,
            DIFF_NOT_WORSE,
        ];
        assert_eq!(eh3d_i18n::check_table(all), Ok(()));
    }
}
