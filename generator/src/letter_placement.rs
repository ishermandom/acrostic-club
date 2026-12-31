// Spreads each answer's letters across the quote, putting each of an answer's letters into a
// different quote word. Solving an answer then reveals a letter in as many quote words as the
// answer has letters. Published acrostics spread their answers this way almost without exception:
// in 518 New York Times acrostics from 2000 to 2023, only 3 of 12,307 answers put two letters into
// one quote word, where random placement would do so for about half. Answers whose letters can't
// all spread this way get no placement.
//
// The placement is a small integer program that pairs each answer letter with a quote cell holding
// the same letter. Where several cells of one word hold the same letter, which answer letter fills
// which of them is the solver's pick. Someone solving the puzzle can't see which cells hold the
// same letter, so the pick gives nothing away.

use std::collections::BTreeMap;

use acrostic_core::letter::{Letter, LetterSet};
use anyhow::{Context, bail};
use itertools::Itertools;

use crate::answer_lexicon::letters_of;
use crate::integer_program::Bound::{AtMost, Between, Exactly};
use crate::integer_program::{IntegerProgram, Variable};

// Where `place_letters` put each answer's letters.
pub struct Placement {
    // `indices[i][j]` is the cell that letter `j` of answer `i` fills, as an index into
    // `quote_letters`.
    pub indices: Vec<Vec<usize>>,
}

// One cell of a quote word.
struct QuoteCell {
    // The cell's index in `quote_letters`.
    index: usize,
    // The index of the quote word that holds the cell, counting the quote's words from 0.
    word: usize,
    letter: Letter,
}

// A quote cell that an answer letter could fill, since the cell holds the same letter. For the
// answers ALMOND and BUTTER and the quote letters `"AB LU MT OT NE DR"`, ALMOND's L could fill the
// L of LU: `answer` 0, `position` 1, `quote_word` 1, and `cell` 3.
struct Pairing {
    // The answer's index in `answers`.
    answer: usize,
    // The letter's index in the answer.
    position: usize,
    // The index of the quote word that holds the cell, counting the quote's words from 0.
    quote_word: usize,
    // The cell's index in `quote_letters`.
    cell: usize,
    // The variable for whether the answer letter fills the cell: 1 if so, 0 if not.
    is_chosen: Variable,
}

// Places the letters of the first of `answer_sets` whose letters can spread, and returns the set
// along with its placement, or returns `None` when no set's letters can. Each set lists its answers
// as the lexicon spells them, as in `["ice cream", "rhythm"]`.
pub fn place_first_that_spreads(
    answer_sets: Vec<Vec<String>>,
    quote_letters: &str,
) -> anyhow::Result<Option<(Vec<String>, Placement)>> {
    for answers in answer_sets {
        let answer_letters: Vec<String> = answers.iter().map(|answer| letters_of(answer)).collect();
        let placement = place_letters(
            &answer_letters.iter().map(String::as_str).collect_vec(),
            quote_letters,
        )?;
        if let Some(placement) = placement {
            return Ok(Some((answers, placement)));
        }
    }
    Ok(None)
}

// Places the letters of `answers` into the cells of `quote_letters`, spreading each answer across
// distinct quote words, or returns `None` when the letters can't all spread. `quote_letters` is the
// quote laid out by `quote_to_cells`, as in `"I STARTED MY LIFE"`. Together, the answers must use
// each of the quote's letters exactly as often as the quote does, or `place_letters` returns an
// error: ALMOND and BUTTER fit the quote letters `"AB LU MT OT NE DR"`, but not `"ALMONDS"`.
pub fn place_letters(answers: &[&str], quote_letters: &str) -> anyhow::Result<Option<Placement>> {
    let answer_total = answers.iter().fold(LetterSet::new(), |total, answer| {
        total + LetterSet::from_text(answer)
    });
    let quote_total = LetterSet::from_text(quote_letters);
    if answer_total != quote_total {
        // The solver wouldn't notice the difference: given ALMOND for the quote letters
        // `"A L M O N D S"`, it would leave the S empty, since only cells that some answer letter
        // matches are required to be filled.
        bail!("the answers' letters {answer_total:?} differ from the quote's {quote_total:?}");
    }

    let mut program = IntegerProgram::new();
    let pairings = add_pairings(&mut program, answers, &split_into_words(quote_letters));
    require_every_letter_placed(&mut program, &pairings);
    require_letters_to_spread(&mut program, &pairings);
    let Some(solution) = program
        .solve()
        .context("while placing the answers' letters")?
    else {
        return Ok(None);
    };

    // The pairings come in order of answer, then position, and each answer letter fills exactly one
    // cell, so each answer's cells come out in spelling order.
    let mut indices = vec![vec![]; answers.len()];
    for pairing in &pairings {
        if solution.value(pairing.is_chosen) == 1 {
            indices[pairing.answer].push(pairing.cell);
        }
    }
    Ok(Some(Placement { indices }))
}

// For each letter, the most copies of it in any one word of `quote_letters`, as `"FUZZED"` holds
// two Z's. Spreading every answer's letters needs at least that many answers to contain the letter,
// since no answer may put two letters into one word. Words split as `place_letters` splits them, so
// `"FUZZ-Z"` counts two Z's, not three.
pub fn most_copies_in_one_word(quote_letters: &str) -> LetterSet {
    let mut most_copies = LetterSet::new();
    for word_counts in count_word_letters(&split_into_words(quote_letters)) {
        for letter in Letter::all() {
            most_copies[letter] = most_copies[letter].max(word_counts[letter]);
        }
    }
    most_copies
}

// The cells of each word in `quote_letters`. Any character other than a letter, such as a space or
// a hyphen, ends a word: `"AB-C D"` holds the words AB, C, and D.
fn split_into_words(quote_letters: &str) -> Vec<Vec<QuoteCell>> {
    let characters: Vec<(usize, char)> = quote_letters.chars().enumerate().collect();
    characters
        .split(|(_, character)| !character.is_ascii_alphabetic())
        .filter(|word_characters| !word_characters.is_empty())
        .enumerate()
        .map(|(word, word_characters)| {
            word_characters
                .iter()
                .map(|&(index, character)| QuoteCell {
                    index,
                    word,
                    letter: Letter::new(character as u8)
                        .expect("a quote word should hold only letters"),
                })
                .collect()
        })
        .collect()
}

// How many copies of each letter each of `quote_words` holds.
fn count_word_letters(quote_words: &[Vec<QuoteCell>]) -> Vec<LetterSet> {
    quote_words
        .iter()
        .map(|cells| cells.iter().map(|cell| cell.letter).collect())
        .collect()
}

// Adds a pairing to `program` for each answer letter and each quote cell holding the same letter,
// and returns the pairings in order of answer, then position in the answer.
fn add_pairings(
    program: &mut IntegerProgram,
    answers: &[&str],
    quote_words: &[Vec<QuoteCell>],
) -> Vec<Pairing> {
    let yes_or_no = Between(0, 1);
    // Filling a cell costs nothing: any placement that spreads the letters serves equally well.
    let filling_cost = 0.0;
    let mut pairings = vec![];
    for (answer, spelling) in answers.iter().enumerate() {
        for (position, character) in spelling.chars().enumerate() {
            let letter = Letter::new(character as u8).expect("an answer should hold only letters");
            for cell in quote_words
                .iter()
                .flatten()
                .filter(|cell| cell.letter == letter)
            {
                pairings.push(Pairing {
                    answer,
                    position,
                    quote_word: cell.word,
                    cell: cell.index,
                    is_chosen: program.add_variable(yes_or_no, filling_cost),
                });
            }
        }
    }
    pairings
}

// Requires each answer letter to fill exactly one cell, and each cell to receive exactly one answer
// letter.
fn require_every_letter_placed(program: &mut IntegerProgram, pairings: &[Pairing]) {
    for choices in choices_by(pairings, |pairing| (pairing.answer, pairing.position)) {
        program.require_sum(Exactly(1), choices);
    }
    for choices in choices_by(pairings, |pairing| pairing.cell) {
        program.require_sum(Exactly(1), choices);
    }
}

// Requires each quote word to hold at most one letter of each answer.
fn require_letters_to_spread(program: &mut IntegerProgram, pairings: &[Pairing]) {
    for choices in choices_by(pairings, |pairing| (pairing.answer, pairing.quote_word)) {
        program.require_sum(AtMost(1), choices);
    }
}

// Each pairing's `is_chosen` variable, grouped by the pairing's `key`, with the groups in order of
// key.
fn choices_by<Key: Ord>(
    pairings: &[Pairing],
    key: impl Fn(&Pairing) -> Key,
) -> impl Iterator<Item = Vec<Variable>> {
    let mut groups: BTreeMap<Key, Vec<Variable>> = BTreeMap::new();
    for pairing in pairings {
        groups
            .entry(key(pairing))
            .or_default()
            .push(pairing.is_chosen);
    }
    groups.into_values()
}
