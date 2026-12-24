// The entries of `data/lexicon.json` that stage 2 may choose as answers. Each clears the floors on
// familiarity and liveliness, and carries the metadata that the search needs, such as its ratings
// and whether it counts as an inflected form. Rules that depend on the puzzle, such as which
// letters its quote holds, apply in the search.

use std::collections::{BTreeMap, BTreeSet};

use acrostic_core::letter::{Letter, LetterSet};
use anyhow::Context;
use serde::Deserialize;

use crate::word_relations::{InflectionKind, UseInOwnRight, WordMorphology, WordRelations};
use crate::{PACKAGE_PATH, read_path_to_string};

// Every answer must be at least this lively. This rules out junk, awkward forms, offensive or grim
// words, and dull ones such as jargon and bland inflected forms.
const LIVELINESS_FLOOR: u8 = 3;

// Every answer must be at least this familiar. Erudite words that well-read solvers know, such as
// RHIZOME and PEDAGOGY, rate 3 or 4 in the lexicon, so the floor admits them.
const FAMILIARITY_FLOOR: u8 = 3;

// Every pop-culture name must score at least this on the formula `2 x familiarity + liveliness`.
// Niche names that few solvers know, such as PULISIC, rate as familiar as erudite words in the
// lexicon, but solvers find such names less satisfying. An obscure name therefore earns its place
// only by being fun to arrive at: a name rated 5 or higher for familiarity passes on the liveliness
// floor alone, a name rated 4 must rate 5 or higher for liveliness, and a name rated 3 must rate 7.
const POP_CULTURE_COMBINED_FLOOR: u8 = 13;

// For our purposes, the "clumsy" kinds of inflected form are -ING forms, verb forms in -S,
// comparatives, and superlatives. The New York Times' acrostics use these inflected forms
// sparingly, around an order of magnitude less often than they appear in the lexicon. For our
// generated puzzles, only allow especially lively words, such as BAMBOOZLING, that fall into this
// category.
const CLUMSY_FORM_LIVELINESS_FLOOR: u8 = 6;

// What kind of name an entry is, as the lexicon tags it.
#[derive(Deserialize)]
enum NameKnowledge {
    // A name known by following entertainment, sports, or the news, such as an actor, an athlete,
    // or a character.
    #[serde(rename = "pop_culture")]
    PopCulture,
    // A name that nearly every American picks up from school or everyday life, such as a place, a
    // brand, or a holiday.
    #[serde(rename = "general")]
    General,
    // Not a name.
    #[serde(rename = "none")]
    NotAName,
}

// What `data/lexicon.json` records about one entry: its ratings, and what kind of name it is, if
// any.
#[derive(Deserialize)]
struct EntryMetadata {
    // How many American adults know the entry, from 1 to 7.
    familiarity: u8,
    // How good an answer the entry makes, from 1 to 7.
    liveliness: u8,
    name_knowledge: NameKnowledge,
}

impl EntryMetadata {
    // Whether the entry clears the floors on familiarity and liveliness.
    fn clears_floors(&self) -> bool {
        let clears_familiarity_floor = match self.name_knowledge {
            NameKnowledge::PopCulture => {
                2 * self.familiarity + self.liveliness >= POP_CULTURE_COMBINED_FLOOR
            }
            // General-knowledge names, such as BOSTON, meet the same floor as entries that aren't
            // names.
            NameKnowledge::General | NameKnowledge::NotAName => {
                self.familiarity >= FAMILIARITY_FLOOR
            }
        };
        clears_familiarity_floor && self.liveliness >= LIVELINESS_FLOOR
    }

    // Whether the entry is a name of either kind.
    fn is_name(&self) -> bool {
        !matches!(self.name_knowledge, NameKnowledge::NotAName)
    }
}

// An entry that may be an answer in any puzzle it suits.
#[derive(Debug)]
pub struct LexiconEntry {
    // The entry in lowercase, as the lexicon spells it.
    pub spelling: String,
    pub letters: LetterSet,
    pub first_letter: Letter,
    // How many American adults know the entry, from 1 to 7.
    pub familiarity: u8,
    // How good an answer the entry makes, from 1 to 7.
    pub liveliness: u8,
    // Whether the entry counts as an inflected form, such as a plural or a past tense, rather than
    // a word in its own right.
    pub is_inflected: bool,
    // Whether the entry is a name, such as BEYONCE or BOSTON.
    pub is_name: bool,
    // Every root of the entry, counting the entry itself: NIGHTLIGHT has the roots NIGHT, LIGHT,
    // and NIGHTLIGHT.
    pub roots: BTreeSet<String>,
}

pub struct AnswerLexicon {
    // The entries in alphabetical order, which fixes the order the solver sees them in.
    entries: Vec<LexiconEntry>,
}

impl AnswerLexicon {
    // Reads `data/lexicon.json`, with `word_relations` to tell which entries are inflected forms
    // and which share a root.
    //
    // TODO: once the search also reads `data/phrases.json`, keep a phrase and a word that differ
    // only by a space, such as `drag on` and `dragon`, out of the same puzzle.
    pub async fn load(word_relations: &WordRelations) -> anyhow::Result<Self> {
        let path = PACKAGE_PATH.join("data/lexicon.json");
        let lexicon_json = read_path_to_string(&path).await?;
        Self::parse(&lexicon_json, word_relations)
            .with_context(|| format!("while parsing {path:?}"))
    }

    // Parses the lexicon's JSON, an object mapping each word to its metadata, as in
    // `{"rhythm": {"familiarity": 7, "liveliness": 5, "name_knowledge": "none"}}`. Keeps only the
    // entries that may serve as answers: plain lowercase words that clear the floors and aren't
    // stretched. Fails if any such word's morphology is missing, since a word's morphology tells
    // whether the word is an inflected form.
    pub fn parse(lexicon_json: &str, word_relations: &WordRelations) -> anyhow::Result<Self> {
        let metadata_by_word: BTreeMap<String, EntryMetadata> = serde_json::from_str(lexicon_json)?;
        let mut entries = vec![];
        for (word, metadata) in metadata_by_word {
            let can_serve_as_answer = !word.is_empty()
                && word.bytes().all(|byte| byte.is_ascii_lowercase())
                && !is_stretched(&word)
                && metadata.clears_floors();
            if !can_serve_as_answer {
                continue;
            }
            let morphology = word_relations
                .morphology(&word)
                .with_context(|| format!("no word-relations morphology for `{word}`"))?;
            if is_clumsy_form(&metadata, morphology)
                && metadata.liveliness < CLUMSY_FORM_LIVELINESS_FLOOR
            {
                continue;
            }
            let first_letter = Letter::new(word.as_bytes()[0])
                .expect("a lexicon word should start with a lowercase letter");
            entries.push(LexiconEntry {
                letters: LetterSet::from_text(&word),
                first_letter,
                is_inflected: counts_as_inflected(morphology),
                is_name: metadata.is_name(),
                roots: word_relations.roots_of(&word),
                spelling: word,
                familiarity: metadata.familiarity,
                liveliness: metadata.liveliness,
            });
        }
        Ok(Self { entries })
    }

    pub fn entries(&self) -> &[LexiconEntry] {
        &self.entries
    }
}

// Whether a word with the given morphology counts toward the answer search's cap on inflected
// forms. An inflected form counts unless it also stands as a word in its own right, such as GLASSES
// (meaning eyeglasses). A form whose only standalone use is as a name still counts as inflected:
// for example, CARDINALS is a sports team name, but it's a relatively duller way to use up a spare
// S, evaluated like any other plural.
fn counts_as_inflected(morphology: &WordMorphology) -> bool {
    matches!(
        morphology.use_in_own_right,
        Some(UseInOwnRight::NoUse | UseInOwnRight::NameOnly)
    )
}

// Whether a word with `metadata` and `morphology` is a clumsy inflected form: it counts as an
// inflected form, and each of its inflections is of a clumsy kind. RUNS, a plural as well as a verb
// form, isn't clumsy. Nor is a name such as RAINIER, though it's also a comparative of RAINY.
fn is_clumsy_form(metadata: &EntryMetadata, morphology: &WordMorphology) -> bool {
    !metadata.is_name()
        && counts_as_inflected(morphology)
        && morphology
            .inflections
            .iter()
            .all(|inflection| is_clumsy(inflection.kind))
}

// Whether inflected forms of `kind` read clumsily as answers.
fn is_clumsy(kind: InflectionKind) -> bool {
    matches!(
        kind,
        InflectionKind::PresentParticiple
            | InflectionKind::ThirdPersonSingular
            | InflectionKind::Comparative
            | InflectionKind::Superlative
    )
}

// Whether `word` repeats a letter, or a pair of letters, three times in a row, as SHHHHH and
// MWAHAHAHA do. Such spellings are drawn out for effect, and generally do not make for satisfying
// answers. Stretched spellings absorb repeated letters cheaply, so a prototype that allowed them
// put one in about 1 puzzle in 5, where the New York Times used just one, HO HO HO, in 12,539
// answers.
fn is_stretched(word: &str) -> bool {
    let bytes = word.as_bytes();
    let has_tripled_letter = bytes
        .windows(3)
        .any(|window| window[0] == window[1] && window[1] == window[2]);
    let has_tripled_pair = bytes
        .windows(6)
        .any(|window| window[0..2] == window[2..4] && window[2..4] == window[4..6]);
    has_tripled_letter || has_tripled_pair
}
