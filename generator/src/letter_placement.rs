// Spreads each answer's letters across the quote, putting each of an answer's letters into a
// different quote word. Solving an answer then reveals a letter in as many quote words as the
// answer has letters. Published acrostics spread their answers this way almost without exception:
// in 518 New York Times acrostics from 2000 to 2023, only 3 of 12,307 answers put two letters into
// one quote word, where random placement would do so for about half. When the answers can't spread
// fully, `place_letters` crowds as few letters as possible into quote words that already hold a
// letter of the same answer.
//
// The placement is a small integer program. Spreading depends only on which word each letter lands
// in, not which of the word's cells, so the program decides only each answer's share of each quote
// word's copies of each letter: how many of them the answer fills. Where two answers put the same
// letter into one word, the word's cells holding it go to them left to right, in the order the
// answers are given. Someone solving the puzzle can't see which cells hold the same letter, so that
// order gives nothing away.

use std::collections::{BTreeMap, HashSet, VecDeque};

use acrostic_core::letter::{Letter, LetterSet};
use anyhow::{Context, bail};

use crate::integer_program::Bound::{Between, Exactly};
use crate::integer_program::{IntegerProgram, Solution, Variable};

// Where `place_letters` put each answer's letters.
pub struct Placement {
    // `indices[i][j]` is the cell that letter `j` of answer `i` fills, as an index into
    // `quote_letters`.
    pub indices: Vec<Vec<usize>>,
    // How many letters are crowded: placed in a quote word that already holds a letter of the same
    // answer. Zero means every answer's letters went to distinct quote words.
    pub crowded_letter_count: usize,
}

// One cell of a quote word.
struct QuoteCell {
    // The cell's index in `quote_letters`.
    index: usize,
    letter: Letter,
}

// The copies of `letter` that the answer numbered `answer` puts into the quote word numbered
// `word`. For the answers FUZZ and ED and the quote FUZZED, FUZZ's share of FUZZED's Z's holds both
// of them.
struct Share {
    answer: usize,
    word: usize,
    letter: Letter,
    // The variable for how many copies the share holds.
    copies: Variable,
}

// Places the letters of `answers` into the cells of `quote_letters`, spreading each answer across
// distinct quote words as far as the letters allow. `quote_letters` is the quote laid out by
// `quote_to_cells`, as in `"I STARTED MY LIFE"`. Together, the answers must use each of the quote's
// letters exactly as often as the quote does, or `place_letters` returns an error: ALMOND and
// BUTTER fit the quote letters `"AB LU MT OT NE DR"`, but not `"ALMONDS"`.
pub fn place_letters(answers: &[&str], quote_letters: &str) -> anyhow::Result<Placement> {
    let answer_counts: Vec<LetterSet> = answers
        .iter()
        .map(|answer| LetterSet::from_str(answer))
        .collect();
    let quote_words = split_into_words(quote_letters);
    let word_counts = count_word_letters(&quote_words);
    let answer_total = answer_counts
        .iter()
        .fold(LetterSet::new(), |total, counts| total + *counts);
    let quote_total = word_counts
        .iter()
        .fold(LetterSet::new(), |total, counts| total + *counts);
    // The requirements come from the shares, so a letter that no quote word holds would get no
    // requirement and fail only later, when dealing cells. Comparing the totals reports it plainly.
    if answer_total != quote_total {
        bail!("the answers' letters {answer_total:?} differ from the quote's {quote_total:?}");
    }

    let mut program = IntegerProgram::new();
    let shares = add_shares(&mut program, &answer_counts, &word_counts);
    require_every_letter_placed(&mut program, &shares, &answer_counts, &word_counts);
    let crowded_counts = add_crowded_counts(&mut program, &shares);
    let solution = program
        .solve()
        .context("while placing the answers' letters")?;
    let crowded_letter_count = crowded_counts
        .iter()
        .map(|&crowded_count| solution.value(crowded_count))
        .sum();

    let indices = deal_cells(answers, &quote_words, &shares, &solution)?;
    Ok(Placement {
        indices,
        crowded_letter_count,
    })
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
        .filter(|word| !word.is_empty())
        .map(|word| {
            word.iter()
                .map(|&(index, character)| QuoteCell {
                    index,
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

// Adds a share to `program` for each answer, quote word, and letter that the answer and the word
// both hold, and returns the shares in order of answer, then word, then letter.
fn add_shares(
    program: &mut IntegerProgram,
    answer_counts: &[LetterSet],
    word_counts: &[LetterSet],
) -> Vec<Share> {
    // Placing a letter costs nothing: the solver weighs only crowded letters.
    let placing_cost = 0.0;
    let mut shares = vec![];
    for (answer, answer_count) in answer_counts.iter().enumerate() {
        for (word, word_count) in word_counts.iter().enumerate() {
            for (letter, count) in answer_count.iter() {
                // A share holds at most the smaller of the answer's and the word's copies of the
                // letter.
                let most = count.min(word_count[letter] as usize);
                if most > 0 {
                    let copies = program.add_variable(Between(0, most), placing_cost);
                    shares.push(Share {
                        answer,
                        word,
                        letter,
                        copies,
                    });
                }
            }
        }
    }
    shares
}

// Requires the shares to account for every letter of the answers and of the quote.
fn require_every_letter_placed(
    program: &mut IntegerProgram,
    shares: &[Share],
    answer_counts: &[LetterSet],
    word_counts: &[LetterSet],
) {
    // Each answer places every copy of each of its letters.
    for ((answer, letter), copies) in copies_by(shares, |share| (share.answer, share.letter)) {
        program.require_sum(Exactly(answer_counts[answer][letter].into()), copies);
    }

    // Each quote word receives every copy of each of its letters.
    for ((word, letter), copies) in copies_by(shares, |share| (share.word, share.letter)) {
        program.require_sum(Exactly(word_counts[word][letter].into()), copies);
    }
}

// Adds a crowded count to `program` for each answer and quote word that hold a letter in common,
// and returns them. A crowded count is how many of the answer's letters in the word go beyond the
// first, as FUZZ crowds three letters into FUZZED. Each crowded letter costs 1, and the solver
// minimizes the cost, so it crowds as few letters as it can.
fn add_crowded_counts(program: &mut IntegerProgram, shares: &[Share]) -> Vec<Variable> {
    let crowding_cost = 1.0;
    copies_by(shares, |share| (share.answer, share.word))
        .into_values()
        .map(|copies| program.penalize_excess(copies, 1, crowding_cost))
        .collect()
}

// Each share's copies, grouped by the share's `key` in order of key.
fn copies_by<Key: Ord>(
    shares: &[Share],
    key: impl Fn(&Share) -> Key,
) -> BTreeMap<Key, Vec<Variable>> {
    let mut groups: BTreeMap<Key, Vec<Variable>> = BTreeMap::new();
    for share in shares {
        groups.entry(key(share)).or_default().push(share.copies);
    }
    groups
}

// Hands out each quote word's cells to the answers that place letters there, and returns each
// answer's cells in spelling order. `solution` says how many copies each of `shares` holds. The
// shares come in answer order, so where two answers put the same letter into one word, the earlier
// answer takes the leftmost cell.
fn deal_cells(
    answers: &[&str],
    quote_words: &[Vec<QuoteCell>],
    shares: &[Share],
    solution: &Solution,
) -> anyhow::Result<Vec<Vec<usize>>> {
    // Each answer's cells for each of its letters, in the order dealt.
    let mut cells_by_answer: Vec<BTreeMap<Letter, VecDeque<usize>>> =
        vec![BTreeMap::new(); answers.len()];
    let mut dealt_cells = HashSet::new();
    for share in shares {
        let count = solution.value(share.copies);
        let cells: Vec<usize> = quote_words[share.word]
            .iter()
            .filter(|cell| cell.letter == share.letter && !dealt_cells.contains(&cell.index))
            .map(|cell| cell.index)
            .take(count)
            .collect();
        dealt_cells.extend(cells.iter().copied());
        cells_by_answer[share.answer]
            .entry(share.letter)
            .or_default()
            .extend(cells);
    }

    // Each answer takes its cells in spelling order, each letter's copies in the order dealt.
    answers
        .iter()
        .zip(&mut cells_by_answer)
        .map(|(answer, cells)| {
            answer
                .chars()
                .map(|character| {
                    let letter =
                        Letter::new(character as u8).expect("an answer should hold only letters");
                    cells
                        .get_mut(&letter)
                        .and_then(VecDeque::pop_front)
                        .with_context(|| format!("no cell left for {letter} of {answer}"))
                })
                .collect::<anyhow::Result<Vec<usize>>>()
        })
        .collect()
}
