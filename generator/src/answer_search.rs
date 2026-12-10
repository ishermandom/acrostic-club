// Stage 2's answer search by integer programming with HiGHS. For each puzzle, the solver chooses
// one answer per letter of the source, each starting with that letter, so that together the answers
// use every letter of the quote exactly once. The answers' letters are then placed across distinct
// quote words.
//
// Unlike a local search such as the annealing search, integer programming can prove that no answers
// fit a puzzle, rather than only failing to find them.
//
// Letters are mapped onto the quote after the answers are chosen, to avoid needlessly multiplying
// out the search space.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Instant;

use acrostic_core::letter::{Letter, LetterMap, LetterSet};
use anyhow::{Context, anyhow, bail};
use highs::{ColProblem, Row, Sense};
use itertools::Itertools;

use crate::answer_lexicon::{AnswerLexicon, AnswerWord};
use crate::highs_solver::{has_solution, make_deterministic, whole_number};
use crate::letter_placement::place_letters;
use crate::puzzle::{Clue, Puzzle};

// The parts of a puzzle that its answers depend on.
pub struct PuzzleText {
    // The quote laid out as cells by `quote_to_cells`, as in `"I STARTED MY LIFE"`.
    pub quote_letters: String,
    // The source's letters in uppercase, one per answer, as in `"AYNRAND"`.
    pub source_letters: String,
}

impl PuzzleText {
    // Takes the text from a puzzle that stage 1 has given its letters.
    pub fn from_puzzle(puzzle: &Puzzle) -> anyhow::Result<Self> {
        let quote_letters = puzzle
            .quote_letters
            .clone()
            .context("the puzzle lacks `quote_letters`")?;
        let source_letters = puzzle
            .source_letters
            .clone()
            .context("the puzzle lacks `source_letters`")?;
        Ok(Self {
            quote_letters,
            source_letters,
        })
    }
}

// A puzzle's answers, with their letters placed.
#[derive(Debug)]
pub struct AnswerChoice {
    // The answers in the source's order, each paired with the cells its letters fill, in spelling
    // order. A cell is an index into `quote_letters`. For example, the quote letters
    // `"AB LU MT OT NE DR"` pair each letter of ALMOND with a letter of BUTTER, and ALMOND's entry
    // is `("almond", [0, 3, 6, 9, 12, 15])`.
    pub answers: Vec<(String, Vec<usize>)>,
    // How many letters are crowded: placed in a quote word that already holds a letter of the same
    // answer. Zero means every answer's letters went to distinct quote words. Placing the answers
    // FUZZ and ED into the one-word quote FUZZED crowds 4 letters: every letter after each answer's
    // first.
    pub crowded_letter_count: usize,
}

// The answer search, holding the lexicon it shares across puzzles.
pub struct AnswerSearch {
    lexicon: AnswerLexicon,
}

impl AnswerSearch {
    // Reads the lexicon from `data/lexicon.json`.
    pub async fn load() -> anyhow::Result<Self> {
        Ok(Self::new(AnswerLexicon::load().await?))
    }

    pub fn new(lexicon: AnswerLexicon) -> Self {
        Self { lexicon }
    }

    // Chooses answers for the puzzle with `text`, and places their letters.
    pub fn choose_answers(&self, text: &PuzzleText) -> anyhow::Result<AnswerChoice> {
        let source = text
            .source_letters
            .bytes()
            .map(|byte| {
                Letter::new(byte).map_err(|byte| anyhow!("`source_letters` holds {byte:?}"))
            })
            .collect::<anyhow::Result<Vec<Letter>>>()?;
        let source_counts: LetterSet = source.iter().copied().collect();
        let quote_counts = LetterSet::from_str(&text.quote_letters);
        // The words that suit the puzzle: they start with a source letter and fit within the
        // quote's letters.
        let candidates: Vec<&AnswerWord> = self
            .lexicon
            .words()
            .iter()
            .filter(|word| source_counts[word.first_letter] > 0)
            .filter(|word| word.letters.is_subset(quote_counts))
            .collect();

        let problem = build_problem(source_counts, quote_counts, &candidates);
        let mut model = problem.optimise(Sense::Minimise);
        make_deterministic(&mut model);
        let solved = model.solve();
        if !has_solution(&solved) {
            bail!(
                "no answers fit the source {:?} among {} candidates: {:?}",
                text.source_letters,
                candidates.len(),
                solved.status()
            );
        }
        let solution = solved.get_solution();
        let chosen = solution
            .columns()
            .iter()
            .positions(|value| whole_number(*value) == 1)
            .map(|index| candidates[index]);

        let answers = order_by_source(chosen, &source)?;
        let answer_words: Vec<&str> = answers.iter().map(|word| word.word.as_str()).collect();
        let placement = place_letters(&answer_words, &text.quote_letters)?;
        Ok(AnswerChoice {
            answers: answer_words
                .iter()
                .map(|word| word.to_string())
                .zip(placement.indices)
                .collect(),
            crowded_letter_count: placement.crowded_letter_count,
        })
    }
}

// Poses the choice of answers among `candidates` as an integer program: one yes-or-no column per
// candidate, and rows that hold the chosen set to the puzzle's letters.
fn build_problem(
    source_counts: LetterSet,
    quote_counts: LetterSet,
    candidates: &[&AnswerWord],
) -> ColProblem {
    let mut problem = ColProblem::new();
    // The answers' first letters are the source's letters, repeats included: the source AYNRAND
    // takes exactly two answers that start with A.
    let mut initial_rows = LetterMap::<Option<Row>>::new();
    for (letter, count) in source_counts.iter().filter(|(_, count)| *count > 0) {
        initial_rows[letter] = Some(problem.add_row(count as f64..=count as f64));
    }
    // The answers use each of the quote's letters exactly as often as the quote does.
    let mut letter_rows = LetterMap::<Option<Row>>::new();
    for (letter, count) in quote_counts.iter().filter(|(_, count)| *count > 0) {
        letter_rows[letter] = Some(problem.add_row(count as f64..=count as f64));
    }

    for word in candidates {
        let initial_row = initial_rows[word.first_letter]
            .expect("every candidate should start with a source letter");
        let mut factors = vec![(initial_row, 1.0)];
        for (letter, count) in word.letters.iter().filter(|(_, count)| *count > 0) {
            let letter_row =
                letter_rows[letter].expect("every candidate should fit within the quote's letters");
            factors.push((letter_row, count as f64));
        }
        // A yes-or-no column whose cost is zero: every answer set that fits serves equally well, so
        // the solver keeps the first set it finds.
        problem.add_integer_column(0.0, 0..=1, factors);
    }
    problem
}

// Arranges `chosen` answers to follow the source's letters, so that answer `i` starts with source
// letter `i`.
fn order_by_source<'a>(
    chosen: impl IntoIterator<Item = &'a AnswerWord>,
    source: &[Letter],
) -> anyhow::Result<Vec<&'a AnswerWord>> {
    let mut by_first_letter = LetterMap::<VecDeque<&AnswerWord>>::new();
    for word in chosen {
        by_first_letter[word.first_letter].push_back(word);
    }
    source
        .iter()
        .map(|letter| {
            by_first_letter[*letter]
                .pop_front()
                .with_context(|| format!("no chosen answer is left to start with {letter}"))
        })
        .collect()
}

// Runs stage 2 on the puzzle numbered `puzzle_number`: chooses its answers and places their
// letters, writing `stage2.json`.
pub async fn add_answers(puzzle_number: usize, search: &Arc<AnswerSearch>) -> anyhow::Result<()> {
    let mut puzzle = Puzzle::read(puzzle_number, "stage1.json").await?;
    let text = PuzzleText::from_puzzle(&puzzle)
        .with_context(|| format!("while reading puzzle {puzzle_number}'s stage1.json"))?;
    let search = search.clone();
    let started = Instant::now();
    let choice = tokio::task::spawn_blocking(move || search.choose_answers(&text))
        .await
        .expect("the answer search should finish without panicking")
        .with_context(|| format!("while choosing answers for puzzle {puzzle_number}"))?;
    let elapsed = started.elapsed();
    println!(
        "Puzzle {puzzle_number}: answers in {elapsed:.1?}, {} crowded letters",
        choice.crowded_letter_count
    );
    let clues = choice
        .answers
        .into_iter()
        .map(|(answer, indices)| Clue {
            clue_tag: None,
            answer_letters: answer.to_uppercase(),
            answer,
            indices,
        })
        .collect();
    puzzle.clues = Some(clues);
    puzzle.write(puzzle_number, "stage2.json").await?;
    Ok(())
}
