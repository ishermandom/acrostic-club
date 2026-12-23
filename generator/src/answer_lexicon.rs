// The entries of `data/lexicon.json` and `data/phrases.json` that stage 2 may choose as answers.
// Each clears the floors on familiarity and liveliness, and carries the metadata that the search
// needs, such as its ratings and whether it counts as an inflected form. Rules that depend on the
// puzzle, such as which letters its quote holds, apply in the search.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use acrostic_core::letter::{Letter, LetterSet};
use anyhow::Context;
use itertools::Itertools;
use serde::Deserialize;

use crate::string::LetterString;
use crate::word_relations::{
    InflectionKind, UseInOwnRight, WordMorphology, WordRelations, plain_words_of,
};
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

// Every clumsy form must be at least this lively, as BAMBOOZLING and S'MORES are. For our purposes,
// the clumsy forms are -ING forms, verb forms in -S, comparatives, superlatives, and single words
// with an apostrophe, such as LIZARD'S and COULDN'T. The New York Times' acrostics use all of these
// far less often than they appear in the lexicon.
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

// What the lexicon or the phrase list records about one entry: its ratings, and what kind of name
// it is, if any.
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

// An entry that may be an answer in any puzzle it suits: a word, or a phrase such as ICE CREAM.
#[derive(Debug)]
pub struct LexiconEntry {
    // The entry in lowercase, as its file spells it, such as `rhythm` or `test-tube baby`.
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
    // Whether the entry is a phrase or hyphenated compound, such as ICE CREAM, rather than a single
    // word.
    pub is_phrase: bool,
    // Every root of the entry, counting the entry itself: NIGHTLIGHT has the roots NIGHT, LIGHT,
    // and NIGHTLIGHT. A phrase has the roots of its words, and every stretch of adjacent words run
    // together: I DIG IT has the root DIGIT, which keeps it out of a puzzle that uses DIGIT.
    pub roots: BTreeSet<String>,
}

pub struct AnswerLexicon {
    // The entries in alphabetical order, which fixes the order the solver sees them in.
    entries: Vec<LexiconEntry>,
}

impl AnswerLexicon {
    // Reads `data/lexicon.json` and `data/phrases.json`, with `word_relations` to tell which
    // entries are inflected forms and which share a root.
    pub async fn load(word_relations: &WordRelations) -> anyhow::Result<Self> {
        let lexicon_path = PACKAGE_PATH.join("data/lexicon.json");
        let lexicon_json = read_path_to_string(&lexicon_path).await?;
        let phrases_path = PACKAGE_PATH.join("data/phrases.json");
        let phrases_json = read_path_to_string(&phrases_path).await?;
        Self::parse(&lexicon_json, &phrases_json, word_relations)
            .with_context(|| format!("while parsing {lexicon_path:?} and {phrases_path:?}"))
    }

    // Parses the JSON of the lexicon and of the phrase list. Each is an object mapping every entry
    // to its metadata, as in
    // `{"rhythm": {"familiarity": 7, "liveliness": 5, "name_knowledge": "none"}}`. Keeps only the
    // entries that may serve as answers. Fails if the morphology of any such word is missing, since
    // a word's morphology tells whether the word is an inflected form.
    pub fn parse(
        lexicon_json: &str,
        phrases_json: &str,
        word_relations: &WordRelations,
    ) -> anyhow::Result<Self> {
        let mut entries = parse_entries(lexicon_json, word_relations).context("in the lexicon")?;
        entries.extend(parse_entries(phrases_json, word_relations).context("in the phrase list")?);
        // Where entries have the same letters, as DRAGON and DRAG ON do, keep only the livelier, or
        // if they tie, the more familiar. The puzzle's cells look the same with either.
        entries.sort_by_cached_key(|entry| {
            let ratings = (entry.liveliness, entry.familiarity);
            (letters_of(&entry.spelling), Reverse(ratings))
        });
        entries.dedup_by_key(|entry| letters_of(&entry.spelling));
        entries.sort_by(|left, right| left.spelling.cmp(&right.spelling));
        Ok(Self { entries })
    }

    pub fn entries(&self) -> &[LexiconEntry] {
        &self.entries
    }
}

// Parses the JSON of the lexicon or of the phrase list into the entries that may serve as answers.
fn parse_entries(json: &str, word_relations: &WordRelations) -> anyhow::Result<Vec<LexiconEntry>> {
    let metadata_by_spelling: BTreeMap<String, EntryMetadata> = serde_json::from_str(json)?;
    let mut entries = vec![];
    for (spelling, metadata) in &metadata_by_spelling {
        let letters = letters_of(spelling);
        if !has_ordinary_spelling(spelling) || is_stretched(&letters) || !metadata.clears_floors() {
            continue;
        }
        let is_phrase = spelling.contains([' ', '-']);
        let inflections = if is_phrase {
            phrase_inflections(spelling, &metadata_by_spelling, word_relations)
        } else {
            word_inflections(spelling, word_relations)?
        };
        let is_word_with_apostrophe = !is_phrase && spelling.contains('\'');
        let is_clumsy = is_word_with_apostrophe || is_clumsily_inflected(metadata, &inflections);
        if is_clumsy && metadata.liveliness < CLUMSY_FORM_LIVELINESS_FLOOR {
            continue;
        }
        let first_letter = letters
            .bytes()
            .next()
            .and_then(|byte| Letter::new(byte).ok())
            .with_context(|| format!("the entry {spelling:?} holds no letters"))?;
        let mut roots = word_relations.roots_of_text(spelling);
        roots.extend(run_together_stretches(spelling));
        entries.push(LexiconEntry {
            spelling: spelling.clone(),
            letters: LetterSet::from_text(&letters),
            first_letter,
            familiarity: metadata.familiarity,
            liveliness: metadata.liveliness,
            is_inflected: !inflections.is_empty(),
            is_name: metadata.is_name(),
            is_phrase,
            roots,
        });
    }
    Ok(entries)
}

// Whether `spelling` holds only lowercase letters and the marks that ordinary words and phrases
// use, as `s'mores` and `crème brûlée` do, unlike `7eleven` and `amazon.com`.
fn has_ordinary_spelling(spelling: &str) -> bool {
    spelling
        .chars()
        .all(|character| character.is_lowercase() || matches!(character, ' ' | '-' | '\''))
}

// Every stretch of adjacent words in `spelling`, run together: `i`, `idig`, `idigit`, `dig`,
// `digit`, and `it` for `i dig it`. A single word is its own only stretch, as `smores` is for
// `s'mores`.
fn run_together_stretches(spelling: &str) -> BTreeSet<String> {
    let words = spelling
        .split([' ', '-'])
        .map(|word| letters_of(word).to_lowercase())
        .collect_vec();
    // A stretch runs from any word boundary to any later one.
    (0..=words.len())
        .array_combinations()
        .map(|[start, end]| words[start..end].concat())
        .collect()
}

// The kinds of inflected form that `word` counts as, or none if it doesn't count as inflected.
fn word_inflections(
    word: &str,
    word_relations: &WordRelations,
) -> anyhow::Result<Vec<InflectionKind>> {
    let morphology = word_relations
        .morphology(word)
        .with_context(|| format!("no word-relations morphology for `{word}`"))?;
    if !counts_as_inflected(morphology) {
        return Ok(vec![]);
    }
    let kinds = morphology.inflections.iter().map(|form| form.kind);
    Ok(kinds.collect())
}

// The kinds of inflected form that `phrase` counts as, or none if it doesn't count as inflected.
// The word relations cover only single words, so a phrase counts when `metadata_by_phrase` also
// holds its base form: BLACK SWANS counts as a plural because BLACK SWAN is there too. MEAT AND
// POTATOES has no base form there, since no one says MEAT AND POTATO.
//
// TODO: the word relations leave out some inflected forms that only phrases use, such as `limos`.
// STRETCH LIMOS therefore doesn't count as inflected, and may appear beside LIMO (`tasks.md`
// #phrase-word-relations).
fn phrase_inflections(
    phrase: &str,
    metadata_by_phrase: &BTreeMap<String, EntryMetadata>,
    word_relations: &WordRelations,
) -> Vec<InflectionKind> {
    let mut kinds = vec![];
    for word in plain_words_of(phrase) {
        let Some(morphology) = word_relations.morphology(&word) else {
            continue;
        };
        if !counts_as_inflected(morphology) {
            continue;
        }
        for inflection in &morphology.inflections {
            let base_phrase = phrase.replace(&word, &inflection.base);
            // The replacement changes nothing when `phrase` spells the word with accents.
            if base_phrase != phrase && metadata_by_phrase.contains_key(&base_phrase) {
                kinds.push(inflection.kind);
            }
        }
    }
    kinds
}

// The letters of `spelling` in uppercase and without accents, as they fill the puzzle's cells:
// `CREMEBRULEE` for `crème brûlée`.
pub fn letters_of(spelling: &str) -> String {
    LetterString::from_text(spelling).iter().join("")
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

// Whether an entry's `inflections` are all of a clumsy kind. RUNS, a plural as well as a verb form,
// isn't clumsy. Nor is a name such as RAINIER, though it's also a comparative of RAINY.
fn is_clumsily_inflected(metadata: &EntryMetadata, inflections: &[InflectionKind]) -> bool {
    !metadata.is_name()
        && !inflections.is_empty()
        && inflections.iter().all(|kind| is_clumsy(*kind))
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
