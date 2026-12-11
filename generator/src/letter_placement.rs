// Spreads each answer's letters across the quote, putting each of an answer's letters into a
// different quote word. Solving an answer then reveals a letter in as many quote words as the
// answer has letters. Published acrostics spread their answers this way almost without exception:
// in 518 New York Times acrostics from 2000 to 2023, only 3 of 12,307 answers put two letters into
// one quote word, where random placement would do so for about half. When the answers can't spread
// fully, `place_letters` crowds as few letters as possible into quote words that already hold a
// letter of the same answer.
//
// The placement is a small integer program. Spreading depends only on which word each letter lands
// in, not which of the word's cells, so the program decides only how many copies of each letter
// each answer puts into each quote word. Where two answers put the same letter into one word, the
// word's cells holding it go to them left to right, in the order the answers are given. A solver
// can't see which cells share a letter, so that order gives nothing away.

use std::collections::{BTreeMap, HashSet, VecDeque};

use acrostic_core::letter::{Letter, LetterSet};
use anyhow::{Context, bail};
use highs::{ColProblem, Row, Sense};

use crate::highs_solver::{has_solution, make_deterministic, whole_number};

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

// One of the program's variables: how many copies of `letter` the answer numbered `answer` puts
// into the quote word numbered `word`.
struct Share {
    answer: usize,
    word: usize,
    letter: Letter,
    // The most copies the share can hold: the smaller of the answer's and the word's counts of
    // `letter`.
    most: usize,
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
    if answer_total != quote_total {
        bail!("the answers' letters {answer_total:?} differ from the quote's {quote_total:?}");
    }

    let shares = list_shares(&answer_counts, &word_counts);
    let problem = build_program(&shares, &answer_counts, &word_counts);
    let mut model = problem.optimise(Sense::Minimise);
    make_deterministic(&mut model);
    let solved = model.solve();
    if !has_solution(&solved) {
        bail!(
            "the solver found no placement of the answers' letters: {:?}",
            solved.status()
        );
    }
    let solution = solved.get_solution();
    // `build_program` puts the shares' columns first and the crowded counts' columns after them.
    let (share_values, crowded_values) = solution.columns().split_at(shares.len());
    let share_counts: Vec<usize> = share_values.iter().copied().map(whole_number).collect();
    let crowded_letter_count = crowded_values.iter().copied().map(whole_number).sum();

    let indices = deal_cells(answers, &quote_words, &shares, &share_counts)?;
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

// The program's variables: a share for each answer, quote word, and letter that the answer and the
// word both hold, listed by answer, then word, then letter.
fn list_shares(answer_counts: &[LetterSet], word_counts: &[LetterSet]) -> Vec<Share> {
    let mut shares = vec![];
    for (answer, answer_count) in answer_counts.iter().enumerate() {
        for (word, word_count) in word_counts.iter().enumerate() {
            for (letter, count) in answer_count.iter() {
                let most = count.min(word_count[letter] as usize);
                if most > 0 {
                    shares.push(Share {
                        answer,
                        word,
                        letter,
                        most,
                    });
                }
            }
        }
    }
    shares
}

// Poses the placement as an integer program over `shares`:
//
// - Each answer places every copy of each of its letters: its shares of a letter add up to its
//   count of that letter.
// - Each quote word receives every copy of each of its letters: the shares of a letter in the word
//   add up to the word's count of that letter.
// - An answer's letters in a quote word beyond its first count as crowded: for each answer and
//   word, the answer's shares in the word add up to at most 1 plus its crowded count there.
// - Each crowded letter costs 1 and the program minimizes the cost, so it crowds as few letters as
//   it can.
//
// The program's columns are the shares, in order, followed by a crowded count for each answer and
// quote word that hold a letter in common.
fn build_program(
    shares: &[Share],
    answer_counts: &[LetterSet],
    word_counts: &[LetterSet],
) -> ColProblem {
    let mut problem = ColProblem::new();
    let answer_rows = add_count_rows(&mut problem, answer_counts);
    let word_rows = add_count_rows(&mut problem, word_counts);
    let mut crowding_rows: BTreeMap<(usize, usize), Row> = BTreeMap::new();
    for share in shares {
        crowding_rows
            .entry((share.answer, share.word))
            .or_insert_with(|| problem.add_row(..=1.0));
    }

    for share in shares {
        let factors = [
            (answer_rows[&(share.answer, share.letter)], 1.0),
            (word_rows[&(share.word, share.letter)], 1.0),
            (crowding_rows[&(share.answer, share.word)], 1.0),
        ];
        problem.add_integer_column(0.0, 0..=share.most as i32, factors);
    }
    for row in crowding_rows.values() {
        problem.add_integer_column(1.0, 0.., [(*row, -1.0)]);
    }
    problem
}

// Adds a row for each letter of each item in `counts`, an answer or a quote word, that holds the
// item's shares of the letter to the item's count of it. Returns the rows by the item's position in
// `counts` and the letter.
fn add_count_rows(
    problem: &mut ColProblem,
    counts: &[LetterSet],
) -> BTreeMap<(usize, Letter), Row> {
    let mut rows = BTreeMap::new();
    for (position, letter_counts) in counts.iter().enumerate() {
        for (letter, count) in letter_counts.iter().filter(|(_, count)| *count > 0) {
            rows.insert(
                (position, letter),
                problem.add_row(count as f64..=count as f64),
            );
        }
    }
    rows
}

// Hands out each quote word's cells to the answers that place letters there, and returns each
// answer's cells in spelling order. `share_counts[i]` is how many copies of its letter `shares[i]`
// places. The shares come in answer order, so where two answers put the same letter into one word,
// the earlier answer takes the leftmost cell.
fn deal_cells(
    answers: &[&str],
    quote_words: &[Vec<QuoteCell>],
    shares: &[Share],
    share_counts: &[usize],
) -> anyhow::Result<Vec<Vec<usize>>> {
    // Each answer's cells for each of its letters, in the order dealt.
    let mut cells_by_answer: Vec<BTreeMap<Letter, VecDeque<usize>>> =
        vec![BTreeMap::new(); answers.len()];
    let mut dealt_cells = HashSet::new();
    for (share, &count) in shares.iter().zip(share_counts) {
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
