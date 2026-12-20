// Each word's morphology, from the labels in `data/word_relations.json`: how the word relates to
// other words. For example, AMASSED is only a past form of AMASS; while GLASSES, a plural of GLASS,
// also has a meaning of its own. `data/README.md` describes the file.

use std::collections::HashMap;

use anyhow::Context;
use serde::{Deserialize, Serialize};

use crate::{PACKAGE_PATH, read_path_to_string};

// How an inflected form is used as a word in its own right.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UseInOwnRight {
    // The word has no use of its own: it's only an inflected form, as AMASSED is.
    #[serde(rename = "none")]
    NoUse,
    // Dictionaries also list the word as an adjective or noun with its base word's meaning. For
    // example: TIRED.
    BaseMeaning,
    // The word also has a common meaning of its own. For example, GLASSES means eyeglasses.
    NewMeaning,
    // The word's only meaning of its own is as a name. For example, CARDINALS names baseball and
    // football teams.
    NameOnly,
}

// One word's morphology, as the file records it: how the word is formed from other words, and
// whether an inflected form also stands as a word of its own.
#[derive(Debug, Deserialize)]
pub struct WordMorphology {
    // How the word is used in its own right, if it's an inflected form, or `None` for a word that
    // isn't one, as TABLE isn't.
    pub use_in_own_right: Option<UseInOwnRight>,
}

// The morphology of every word in the file.
pub struct WordRelations {
    morphology_by_word: HashMap<String, WordMorphology>,
}

impl WordRelations {
    // Reads `data/word_relations.json`.
    pub async fn load() -> anyhow::Result<Self> {
        let path = PACKAGE_PATH.join("data/word_relations.json");
        let json = read_path_to_string(&path).await?;
        Self::parse(&json).with_context(|| format!("while parsing {path:?}"))
    }

    // Parses the file's JSON, an object mapping each word to its morphology. For example, the entry
    // for TIRED reads:
    //
    // ```json
    // "tired": {
    //   "inflections": [["tire", "past"]],
    //   "use_in_own_right": "base_meaning",
    //   "roots": ["tire"]
    // }
    // ```
    pub fn parse(json: &str) -> anyhow::Result<Self> {
        let morphology_by_word = serde_json::from_str(json)?;
        Ok(Self { morphology_by_word })
    }

    // The morphology of `word`, or `None` for a word that the file leaves out.
    pub fn morphology(&self, word: &str) -> Option<&WordMorphology> {
        self.morphology_by_word.get(word)
    }
}
