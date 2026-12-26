// Tests for `score_answer`: how strongly each puzzle favors each answer.

use acrostic_generator::answer_scores::score_answer;

#[test]
fn scores_run_from_0_to_1() {
    let scores: Vec<f64> = (0..1000)
        .map(|puzzle_number| score_answer(puzzle_number, "rhythm"))
        .collect();

    assert!(scores.iter().all(|score| (0.0..1.0).contains(score)));
    // The scores spread over the whole scale rather than bunching up.
    assert!(scores.iter().any(|score| *score < 0.05));
    assert!(scores.iter().any(|score| *score > 0.95));
}

#[test]
fn answers_with_the_same_letters_score_the_same() {
    assert_eq!(
        score_answer(625, "ice cream"),
        score_answer(625, "ICECREAM")
    );
}

// Pins one score, since a change to it would change the answers of every puzzle.
#[test]
fn scores_never_change() {
    let score = score_answer(625, "rhythm");

    assert_eq!(format!("{score:.6}"), "0.764736");
}
