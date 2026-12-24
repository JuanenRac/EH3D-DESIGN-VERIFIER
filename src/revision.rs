// =============================================================================
// EH3D-DESIGN-VERIFIER - src/revision.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The revision of the design a results file is about, taken from a history file of EH3D-DESIGN-HISTORY.
//!
//! A history is `{"entries": [...], "states": {...}}`; each entry has its number, the hash of the one before and the SHA-256 of its own content. The chain is
//! checked before a revision is taken from it, so a history that was edited by hand names no revision. The format is read here; the program that writes it is
//! not run.

use crate::config::Config;
use crate::error::VerifyError;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    seq: u64,
    parent: String,
    kind: String,
    object: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    before: Option<String>,
    #[serde(default)]
    after: Option<String>,
    hash: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    #[serde(default)]
    entries: Vec<Entry>,
    #[serde(default)]
    states: BTreeMap<String, String>,
}

fn bad(message: impl Into<String>) -> VerifyError {
    VerifyError::BadInput(message.into())
}

/// The hash of the operation of the named state of a history, or of its last operation when no state is named.
pub fn revision_of(
    text: &str,
    state: Option<&str>,
    config: &Config,
) -> Result<String, VerifyError> {
    if text.len() as u64 > config.max_file_bytes {
        return Err(VerifyError::TooLarge {
            what: "history bytes",
        });
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if !text.trim_start().starts_with('{') {
        return Err(VerifyError::BadJson("a JSON object was expected".into()));
    }
    let history: History =
        serde_json::from_str(text).map_err(|e| VerifyError::BadJson(e.to_string()))?;
    let mut parent = String::new();
    for (index, e) in history.entries.iter().enumerate() {
        let number = index as u64 + 1;
        let content =
            serde_json::json!([e.seq, e.parent, e.kind, e.object, e.summary, e.before, e.after])
                .to_string();
        let hash: String = Sha256::digest(content.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if e.seq != number || e.parent != parent || e.hash != hash {
            return Err(bad(format!(
                "operation {number} of the history does not chain, so it names no revision"
            )));
        }
        parent = hash;
    }
    let Some(state) = state else {
        return history
            .entries
            .last()
            .map(|e| e.hash.clone())
            .ok_or_else(|| bad("the history has no operation"));
    };
    history
        .states
        .get(state)
        .filter(|hash| history.entries.iter().any(|e| &e.hash == *hash))
        .cloned()
        .ok_or_else(|| bad("the history has no operation for the state that was named"))
}
