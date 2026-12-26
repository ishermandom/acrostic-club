// Tests for `AnswerPrices`: how strongly each puzzle favors each answer.

use std::collections::HashMap;

use acrostic_generator::answer_scores::AnswerPrices;

fn parse_prices(json: &str) -> AnswerPrices {
    AnswerPrices::parse(json).expect("the prices should parse")
}

#[test]
fn an_unpriced_answer_scores_from_0_to_1() {
    let prices = AnswerPrices::default();

    let scores: Vec<f64> = (0..1000)
        .map(|puzzle_number| prices.score(puzzle_number, "rhythm"))
        .collect();

    assert!(scores.iter().all(|score| (0.0..1.0).contains(score)));
    // The scores spread over the whole scale rather than bunching up.
    assert!(scores.iter().any(|score| *score < 0.05));
    assert!(scores.iter().any(|score| *score > 0.95));
}

#[test]
fn answers_with_the_same_letters_score_the_same() {
    let prices = parse_prices(r#"{"icecream": 0.4}"#);

    assert_eq!(
        prices.score(625, "ice cream"),
        prices.score(625, "ICECREAM")
    );
}

// Pins one score, since a change to it would change the answers of every puzzle.
#[test]
fn scores_never_change() {
    let score = AnswerPrices::default().score(625, "rhythm");

    assert_eq!(format!("{score:.6}"), "0.764736");
}

#[test]
fn a_price_lowers_an_answers_score_in_every_puzzle() {
    let unpriced = AnswerPrices::default();
    let priced = parse_prices(r#"{"rhythm": 0.4}"#);

    for puzzle_number in [625, 2198] {
        let difference =
            unpriced.score(puzzle_number, "rhythm") - priced.score(puzzle_number, "rhythm");
        assert!((difference - 0.4).abs() < 1e-9, "{difference}");
        assert_eq!(
            unpriced.score(puzzle_number, "nephew"),
            priced.score(puzzle_number, "nephew")
        );
    }
}

#[test]
fn a_phrase_has_the_price_listed_under_its_letters() {
    let prices = parse_prices(r#"{"icecream": 0.4}"#);

    assert!(prices.has_price("ice cream"));
}

#[test]
fn an_answer_that_is_not_listed_has_no_price() {
    let prices = parse_prices(r#"{"icecream": 0.4}"#);

    assert!(!prices.has_price("nephew"));
}

#[test]
fn prices_move_part_of_the_way_towards_what_their_use_calls_for() {
    // RHYTHM has no price yet, which counts as a price of 0.
    let mut prices = parse_prices(r#"{"eighth": 0.5, "nephew": 0.6}"#);
    // Use in 1% of the puzzles calls for a price of 1.1, and no use calls for a price of 0.
    let use_by_letters =
        HashMap::from([("EIGHTH".to_string(), 0.01), ("RHYTHM".to_string(), 0.01)]);

    prices.move_towards_use(&use_by_letters, 0.5);

    let moved: HashMap<String, f64> =
        serde_json::from_str(&prices.to_json().expect("the prices should serialize"))
            .expect("the prices should be a JSON object of numbers");
    let expected = [("eighth", 0.8), ("nephew", 0.3), ("rhythm", 0.55)];
    assert_eq!(
        moved,
        HashMap::from(expected.map(|(letters, price)| (letters.to_string(), price)))
    );
}

#[test]
fn prices_are_written_to_the_nearest_hundredth() {
    let prices = parse_prices(r#"{"eighth": 0.768}"#);

    let json = prices.to_json().expect("the prices should serialize");

    assert_eq!(json, "{\n  \"eighth\": 0.77\n}\n");
}

#[test]
fn prices_below_a_twentieth_are_left_out() {
    let prices = parse_prices(r#"{"eighth": 0.05, "ocean": 0.04}"#);

    let json = prices.to_json().expect("the prices should serialize");

    assert_eq!(json, "{\n  \"eighth\": 0.05\n}\n");
}
