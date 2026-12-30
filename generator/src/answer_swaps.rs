// Once the solver has found answers that fit a puzzle, swaps them for ones that score higher.
//
// Each round picks four of the answers at random and looks for the highest-scoring four that could
// replace them: answers that start with the same letters, use exactly the same letters between
// them, and meet the puzzle's quotas. Swapping one answer at a time would rarely work, since few
// answers are anagrams of each other; but four answers can share their letters out in a great many
// ways. In trials, swapping five or six at a time was slower and scored no higher.
//
// To search those ways quickly, a round splits the four answers in half. For each half, it lists
// the pairs of replacements that could score high enough. Then, for each pair listed for the first
// half, it looks up the second half's pairs that use up exactly the letters left over.

use std::collections::HashSet;

use acrostic_core::letter::{LetterMap, LetterSet};
use itertools::Itertools;
use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_xorshift::XorShiftRng;

use crate::answer_lexicon::LexiconEntry;
use crate::quota::Quota;
use crate::stable_hash::stable_hash;

// How many times to pick four answers and look for replacements. In a trial, four times as many
// rounds left just as many answers recurring across puzzles.
const ROUNDS: usize = 1000;

// How many replacements to consider for each answer, starting from the highest-scoring. The limit
// keeps a round quick when thousands of candidates fit. In a trial, a limit of 3,000 scored no
// higher.
const REPLACEMENT_LIMIT: usize = 600;

// Two candidates that could replace two of a puzzle's answers.
struct Pair {
    // The letters that the two use between them.
    letters: LetterSet,
    // The sum of the two scores.
    score: f64,
    // The two as indices into the candidates.
    candidates: [usize; 2],
}

// Swaps the answers in `chosen` for higher-scoring ones. Returns every set of answers along the
// way, starting with `chosen` itself. Each set scores higher than the one before, so the last
// scores highest.
//
// The sets hold indices into `candidates`, and `scores` holds each candidate's score. The answers
// in `chosen` must meet `quotas` and share no root, and the swaps keep to the same rules.
// `puzzle_number` seeds the random draws.
pub fn swap_answers(
    chosen: &[usize],
    candidates: &[&LexiconEntry],
    scores: &[f64],
    quotas: &[Quota],
    puzzle_number: usize,
) -> Vec<Vec<usize>> {
    let mut answers = chosen.to_vec();
    let mut answer_sets = vec![chosen.to_vec()];
    // The candidates that start with each letter, from the highest score to the lowest. Ties go to
    // the first in the list, so that the order never varies.
    let mut ranked_by_first_letter = LetterMap::<Vec<usize>>::new();
    let ranked = (0..candidates.len()).sorted_by(|&left, &right| {
        scores[right]
            .total_cmp(&scores[left])
            .then(left.cmp(&right))
    });
    for index in ranked {
        ranked_by_first_letter[candidates[index].first_letter].push(index);
    }

    let mut rng = XorShiftRng::seed_from_u64(stable_hash(&format!("swaps:{puzzle_number}")));
    for _ in 0..ROUNDS {
        answers.shuffle(&mut rng);
        let Some((outgoing, kept)) = answers.split_first_chunk::<4>() else {
            // A puzzle of fewer than four answers has no four to swap.
            break;
        };
        let incoming = find_better_four(
            outgoing,
            kept,
            candidates,
            &ranked_by_first_letter,
            scores,
            quotas,
        );
        if let Some(incoming) = incoming {
            answers[..4].copy_from_slice(&incoming);
            // The shuffles leave the answers in a random order. Record them in the candidates'
            // order, as the solver returns them.
            answer_sets.push(answers.iter().copied().sorted().collect());
        }
    }
    answer_sets
}

// The highest-scoring four candidates that can replace `outgoing` in a puzzle that keeps the
// answers in `kept`, or `None` when no four score higher than `outgoing`. Considers only the best
// `REPLACEMENT_LIMIT` replacements for each answer.
fn find_better_four(
    outgoing: &[usize; 4],
    kept: &[usize],
    candidates: &[&LexiconEntry],
    ranked_by_first_letter: &LetterMap<Vec<usize>>,
    scores: &[f64],
    quotas: &[Quota],
) -> Option<[usize; 4]> {
    let kept_answers: Vec<&LexiconEntry> = kept.iter().map(|&index| candidates[index]).collect();
    let kept_roots: HashSet<&String> = kept_answers
        .iter()
        .flat_map(|answer| &answer.roots)
        .collect();
    // The quotas that the kept answers already fill, which rule out every candidate of their kinds.
    let full_quotas: Vec<&Quota> = quotas
        .iter()
        .filter(|quota| quota.is_full(&kept_answers))
        .collect();
    // The letters that the four replacements must use up between them.
    let freed_letters = outgoing.iter().fold(LetterSet::new(), |total, &index| {
        total + candidates[index].letters
    });

    // The candidates that could replace `answer`, from the highest score to the lowest.
    let find_replacements = |answer: usize| -> Vec<usize> {
        ranked_by_first_letter[candidates[answer].first_letter]
            .iter()
            .copied()
            .filter(|&index| {
                let entry = candidates[index];
                entry.letters.is_subset(freed_letters)
                    && entry.roots.iter().all(|root| !kept_roots.contains(root))
                    && !full_quotas.iter().any(|quota| quota.kind.includes(entry))
            })
            .take(REPLACEMENT_LIMIT)
            .collect()
    };
    let front_half = [outgoing[0], outgoing[1]].map(find_replacements);
    let back_half = [outgoing[2], outgoing[3]].map(find_replacements);

    // Lists only the pairs that could belong to a four that outscores `outgoing`. For example, when
    // `outgoing` scores 2 and no back pair can score more than 1.2, a front pair must beat 0.8.
    let outgoing_score: f64 = outgoing.iter().map(|&index| scores[index]).sum();
    let front_pairs = find_pairs(
        &front_half,
        outgoing_score - best_pair_score(&back_half, scores),
        freed_letters,
        candidates,
        scores,
    );
    let back_pairs = find_pairs(
        &back_half,
        outgoing_score - best_pair_score(&front_half, scores),
        freed_letters,
        candidates,
        scores,
    );

    // Matches each front pair with the back pairs that use up exactly the letters left over, and
    // keeps the match with the highest score.
    let back_pairs_by_letters = back_pairs
        .into_iter()
        .into_group_map_by(|pair| pair.letters);
    let mut best_score = outgoing_score;
    let mut best_four = None;
    for front in &front_pairs {
        let remaining_letters = freed_letters - front.letters;
        for back in back_pairs_by_letters
            .get(&remaining_letters)
            .into_iter()
            .flatten()
        {
            let score = front.score + back.score;
            if score <= best_score {
                continue;
            }
            let [first, second] = front.candidates;
            let [third, fourth] = back.candidates;
            let four = [first, second, third, fourth];
            let mut answers = kept_answers.clone();
            answers.extend(four.map(|index| candidates[index]));
            if can_appear_together(&answers, quotas) {
                best_score = score;
                best_four = Some(four);
            }
        }
    }
    best_four
}

// The highest score that a pair could have if it took one candidate from each list in
// `replacements`. Each list runs from the highest score to the lowest, so that pair would take the
// first candidate of each.
fn best_pair_score(replacements: &[Vec<usize>; 2], scores: &[f64]) -> f64 {
    replacements
        .iter()
        .map(|ranked| {
            let best = ranked
                .first()
                .expect("an outgoing answer should be able to replace itself");
            scores[*best]
        })
        .sum()
}

// The pairs that take one candidate from each list in `replacements`, score more than
// `score_to_beat`, and use no letters beyond `freed_letters`.
fn find_pairs(
    replacements: &[Vec<usize>; 2],
    score_to_beat: f64,
    freed_letters: LetterSet,
    candidates: &[&LexiconEntry],
    scores: &[f64],
) -> Vec<Pair> {
    let [first_list, second_list] = replacements;
    first_list
        .iter()
        .cartesian_product(second_list)
        // Checking the scores first skips most pairs before their letters are added up.
        .filter(|&(&first, &second)| scores[first] + scores[second] > score_to_beat)
        .map(|(&first, &second)| Pair {
            letters: candidates[first].letters + candidates[second].letters,
            score: scores[first] + scores[second],
            candidates: [first, second],
        })
        .filter(|pair| pair.letters.is_subset(freed_letters))
        .collect()
}

// Whether `answers` may appear in one puzzle: whether they meet every one of `quotas` and share no
// root.
fn can_appear_together(answers: &[&LexiconEntry], quotas: &[Quota]) -> bool {
    quotas.iter().all(|quota| quota.is_met_by(answers))
        && answers.iter().flat_map(|answer| &answer.roots).all_unique()
}
