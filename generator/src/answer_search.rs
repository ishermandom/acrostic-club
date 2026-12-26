// Stage 2's answer search by integer programming with HiGHS. For each puzzle, the solver chooses
// one answer per letter of the source, each starting with that letter, so that together the answers
// use every letter of the quote exactly once. The answers also follow familiarity and liveliness
// rating distributions that roughly match those of New York Times acrostics, and stay within limits
// on inflected word forms, names, phrases, and short words. To keep a puzzle from repeating itself,
// the search never chooses two answers that share a root, such as OAFISH and OAFISHLY. Nor does it
// choose an answer that shares a root with the quote or source, unless that root is a small word
// such as THE.
//
// Three terms mark how far the choice has come: the lexicon holds entries, the entries that suit a
// puzzle are its candidates, and the candidates chosen are its answers.
//
// Unlike the annealing search, integer programming can prove that no answers fit a puzzle, rather
// than merely failing to find them. When no answers match a puzzle's rating distributions closely,
// the search progressively loosens the match.
//
// To save time, the solver first chooses among a shortlist: the candidates that have a price in
// `data/answer_prices.json`. An answer earns a price when enough of the puzzles that taught the
// prices use it, so the shortlisted candidates tend to fit. The solver turns to the rest only when
// it finds no answers on the shortlist.
//
// To keep the same few answers from recurring across puzzles, the search then swaps the solver's
// answers for ones that the puzzle favors (see `answer_scores.rs` and `answer_swaps.rs`). The swaps
// draw on every candidate, since the shortlist holds too few replacements.
//
// Letters are mapped onto the quote after the answers are chosen, to avoid needlessly multiplying
// out the search space. Two rules keep that order from crowding letters into a quote word: Whenever
// possible, the chosen answers must at least naively leave room to spread each quote word's copies
// of a letter. When the letters crowd anyway after the swaps, the search undoes the last swaps, as
// far back as it takes for the letters to spread.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::iter;
use std::sync::Arc;
use std::time::{Duration, Instant};

use acrostic_core::letter::{Letter, LetterMap, LetterSet};
use anyhow::{Context, anyhow, bail, ensure};
use itertools::Itertools;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_xorshift::XorShiftRng;

use crate::answer_lexicon::{AnswerLexicon, LexiconEntry, letters_of};
use crate::answer_scores::AnswerPrices;
use crate::answer_swaps::swap_answers;
use crate::integer_program::Bound::{AtLeast, AtMost, Between, Exactly};
use crate::integer_program::{SolveLimits, SolveOutcome};
use crate::letter_placement::{most_copies_in_one_word, place_first_that_spreads};
use crate::puzzle::{Clue, Puzzle};
use crate::quota::{AnswerKind, Quota};
use crate::subset_problem::SubsetProblem;
use crate::word_relations::WordRelations;

// Small words that an answer may share with the quote or source as a root, though never with
// another answer: a quote that holds THE and IN doesn't rule out ON THE OTHER HAND or INBOX. Nearly
// every quote holds some of these words, so without this exception a puzzle would lose about 1 in 8
// of the phrases that fit it.
const REPEATABLE_QUOTE_ROOTS: [&str; 7] = ["a", "an", "and", "in", "of", "the", "to"];

// How many search nodes a solve may explore: about 3 times the most that any prototype puzzle's
// solve needed. A solve that runs out fails the puzzle. Counting work rather than time keeps a
// puzzle's answers the same under any machine load.
const SEARCH_ALLOWANCE: i32 = 100_000;

// How long a solve may run before the search gives up on it as stuck, leaving the puzzle without
// answers. The clock is defense in depth against a solver hang, such as the presolve loop in HiGHS
// 1.16.0, and isn't expected to fire absent a HiGHS bug. The search allowance ends every other
// solve: at the slowest pace seen, 0.12 seconds per node, a solve that used its whole allowance
// would take about 3.3 hours.
const STUCK_LIMIT: Duration = Duration::from_secs(4 * 60 * 60);

// The most inflected forms, such as plurals and past tenses, that one puzzle's answers may hold.
// Inflected forms use up common letters but are a bit dull as answers. The New York Times'
// acrostics use a median of 1 inflected form per puzzle. Enforce that as a limit for our generated
// puzzles as well.
const INFLECTED_FORM_CAP: usize = 1;

// The most names, such as BEYONCE or BOSTON, that one puzzle's answers may hold. Some names make
// lively answers, but many date quickly, and left free they crowd in. The New York Times' acrostics
// use a median of 2 names per puzzle.
const NAME_CAP: usize = 2;

// The most phrases, such as ICE CREAM, that one puzzle's answers may hold. Phrases make lively
// answers, and choosing among them as well keeps the search from leaning on the same few answers in
// every puzzle. The search tends to use as many as it may, so the cap keeps most of a puzzle's
// answers single words. The New York Times' acrostics use a median of 5 phrases per puzzle.
const PHRASE_CAP: usize = 5;

// How short a puzzle's answers may be.
#[derive(Clone, Copy, Debug)]
pub struct LengthLimits {
    // The fewest letters that any answer may have.
    pub shortest_answer: usize,
    // The most answers of fewer than 6 letters, such as GLOBE, that one puzzle may hold.
    pub short_answer_cap: usize,
}

// Short answers give the search more entries to choose from, but the New York Times' acrostics use
// them sparingly: a median of 1 answer of fewer than 6 letters per puzzle, and almost never one of
// fewer than 4.
const LENGTH_LIMITS: LengthLimits = LengthLimits {
    shortest_answer: 4,
    short_answer_cap: 1,
};

// The share of New York Times acrostic answers at one rating.
struct RatingShare {
    rating: u8,
    share: f64,
}

// How often each liveliness rating occurs among New York Times acrostic answers: 34.5% of them rate
// 5, for example. Each puzzle uses these shares to draw how many of its answers should take each
// rating, so that plain answers carry most of a puzzle and an occasional very lively one stands
// out.
#[rustfmt::skip]
const LIVELINESS_SHARES: [RatingShare; 5] = [
    RatingShare { rating: 3, share: 0.116 },
    RatingShare { rating: 4, share: 0.291 },
    RatingShare { rating: 5, share: 0.345 },
    RatingShare { rating: 6, share: 0.227 },
    RatingShare { rating: 7, share: 0.021 },
];

// The same for familiarity.
#[rustfmt::skip]
const FAMILIARITY_SHARES: [RatingShare; 5] = [
    RatingShare { rating: 3, share: 0.08 },
    RatingShare { rating: 4, share: 0.13 },
    RatingShare { rating: 5, share: 0.26 },
    RatingShare { rating: 6, share: 0.35 },
    RatingShare { rating: 7, share: 0.18 },
];

// How many of a puzzle's answers should take each familiarity rating and each liveliness rating,
// drawn for the puzzle from the shares above. For 20 answers, the liveliness targets might read
// `{3: 2, 4: 6, 5: 7, 6: 5, 7: 0}`: two answers rated 3, six rated 4, and so on.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct RatingTargets {
    pub liveliness: BTreeMap<u8, usize>,
    pub familiarity: BTreeMap<u8, usize>,
}

impl RatingTargets {
    // Draws the targets for a puzzle of `answer_count` answers. The puzzle's number seeds the draw,
    // so the puzzle draws the same targets on every run.
    pub fn draw(puzzle_number: usize, answer_count: usize) -> Self {
        let mut rng = XorShiftRng::seed_from_u64(puzzle_number as u64);
        Self {
            liveliness: draw_rating_targets(&mut rng, &LIVELINESS_SHARES, answer_count),
            familiarity: draw_rating_targets(&mut rng, &FAMILIARITY_SHARES, answer_count),
        }
    }
}

// Draws a rating for each of `answer_count` answers, weighted by `shares`, and counts how many
// answers drew each rating. A rating that no answer drew keeps a target of 0, which limits how many
// answers may take it.
fn draw_rating_targets(
    rng: &mut impl Rng,
    shares: &[RatingShare],
    answer_count: usize,
) -> BTreeMap<u8, usize> {
    let mut targets: BTreeMap<u8, usize> = shares
        .iter()
        .map(|rating_share| (rating_share.rating, 0))
        .collect();
    for _ in 0..answer_count {
        let drawn = shares
            .choose_weighted(rng, |rating_share| rating_share.share)
            .expect("the shares should be positive");
        let target = targets
            .get_mut(&drawn.rating)
            .expect("the targets should hold every rating in `shares`");
        *target += 1;
    }
    targets
}

// How far the number of answers at each rating may stray from its rating target. At `Within(1)`, a
// target of 5 answers allows 4 to 6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountRange {
    // The number of answers at each rating lies within this many of its target.
    Within(usize),
    // Any number of answers may take each rating: the rating targets are ignored, as a fallback.
    Unbounded,
}

// The count ranges in the order the search tries them, progressively wider. The last ignores the
// rating targets entirely, as a fallback.
const COUNT_RANGES: [CountRange; 4] = [
    CountRange::Within(1),
    CountRange::Within(2),
    CountRange::Within(3),
    CountRange::Unbounded,
];

impl fmt::Display for CountRange {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CountRange::Within(range) => {
                write!(formatter, "rating counts within {range} of their targets")
            }
            CountRange::Unbounded => write!(formatter, "rating targets ignored"),
        }
    }
}

// One step of the search: which candidates the solver chooses among, whether the answers must leave
// room to spread their letters, and how far they may stray from their rating targets.
#[derive(Clone, Copy, Debug)]
struct SearchStep {
    // Whether the solver chooses among the shortlist, rather than among every candidate.
    uses_shortlist: bool,
    requires_room_to_spread: bool,
    count_range: CountRange,
}

impl fmt::Display for SearchStep {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        let spreading = if self.requires_room_to_spread {
            "room to spread required"
        } else {
            "room to spread not required"
        };
        let candidates = if self.uses_shortlist {
            "the shortlist"
        } else {
            "every candidate"
        };
        write!(
            formatter,
            "{}, {spreading}, choosing among {candidates}",
            self.count_range
        )
    }
}

// The steps in the order the search tries them: the strictest rules among the shortlist, then every
// candidate under every count range with room to spread, then every candidate under every count
// range without it. A puzzle tries every candidate before it loosens a rule, since trying them
// costs only time. It widens its count ranges before it gives up room to spread: people solving the
// puzzle can see crowded letters, but would hardly notice a rating target missed by 2 or 3 answers.
fn search_steps() -> impl Iterator<Item = SearchStep> {
    let shortlist_step = SearchStep {
        uses_shortlist: true,
        requires_room_to_spread: true,
        count_range: COUNT_RANGES[0],
    };
    let every_candidate_steps = [true, false]
        .into_iter()
        .cartesian_product(COUNT_RANGES)
        .map(|(requires_room_to_spread, count_range)| SearchStep {
            uses_shortlist: false,
            requires_room_to_spread,
            count_range,
        });
    iter::once(shortlist_step).chain(every_candidate_steps)
}

// The search's first step, with its strictest rules, where nearly every puzzle finds its answers.
fn first_step() -> SearchStep {
    search_steps()
        .next()
        .expect("the search should have at least one step")
}

// The parts of a puzzle that its answers depend on.
pub struct PuzzleText {
    // The quote as the solved puzzle shows it, as in `"I started my life"`. Stage 0 has repaired
    // its garbled characters and restored its lost spaces. Accented letters and curly quotation
    // marks remain.
    pub quote: String,
    // The source, as in `"Ayn Rand"`. Stage 0 has repaired its characters in the same way, but
    // doesn't look for lost spaces in a source.
    pub source: String,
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
            quote: puzzle.quote.clone(),
            source: puzzle.source.clone(),
            quote_letters,
            source_letters,
        })
    }
}

// A puzzle's constraints, computed once per puzzle.
struct PuzzleConstraints {
    // The source's letters, one per answer, in order.
    source: Vec<Letter>,
    source_counts: LetterSet,
    quote_counts: LetterSet,
    // For each letter, the most copies of it in any one quote word. Leaving room to spread needs at
    // least that many answers to contain the letter.
    most_copies_in_one_word: LetterSet,
    rating_targets: RatingTargets,
    length_limits: LengthLimits,
}

impl PuzzleConstraints {
    // Computes the constraints for the puzzle numbered `puzzle_number` with `text`, whose answers
    // stay within `length_limits`.
    fn new(
        puzzle_number: usize,
        text: &PuzzleText,
        length_limits: LengthLimits,
    ) -> anyhow::Result<Self> {
        let source = text
            .source_letters
            .bytes()
            .map(|byte| {
                Letter::new(byte).map_err(|byte| anyhow!("`source_letters` holds {byte:?}"))
            })
            .collect::<anyhow::Result<Vec<Letter>>>()?;
        Ok(Self {
            source_counts: source.iter().copied().collect(),
            quote_counts: LetterSet::from_text(&text.quote_letters),
            most_copies_in_one_word: most_copies_in_one_word(&text.quote_letters),
            rating_targets: RatingTargets::draw(puzzle_number, source.len()),
            source,
            length_limits,
        })
    }
}

// A puzzle's answers, with their letters placed.
#[derive(Debug)]
pub struct AnswerChoice {
    // The answers in the source's order, each as its file spells it and paired with the cells its
    // letters fill, in spelling order. A cell is an index into `quote_letters`. For example, the
    // quote letters `"AB LU MT OT NE DR"` pair each letter of ALMOND with a letter of BUTTER, and
    // ALMOND is stored as `("almond", [0, 3, 6, 9, 12, 15])`.
    pub answers: Vec<(String, Vec<usize>)>,
    // How closely the answers meet their rating targets: `Within(1)` unless no answers come that
    // close.
    pub count_range: CountRange,
    // How many letters are crowded: placed in a quote word that already holds a letter of the same
    // answer. Zero means every answer's letters went to distinct quote words. Placing the answers
    // FUZZ and ED into the one-word quote FUZZED crowds 4 letters: every letter after each answer's
    // first.
    pub crowded_letter_count: usize,
}

impl AnswerChoice {
    // How the answers fall short: by missing their rating targets by more than the narrowest count
    // range allows, or by crowding letters. For example,
    // `["rating counts within 2 of their targets", "3 crowded letters"]`. Answers that do neither
    // have no shortfalls.
    pub fn shortfalls(&self) -> Vec<String> {
        let mut shortfalls = vec![];
        if self.count_range != COUNT_RANGES[0] {
            shortfalls.push(self.count_range.to_string());
        }
        if self.crowded_letter_count > 0 {
            shortfalls.push(format!("{} crowded letters", self.crowded_letter_count));
        }
        shortfalls
    }
}

// The answer search, holding the data it shares across puzzles.
pub struct AnswerSearch {
    lexicon: AnswerLexicon,
    // Gives the roots of the words in each puzzle's quote and source.
    word_relations: WordRelations,
    prices: AnswerPrices,
    length_limits: LengthLimits,
}

impl AnswerSearch {
    // Reads the lexicon, the phrase list, and the word relations from `data/`, and holds each
    // puzzle's answers to `LENGTH_LIMITS`.
    pub async fn load(prices: AnswerPrices) -> anyhow::Result<Self> {
        let word_relations = WordRelations::load().await?;
        let lexicon = AnswerLexicon::load(&word_relations).await?;
        Ok(Self::new(lexicon, word_relations, prices, LENGTH_LIMITS))
    }

    // A search among the entries of `lexicon`, which holds each puzzle's answers to
    // `length_limits`.
    pub fn new(
        lexicon: AnswerLexicon,
        word_relations: WordRelations,
        prices: AnswerPrices,
        length_limits: LengthLimits,
    ) -> Self {
        Self {
            lexicon,
            word_relations,
            prices,
            length_limits,
        }
    }

    // Chooses answers for the puzzle, and places their letters. The puzzle's number seeds every
    // random draw.
    pub fn choose_answers(
        &self,
        puzzle_number: usize,
        text: &PuzzleText,
    ) -> anyhow::Result<AnswerChoice> {
        let constraints = PuzzleConstraints::new(puzzle_number, text, self.length_limits)?;
        let mut candidates = self.find_candidates(&constraints, text);
        // The rating targets cover ratings 3 to 7. The floors and the lexicon's scale of 1 to 7
        // should keep every candidate within that span, since a candidate rated outside it would
        // escape the targets unchecked.
        let rating_targets = &constraints.rating_targets;
        let candidate_without_target = candidates.iter().find(|entry| {
            !rating_targets.liveliness.contains_key(&entry.liveliness)
                || !rating_targets.familiarity.contains_key(&entry.familiarity)
        });
        if let Some(entry) = candidate_without_target {
            bail!(
                "{:?} has a rating that no rating target covers: familiarity {}, liveliness {}",
                entry.spelling,
                entry.familiarity,
                entry.liveliness
            );
        }

        // Puts the shortlist first, so that the solver can choose among just the start of the list,
        // while the swaps draw on all of it.
        let is_shortlisted = |candidate: &LexiconEntry| self.prices.has_price(&candidate.spelling);
        candidates.sort_by_cached_key(|candidate| !is_shortlisted(candidate));
        let shortlist_length = candidates.partition_point(|candidate| is_shortlisted(candidate));

        let scores = score_candidates(&candidates, &self.prices, puzzle_number);
        for step in search_steps() {
            let solver_candidate_count = if step.uses_shortlist {
                shortlist_length
            } else {
                candidates.len()
            };
            let choice = choose_at_step(
                &constraints,
                text,
                step,
                &candidates,
                solver_candidate_count,
                &scores,
                puzzle_number,
            )?;
            if let Some(choice) = choice {
                return Ok(choice);
            }
        }
        bail!(
            "no answers exist for the source {:?} among {} candidates",
            text.source_letters,
            candidates.len()
        )
    }

    // The entries that suit the puzzle: they start with a source letter, fit within the quote's
    // letters, have enough letters, and share no root with the quote or source, apart from
    // `REPEATABLE_QUOTE_ROOTS`.
    fn find_candidates(
        &self,
        constraints: &PuzzleConstraints,
        text: &PuzzleText,
    ) -> Vec<&LexiconEntry> {
        // The roots that no answer may have.
        let text_roots: BTreeSet<String> = [&text.quote, &text.source]
            .into_iter()
            .flat_map(|written_text| self.word_relations.roots_of_text(written_text))
            .filter(|root| !REPEATABLE_QUOTE_ROOTS.contains(&root.as_str()))
            .collect();
        self.lexicon
            .entries()
            .iter()
            .filter(|entry| constraints.source_counts[entry.first_letter] > 0)
            .filter(|entry| entry.letters.is_subset(constraints.quote_counts))
            .filter(|entry| entry.letters.count() >= self.length_limits.shortest_answer)
            .filter(|entry| entry.roots.is_disjoint(&text_roots))
            .collect()
    }

    // Takes `answers` that `choose_answers` chose for the puzzle, and swaps them for ones that
    // score higher. The answers must have no shortfalls, so that they meet the quotas of the
    // search's first step.
    //
    // This is for price learning, which goes in rounds. `prices` replace the search's own, since
    // each round changes them. `draw_number` replaces the puzzle's number in scoring and swapping,
    // so that each round can draw the puzzle's preferences afresh. The puzzle's own number still
    // decides its rating targets.
    pub fn swap_existing_answers(
        &self,
        puzzle_number: usize,
        text: &PuzzleText,
        answers: &[String],
        prices: &AnswerPrices,
        draw_number: usize,
    ) -> anyhow::Result<Vec<String>> {
        let constraints = PuzzleConstraints::new(puzzle_number, text, self.length_limits)?;
        let candidates = self.find_candidates(&constraints, text);
        let quotas = list_quotas(&constraints, first_step());
        let chosen: Vec<usize> = candidates
            .iter()
            .positions(|candidate| answers.contains(&candidate.spelling))
            .collect();
        ensure!(
            chosen.len() == answers.len(),
            "some of the answers {answers:?} aren't candidates for the puzzle"
        );
        let scores = score_candidates(&candidates, prices, draw_number);
        let answer_sets = swap_answers(&chosen, &candidates, &scores, &quotas, draw_number);
        // Letters crowd too rarely to matter for the prices, so nothing checks that they spread.
        let highest_scoring = answer_sets
            .last()
            .expect("the swaps should return at least the starting answers");
        Ok(highest_scoring
            .iter()
            .map(|&index| candidates[index].spelling.clone())
            .collect())
    }
}

// Each candidate's score at `prices`, for the puzzle numbered `puzzle_number`.
fn score_candidates(
    candidates: &[&LexiconEntry],
    prices: &AnswerPrices,
    puzzle_number: usize,
) -> Vec<f64> {
    candidates
        .iter()
        .map(|candidate| prices.score(puzzle_number, &candidate.spelling))
        .collect()
}

// Has the solver choose answers at `step` among the first `solver_candidate_count` of `candidates`,
// then swaps those answers for any of `candidates` that score higher in `scores`. Returns `None`
// when no answers exist at the step.
//
// At best, the quotas leave room to spread the letters, which doesn't always mean that the letters
// can spread. So this takes the highest-scoring answers along the way whose letters do spread, or
// if none do, the least crowded.
fn choose_at_step(
    constraints: &PuzzleConstraints,
    text: &PuzzleText,
    step: SearchStep,
    candidates: &[&LexiconEntry],
    solver_candidate_count: usize,
    scores: &[f64],
    puzzle_number: usize,
) -> anyhow::Result<Option<AnswerChoice>> {
    let solver_candidates = &candidates[..solver_candidate_count];
    let quotas = list_quotas(constraints, step);
    let solver_answers = match solve_for_answers(constraints, &quotas, solver_candidates)? {
        SolveOutcome::Found(indices) => indices,
        SolveOutcome::NoneExist => return Ok(None),
        // The allowance stops only a solve that has gone wrong, so the search reports it rather
        // than trying the next step.
        SolveOutcome::SearchRanOut => bail!(
            "the search ran out after {SEARCH_ALLOWANCE} nodes without finding answers for the \
             source {:?} among {} candidates, at the step with {step}",
            text.source_letters,
            solver_candidates.len()
        ),
    };
    // The sets of answers along the way, from the highest score to the lowest.
    let answer_sets = swap_answers(&solver_answers, candidates, scores, &quotas, puzzle_number)
        .iter()
        .rev()
        .map(|answers| order_by_source(answers, candidates, &constraints.source))
        .collect::<anyhow::Result<Vec<Vec<String>>>>()?;
    let (answers, placement) = place_first_that_spreads(answer_sets, &text.quote_letters)?;
    Ok(Some(AnswerChoice {
        answers: answers.into_iter().zip(placement.indices).collect(),
        count_range: step.count_range,
        crowded_letter_count: placement.crowded_letter_count,
    }))
}

// The quotas that a puzzle's answers must meet at `step`, which both the solver and the swaps keep
// to.
fn list_quotas(constraints: &PuzzleConstraints, step: SearchStep) -> Vec<Quota> {
    let short_answer_cap = constraints.length_limits.short_answer_cap;
    let mut quotas = vec![
        Quota {
            kind: AnswerKind::InflectedForm,
            bound: AtMost(INFLECTED_FORM_CAP),
        },
        Quota {
            kind: AnswerKind::Name,
            bound: AtMost(NAME_CAP),
        },
        Quota {
            kind: AnswerKind::Phrase,
            bound: AtMost(PHRASE_CAP),
        },
        Quota {
            kind: AnswerKind::Short,
            bound: AtMost(short_answer_cap),
        },
    ];

    // At the steps that require room to spread: when a quote word holds a letter more than once, at
    // least that many answers must contain the letter. FUZZED holds two Z's, so two answers must
    // contain Z, and each can place one Z in FUZZED.
    //
    // Without this quota, the search could choose answers that no placement can spread, such as
    // BLIZZARD for a quote whose only Z's are the two in FUZZED: both of BLIZZARD's Z's would have
    // to go into FUZZED.
    //
    // Counts below 2 need no quota, since matching the quote's letters already puts each of them
    // into some answer.
    if step.requires_room_to_spread {
        for (letter, count) in constraints
            .most_copies_in_one_word
            .iter()
            .filter(|(_, count)| *count >= 2)
        {
            quotas.push(Quota {
                kind: AnswerKind::WithLetter(letter),
                bound: AtLeast(count),
            });
        }
    }

    // For each rating, the number of answers with that rating must lie within the step's count
    // range around its target: with a target of 5 and a range of 1, 4 to 6 answers must take the
    // rating. An `Unbounded` range sets no quota.
    if let CountRange::Within(range) = step.count_range {
        let within_range = |target: usize| Between(target.saturating_sub(range), target + range);
        let RatingTargets {
            liveliness,
            familiarity,
        } = &constraints.rating_targets;
        for (&rating, &target) in liveliness {
            quotas.push(Quota {
                kind: AnswerKind::WithLiveliness(rating),
                bound: within_range(target),
            });
        }
        for (&rating, &target) in familiarity {
            quotas.push(Quota {
                kind: AnswerKind::WithFamiliarity(rating),
                bound: within_range(target),
            });
        }
    }
    quotas
}

// Has the solver choose answers among `candidates` that meet `quotas`. Finds the answers' indices
// in `candidates`.
fn solve_for_answers(
    constraints: &PuzzleConstraints,
    quotas: &[Quota],
    candidates: &[&LexiconEntry],
) -> anyhow::Result<SolveOutcome<Vec<usize>>> {
    let mut problem = SubsetProblem::new(candidates.iter().copied());

    // The answers' first letters are the source's letters, repeats included: the source AYNRAND
    // takes exactly two answers that start with A.
    let source_counts = constraints.source_counts;
    for (letter, count) in source_counts.iter().filter(|(_, count)| *count > 0) {
        problem.require_count(Exactly(count), |entry| entry.first_letter == letter);
    }

    // The answers use each of the quote's letters exactly as often as the quote does.
    let quote_counts = constraints.quote_counts;
    for (letter, count) in quote_counts.iter().filter(|(_, count)| *count > 0) {
        problem.require_sum(Exactly(count), |entry| entry.letters[letter]);
    }

    for quota in quotas {
        problem.require_count(quota.bound, |entry| quota.kind.includes(entry));
    }

    // No two answers share a root. In a trial, adding the rule for a root only once the answers
    // repeated it was slower overall, since half the puzzles then needed extra solves.
    problem.require_at_most_one_per_group(|entry| &entry.roots);
    problem.solve_within(SolveLimits {
        node_limit: SEARCH_ALLOWANCE,
        time_limit: STUCK_LIMIT,
    })
}

// The spellings of the answers that `chosen` picks from `candidates`, arranged to follow the
// source's letters, so that answer `i` starts with source letter `i`. `chosen` holds indices into
// `candidates`.
fn order_by_source(
    chosen: &[usize],
    candidates: &[&LexiconEntry],
    source: &[Letter],
) -> anyhow::Result<Vec<String>> {
    let mut by_first_letter = LetterMap::<VecDeque<&LexiconEntry>>::new();
    for &index in chosen {
        let answer = candidates[index];
        by_first_letter[answer.first_letter].push_back(answer);
    }
    source
        .iter()
        .map(|letter| {
            by_first_letter[*letter]
                .pop_front()
                .map(|answer| answer.spelling.clone())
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
    let choice = tokio::task::spawn_blocking(move || search.choose_answers(puzzle_number, &text))
        .await
        .expect("the answer search should finish without panicking")
        .with_context(|| format!("while choosing answers for puzzle {puzzle_number}"))?;
    let elapsed = started.elapsed();
    // A puzzle whose answers miss their rating targets widely or crowd letters is worth a look, so
    // its log line names those shortfalls.
    let shortfalls = choice.shortfalls();
    let shortfall_note = if shortfalls.is_empty() {
        String::new()
    } else {
        format!(", with {}", shortfalls.join(" and "))
    };
    println!("Puzzle {puzzle_number}: answers in {elapsed:.1?}{shortfall_note}");
    let clues = choice
        .answers
        .into_iter()
        .map(|(answer, indices)| Clue {
            clue_tag: None,
            answer_letters: letters_of(&answer),
            answer,
            indices,
        })
        .collect();
    puzzle.clues = Some(clues);
    puzzle.write(puzzle_number, "stage2.json").await?;
    Ok(())
}
