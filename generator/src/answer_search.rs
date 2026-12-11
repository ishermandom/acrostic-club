// Stage 2's answer search by integer programming with HiGHS. For each puzzle, the solver chooses
// one answer per letter of the source, each starting with that letter, so that together the answers
// use every letter of the quote exactly once. The answers' letters are then placed across distinct
// quote words.
//
// Unlike a local search such as the annealing search, integer programming can prove that no answers
// fit a puzzle, rather than only failing to find them.
//
// Letters are mapped onto the quote after the answers are chosen, to avoid needlessly multiplying
// out the search space. Two rules keep that order from crowding letters into a quote word: Whenever
// possible, the chosen answers must at least naively leave room to spread each word's copies of a
// letter. When the chosen answers' letters crowd anyway, the search is retried.

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use acrostic_core::letter::{Letter, LetterMap, LetterSet};
use anyhow::{Context, anyhow, bail};
use highs::{ColProblem, HighsModelStatus, Sense, SolvedModel};
use itertools::Itertools;

use crate::answer_lexicon::{AnswerLexicon, AnswerWord};
use crate::highs_solver::{has_solution, make_deterministic, whole_number};
use crate::integer_program::Bound::{AtLeast, AtMost, Exactly};
use crate::letter_placement::{most_copies_in_one_word, place_letters};
use crate::puzzle::{Clue, Puzzle};
use crate::subset_problem::SubsetProblem;

// How many search nodes a solve may explore: about 3 times the most that any prototype puzzle's
// solve needed. A solve that runs out without answers counts as having none. Counting work rather
// than time keeps a puzzle's answers the same under any machine load.
const SEARCH_ALLOWANCE: i32 = 100_000;

// How long a solve may run before the search gives up on it as stuck, leaving the puzzle without
// answers. The clock is defense in depth against a solver hang, such as the presolve loop in HiGHS
// 1.16.0, and isn't expected to fire absent a HiGHS bug. The search allowance ends every other
// solve: at the slowest pace seen, 0.12 seconds per node, a solve that used its whole allowance
// would take about 3.3 hours.
const STUCK_LIMIT: Duration = Duration::from_secs(4 * 60 * 60);

// How many times the search chooses answers again when their letters crowd, each time excluding
// every answer set it already chose. Requiring room to spread leaves few puzzles that need a retry,
// so the retries cost little.
const PLACEMENT_RETRIES: usize = 3;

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

        // The first solve requires room to spread. When no answers leave that room, as when FUZZ
        // and ED are the only answers that fit the one-word quote FUZZED, the search solves again
        // without the rule.
        let requirements = [
            most_copies_in_one_word(&text.quote_letters),
            LetterSet::new(),
        ];
        for required_answer_counts in requirements {
            // Each answer set already chosen whose letters crowd.
            let mut excluded_sets: Vec<HashSet<&str>> = vec![];
            // The answers placed with the fewest crowded letters so far, kept for when no retry
            // finds answers that spread.
            let mut least_crowded: Option<AnswerChoice> = None;
            loop {
                let problem = build_problem(
                    source_counts,
                    quote_counts,
                    required_answer_counts,
                    &candidates,
                    &excluded_sets,
                );
                let chosen = match solve(problem)? {
                    SolveOutcome::Chosen(indices) => indices,
                    // The allowance stops only a solve that has gone wrong, so the search reports
                    // it rather than keeping or trying other answers.
                    SolveOutcome::SearchRanOut => bail!(
                        "the search ran out after {SEARCH_ALLOWANCE} nodes without finding answers \
                         for the source {:?} among {} candidates",
                        text.source_letters,
                        candidates.len()
                    ),
                    // After a solve that finds no answers, the search keeps the least crowded
                    // answers so far, or moves on to the next requirement when it has none.
                    SolveOutcome::NoneExist => break,
                };
                let choice = place_answers(&chosen, &candidates, &source, &text.quote_letters)?;
                let is_spread = choice.crowded_letter_count == 0;
                let is_least_crowded = least_crowded
                    .as_ref()
                    .is_none_or(|least| choice.crowded_letter_count < least.crowded_letter_count);
                if is_least_crowded {
                    least_crowded = Some(choice);
                }
                if is_spread || excluded_sets.len() == PLACEMENT_RETRIES {
                    break;
                }
                let chosen_words = chosen.iter().map(|&index| candidates[index].word.as_str());
                excluded_sets.push(chosen_words.collect());
            }
            if let Some(choice) = least_crowded {
                return Ok(choice);
            }
        }
        bail!(
            "no answers exist for the source {:?} among {} candidates",
            text.source_letters,
            candidates.len()
        )
    }
}

// Poses the choice of answers among `candidates` as an integer program. `required_answer_counts`
// gives the fewest answers that must contain each letter, and `excluded_sets` holds answer sets to
// rule out.
fn build_problem(
    source_counts: LetterSet,
    quote_counts: LetterSet,
    required_answer_counts: LetterSet,
    candidates: &[&AnswerWord],
    excluded_sets: &[HashSet<&str>],
) -> ColProblem {
    let mut problem = SubsetProblem::new(candidates.iter().copied());

    // The answers' first letters are the source's letters, repeats included: the source AYNRAND
    // takes exactly two answers that start with A.
    for (letter, count) in source_counts.iter().filter(|(_, count)| *count > 0) {
        problem.require_count(Exactly(count), |word| word.first_letter == letter);
    }

    // The answers use each of the quote's letters exactly as often as the quote does.
    for (letter, count) in quote_counts.iter().filter(|(_, count)| *count > 0) {
        problem.require_sum(Exactly(count), |word| word.letters[letter]);
    }

    // At least `required_answer_counts[letter]` answers contain each letter. With the counts set to
    // the most copies of each letter in one quote word, the rule leaves room to spread each word's
    // letters across different answers: FUZZED holds Z twice, so two answers must contain Z.
    //
    // Without the rule, the search could choose answers that no placement can spread, such as
    // BLIZZARD for a quote whose only Z's are the two in FUZZED: both of BLIZZARD's Z's would have
    // to go into FUZZED.
    //
    // Counts below 2 take no requirement, since matching the quote's letters already puts each of
    // them into some answer.
    for (letter, count) in required_answer_counts
        .iter()
        .filter(|(_, count)| *count >= 2)
    {
        problem.require_count(AtLeast(count), |word| word.letters[letter] > 0);
    }

    // Each excluded set loses at least one of its answers.
    for set in excluded_sets {
        problem.require_count(AtMost(set.len() - 1), |word| {
            set.contains(word.word.as_str())
        });
    }
    problem.into_highs_problem()
}

// What one solve found.
enum SolveOutcome {
    // The indices of the candidates chosen as answers.
    Chosen(Vec<usize>),
    // The solver proved that no set of candidates fits the puzzle.
    NoneExist,
    // The solve explored its whole search allowance without finding answers, which proves nothing
    // about whether answers exist.
    SearchRanOut,
}

// Solves `problem` on a thread of its own, within `SEARCH_ALLOWANCE`, and gives up on the solve as
// stuck after `STUCK_LIMIT`. The clock runs outside HiGHS, since HiGHS's own `time_limit` goes
// unchecked in some loops, such as the presolve loop that hangs HiGHS 1.16.0. HiGHS can't be
// interrupted from outside either, so a stuck solve's thread keeps a core busy while the rest of
// the run goes on, and ends when the process exits at the end of the run.
fn solve(problem: ColProblem) -> anyhow::Result<SolveOutcome> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut model = problem.optimise(Sense::Minimise);
        make_deterministic(&mut model);
        model.set_option("mip_max_nodes", SEARCH_ALLOWANCE);
        let solved = model.solve();
        // The receiver is gone only when it gave up on this solve as stuck, so there's no one to
        // tell.
        sender.send(read_outcome(&solved)).ok();
    });
    match receiver.recv_timeout(STUCK_LIMIT) {
        Ok(outcome) => outcome,
        Err(RecvTimeoutError::Timeout) => bail!("the solve is stuck: it ran past {STUCK_LIMIT:?}"),
        // The thread reports its outcome before ending unless it panics, and the panic has already
        // printed its message.
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the solve's thread should report its outcome before ending")
        }
    }
}

// Reads what a finished solve found.
fn read_outcome(solved: &SolvedModel) -> anyhow::Result<SolveOutcome> {
    if has_solution(solved) {
        let chosen = solved
            .get_solution()
            .columns()
            .iter()
            .positions(|value| whole_number(*value) == 1)
            .collect();
        return Ok(SolveOutcome::Chosen(chosen));
    }
    match solved.status() {
        // A model with no columns, which no lexicon word suits, is empty to HiGHS, and the source's
        // letters still need answers that no column can supply.
        HighsModelStatus::Infeasible | HighsModelStatus::ModelEmpty => Ok(SolveOutcome::NoneExist),
        // HiGHS reports its node limit as a solution limit; the solve sets no other limit of that
        // kind.
        HighsModelStatus::ReachedSolutionLimit => Ok(SolveOutcome::SearchRanOut),
        status => bail!("the solver stopped without answers, reporting {status:?}"),
    }
}

// Orders the answers that `chosen` picks from `candidates` to follow the source's letters, and
// places their letters in `quote_letters`. `chosen` holds indices into `candidates`.
fn place_answers(
    chosen: &[usize],
    candidates: &[&AnswerWord],
    source: &[Letter],
    quote_letters: &str,
) -> anyhow::Result<AnswerChoice> {
    let answers = order_by_source(chosen, candidates, source)?;
    let answer_words: Vec<&str> = answers.iter().map(String::as_str).collect();
    let placement = place_letters(&answer_words, quote_letters)?;
    Ok(AnswerChoice {
        answers: answers.into_iter().zip(placement.indices).collect(),
        crowded_letter_count: placement.crowded_letter_count,
    })
}

// The words of the answers that `chosen` picks from `candidates`, arranged to follow the source's
// letters, so that answer `i` starts with source letter `i`. `chosen` holds indices into
// `candidates`.
fn order_by_source(
    chosen: &[usize],
    candidates: &[&AnswerWord],
    source: &[Letter],
) -> anyhow::Result<Vec<String>> {
    let mut by_first_letter = LetterMap::<VecDeque<&AnswerWord>>::new();
    for &index in chosen {
        let word = candidates[index];
        by_first_letter[word.first_letter].push_back(word);
    }
    source
        .iter()
        .map(|letter| {
            by_first_letter[*letter]
                .pop_front()
                .map(|word| word.word.clone())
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
