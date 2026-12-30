// Tests for `swap_answers`: swapping a puzzle's answers for ones that score higher.

use std::collections::BTreeSet;

use acrostic_core::letter::{Letter, LetterSet};
use acrostic_generator::answer_lexicon::LexiconEntry;
use acrostic_generator::answer_swaps::swap_answers;
use acrostic_generator::integer_program::Bound::{AtLeast, AtMost};
use acrostic_generator::quota::{AnswerKind, Quota};

// Seeds the random draws of the swaps. The tests pass with any number.
const PUZZLE_NUMBER: usize = 625;

// A candidate for a test, with the given spelling, which shares no root with any other candidate.
fn make_candidate(spelling: &str) -> LexiconEntry {
    LexiconEntry {
        spelling: spelling.to_string(),
        letters: LetterSet::from_text(spelling),
        first_letter: Letter::new(spelling.as_bytes()[0])
            .expect("an entry should start with a letter"),
        familiarity: 5,
        liveliness: 5,
        is_inflected: false,
        is_name: false,
        is_phrase: false,
        roots: BTreeSet::from([spelling.to_string()]),
    }
}

// Candidates with the given spellings, each paired with a score of 0.
fn make_unscored_candidates(spellings: &[&str]) -> Vec<(LexiconEntry, f64)> {
    spellings
        .iter()
        .map(|spelling| (make_candidate(spelling), 0.0))
        .collect()
}

// Runs the swaps on a puzzle that starts with the first four of `candidates` as its answers, and
// returns its final answers. Each candidate comes with its score.
fn swap_first_four(candidates: &[(LexiconEntry, f64)], quotas: &[Quota]) -> Vec<String> {
    swap_first(4, candidates, quotas)
}

// Runs the swaps on a puzzle that starts with the first `answer_count` of `candidates` as its
// answers, and returns its final answers. Each candidate comes with its score.
fn swap_first(
    answer_count: usize,
    candidates: &[(LexiconEntry, f64)],
    quotas: &[Quota],
) -> Vec<String> {
    let chosen: Vec<usize> = (0..answer_count).collect();
    let entries: Vec<&LexiconEntry> = candidates.iter().map(|(entry, _)| entry).collect();
    let scores: Vec<f64> = candidates.iter().map(|&(_, score)| score).collect();
    let answer_sets = swap_answers(&chosen, &entries, &scores, quotas, PUZZLE_NUMBER);
    let final_answers = answer_sets
        .last()
        .expect("the starting answers should always be returned");
    final_answers
        .iter()
        .map(|&index| entries[index].spelling.clone())
        .collect()
}

#[test]
fn an_answer_is_swapped_for_an_anagram_that_scores_higher() {
    let mut candidates = make_unscored_candidates(&["alert", "binge", "coast", "dusty"]);
    candidates.push((make_candidate("being"), 1.0));

    let answers = swap_first_four(&candidates, &[]);

    assert_eq!(answers, ["alert", "coast", "dusty", "being"]);
}

#[test]
fn answers_may_be_swapped_together_for_ones_that_share_out_their_letters_differently() {
    // Between them, ALERTS and DUTY use the same letters as ALERT and DUSTY, though no two of the
    // four are anagrams.
    let mut candidates = make_unscored_candidates(&["alert", "binge", "coast", "dusty"]);
    candidates.push((make_candidate("alerts"), 1.0));
    candidates.push((make_candidate("duty"), 1.0));

    let answers = swap_first_four(&candidates, &[]);

    assert_eq!(answers, ["binge", "coast", "alerts", "duty"]);
}

#[test]
fn an_answer_is_never_swapped_for_one_that_scores_lower() {
    let mut candidates = make_unscored_candidates(&["alert", "binge", "coast", "dusty"]);
    candidates.push((make_candidate("being"), -1.0));

    let answers = swap_first_four(&candidates, &[]);

    assert_eq!(answers, ["alert", "binge", "coast", "dusty"]);
}

#[test]
fn an_answer_that_needs_other_letters_is_never_swapped_in() {
    let mut candidates = make_unscored_candidates(&["alert", "binge", "coast", "dusty"]);
    candidates.push((make_candidate("bingo"), 1.0));

    let answers = swap_first_four(&candidates, &[]);

    assert_eq!(answers, ["alert", "binge", "coast", "dusty"]);
}

#[test]
fn swaps_never_go_above_a_quotas_upper_limit() {
    // Either name would raise the score, but the quota allows only one, so the higher-scoring name
    // comes in.
    let make_name = |spelling| LexiconEntry {
        is_name: true,
        ..make_candidate(spelling)
    };
    let mut candidates = make_unscored_candidates(&["alert", "binge", "coast", "dusty"]);
    candidates.push((make_name("being"), 1.0));
    candidates.push((make_name("alter"), 2.0));
    let quotas = [Quota {
        kind: AnswerKind::Name,
        bound: AtMost(1),
    }];

    let answers = swap_first_four(&candidates, &quotas);

    assert_eq!(answers, ["binge", "coast", "dusty", "alter"]);
}

#[test]
fn swaps_never_go_below_a_quotas_lower_limit() {
    // The quota needs at least two names, and the puzzle starts with just two. BEING is a name too,
    // so it can replace BINGE. ALTER isn't a name, so ALERT has to stay.
    let mut candidates = make_unscored_candidates(&["alert", "binge", "coast", "dusty"]);
    candidates.push((make_candidate("being"), 1.0));
    candidates.push((make_candidate("alter"), 2.0));
    for (candidate, _) in &mut candidates {
        candidate.is_name = ["alert", "binge", "being"].contains(&candidate.spelling.as_str());
    }
    let quotas = [Quota {
        kind: AnswerKind::Name,
        bound: AtLeast(2),
    }];

    let answers = swap_first_four(&candidates, &quotas);

    assert_eq!(answers, ["alert", "coast", "dusty", "being"]);
}

#[test]
fn swaps_never_bring_in_a_second_answer_with_the_same_root() {
    // ALTER and BEING would each raise the score, but they share a root, so only the higher-scoring
    // one comes in.
    let with_shared_root = |spelling: &str| LexiconEntry {
        roots: BTreeSet::from([spelling.to_string(), "shared".to_string()]),
        ..make_candidate(spelling)
    };
    let mut candidates = make_unscored_candidates(&["alert", "binge", "coast", "dusty"]);
    candidates.push((with_shared_root("being"), 1.0));
    candidates.push((with_shared_root("alter"), 2.0));

    let answers = swap_first_four(&candidates, &[]);

    assert_eq!(answers, ["binge", "coast", "dusty", "alter"]);
}

#[test]
fn the_answers_that_swaps_keep_count_toward_the_quotas() {
    // Each round swaps four of the eight answers and keeps the others. Nothing can replace the last
    // four, since no other candidate starts with their letters.
    let mut candidates = make_unscored_candidates(&[
        "alert", "binge", "coast", "dusty", "empty", "fjord", "gravy", "hippo",
    ]);
    let hippo = &mut candidates[7].0;
    hippo.is_name = true;
    let second_name = LexiconEntry {
        is_name: true,
        ..make_candidate("being")
    };
    candidates.push((second_name, 1.0));
    candidates.push((make_candidate("alter"), 1.0));
    let quotas = [Quota {
        kind: AnswerKind::Name,
        bound: AtMost(1),
    }];

    let answers = swap_first(8, &candidates, &quotas);

    // ALTER comes in, and BEING would too if the quota didn't count HIPPO.
    assert!(answers.contains(&"alter".to_string()), "{answers:?}");
    assert!(!answers.contains(&"being".to_string()), "{answers:?}");
}

#[test]
fn swaps_never_repeat_a_root_of_the_answers_they_keep() {
    // Each round swaps four of the eight answers and keeps the others. Nothing can replace the last
    // four, since no other candidate starts with their letters.
    let mut candidates = make_unscored_candidates(&[
        "alert", "binge", "coast", "dusty", "empty", "fjord", "gravy", "hippo",
    ]);
    let hippo = &mut candidates[7].0;
    hippo.roots.insert("shared".to_string());
    let mut second_with_root = make_candidate("being");
    second_with_root.roots.insert("shared".to_string());
    candidates.push((second_with_root, 1.0));
    candidates.push((make_candidate("alter"), 1.0));

    let answers = swap_first(8, &candidates, &[]);

    assert!(answers.contains(&"alter".to_string()), "{answers:?}");
    assert!(!answers.contains(&"being".to_string()), "{answers:?}");
}

#[test]
fn a_puzzle_of_fewer_than_four_answers_keeps_them() {
    let entries = [
        make_candidate("alert"),
        make_candidate("binge"),
        make_candidate("being"),
    ];
    let candidates: Vec<&LexiconEntry> = entries.iter().collect();

    let answer_sets = swap_answers(&[0, 1], &candidates, &[0.0, 0.0, 1.0], &[], PUZZLE_NUMBER);

    assert_eq!(answer_sets, [[0, 1]]);
}

#[test]
fn the_swaps_return_every_set_of_answers_along_the_way() {
    // ALTER can replace ALERT, and FORDJ can replace FJORD, each raising the score by 1. The random
    // draws decide which comes first, and puzzle 1's bring in FORDJ.
    let entries = [
        "alert", "binge", "coast", "dusty", "empty", "fjord", "gravy", "hippo", "alter", "fordj",
    ]
    .map(make_candidate);
    let candidates: Vec<&LexiconEntry> = entries.iter().collect();
    let scores = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0];

    let answer_sets = swap_answers(&[0, 1, 2, 3, 4, 5, 6, 7], &candidates, &scores, &[], 1);

    let scoring_0 = vec![0, 1, 2, 3, 4, 5, 6, 7];
    let scoring_1 = vec![0, 1, 2, 3, 4, 6, 7, 9];
    let scoring_2 = vec![1, 2, 3, 4, 6, 7, 8, 9];
    assert_eq!(answer_sets, [scoring_0, scoring_1, scoring_2]);
}
