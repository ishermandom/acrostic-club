// Each word's morphology, from the labels in `data/word_relations.json`: how the word relates to
// other words. For example, AMASSED is only a past form of AMASS; while GLASSES, a plural of GLASS,
// also has a meaning of its own. `data/README.md` describes the file.

use std::collections::{BTreeSet, HashMap};

use anyhow::Context;
use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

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

// The kinds of inflected form.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InflectionKind {
    // A plural, such as BOOKS or MICE.
    Plural,
    // A past tense or past participle, such as BAKED or TAKEN.
    Past,
    // An -ING form, such as BAKING.
    #[serde(rename = "ing")]
    PresentParticiple,
    // A verb form in -S, such as BAKES in "she bakes".
    #[serde(rename = "verb_s")]
    ThirdPersonSingular,
    // A comparative, such as BIGGER.
    Comparative,
    // A superlative, such as BIGGEST.
    Superlative,
    // Any other form, such as a possessive.
    Other,
}

// One way that a word is an inflected form, as BAKED is the past form of BAKE. The file writes it
// as a pair, such as `["bake", "past"]`.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Inflection {
    pub base: String,
    pub kind: InflectionKind,
}

// One word's morphology, as the file records it: how the word is formed from other words, and
// whether an inflected form also stands as a word of its own.
#[derive(Debug, Deserialize)]
pub struct WordMorphology {
    // Every way that the word is an inflected form, as LEAVES is both a plural of LEAF and the verb
    // form of LEAVE. A word that isn't an inflected form has none.
    pub inflections: Vec<Inflection>,
    // How the word is used in its own right, if it's an inflected form, or `None` for a word that
    // isn't one, as TABLE isn't.
    pub use_in_own_right: Option<UseInOwnRight>,
    // The roots that the file lists for the word: simpler words that it's built from, such as NIGHT
    // and LIGHT for NIGHTLIGHT, or a closely related word, such as REGINALD for REGGIE. This list
    // may leave out some of the word's roots, so call `WordRelations::roots_of` to find them all.
    pub roots: Vec<String>,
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

    // Every root of `word`: `word` itself, the roots that its entry lists, the base words that it's
    // an inflected form of, and every root of each of those in turn. For example:
    //
    // - KNOWLEDGEABLE lists KNOWLEDGE, which lists KNOW, so all three are roots of KNOWLEDGEABLE.
    //   Counting the word itself lets KNOW share a root with the other two.
    // - BIKERS lists only BIKE, but it's the plural of BIKER, so that's a root of BIKERS too.
    pub fn roots_of(&self, word: &str) -> BTreeSet<String> {
        let mut roots = BTreeSet::new();
        let mut words_to_follow = vec![word];
        while let Some(root) = words_to_follow.pop() {
            // Some words list each other, such as SORCERER and SORCERY, so following each word only
            // once keeps the loop from running forever.
            if roots.insert(root.to_string())
                && let Some(morphology) = self.morphology(root)
            {
                words_to_follow.extend(morphology.roots.iter().map(String::as_str));
                let base_words = morphology.inflections.iter().map(|form| form.base.as_str());
                words_to_follow.extend(base_words);
            }
        }
        roots
    }

    // Every root of each word in `text`. For example, `"They've nightlights"` has the roots
    // `they've`, `they`, `have`, `nightlights`, `nightlight`, `night`, and `light`. A word that the
    // file leaves out is first reduced to plain words, as `café` is to `cafe`.
    pub fn roots_of_text(&self, text: &str) -> BTreeSet<String> {
        // Match how `data/word_relations.json` writes words: in lowercase, with straight
        // apostrophes.
        let text = text.to_lowercase().replace('’', "'");
        let mut roots = BTreeSet::new();
        for word in text.unicode_words() {
            if self.morphology(word).is_some() {
                roots.extend(self.roots_of(word));
            } else {
                for plain_word in plain_words_of(word) {
                    roots.extend(self.roots_of(&plain_word));
                }
            }
        }
        roots
    }
}

// The unaccented words, without apostrophes, that `text` holds: `cafe` for `café`, `pizzeria` for
// `pizzeria's`, and `rock`, `n`, and `roll` for `rock'n'roll`. `data/word_relations.json` may have
// entries for these when it has none for `text` itself.
pub fn plain_words_of(text: &str) -> Vec<String> {
    any_ascii::any_ascii(text.strip_suffix("'s").unwrap_or(text))
        .to_lowercase()
        .split(|character: char| !character.is_ascii_lowercase())
        .filter(|plain_word| !plain_word.is_empty())
        .map(str::to_string)
        .collect()
}
