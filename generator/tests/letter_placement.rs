// Tests for `letter_placement`: spreading each answer's letters across distinct quote words.
#![cfg(feature = "highs")]

use std::collections::HashSet;

use acrostic_core::letter::LetterSet;
use acrostic_generator::letter_placement::{
    most_copies_in_one_word, place_first_that_spreads, place_letters,
};

// The index of the quote word that holds each cell of `quote_letters`.
fn word_of_each_cell(quote_letters: &str) -> Vec<usize> {
    let mut word = 0;
    quote_letters
        .chars()
        .map(|character| {
            if character == ' ' {
                word += 1;
            }
            word
        })
        .collect()
}

#[test]
fn answers_that_can_spread_fill_distinct_quote_words() {
    let quote_letters = "Ab Lu Mt Ot Ne Dr";

    let placement = place_letters(&["almond", "butter"], quote_letters)
        .expect("the letters should be placeable");

    assert_eq!(placement.crowded_letter_count, 0);
    let words = word_of_each_cell(quote_letters);
    for indices in &placement.indices {
        let answer_words: HashSet<usize> = indices.iter().map(|index| words[*index]).collect();
        assert_eq!(answer_words.len(), indices.len());
    }
}

#[test]
fn every_cell_holds_the_answer_letter_placed_there() {
    let quote_letters = "Ab Lu Mt Ot Ne Dr";

    let placement = place_letters(&["almond", "butter"], quote_letters)
        .expect("the letters should be placeable");

    let cells: Vec<char> = quote_letters.chars().collect();
    for (answer, indices) in ["ALMOND", "BUTTER"].iter().zip(&placement.indices) {
        let placed: String = indices
            .iter()
            .map(|index| cells[*index].to_ascii_uppercase())
            .collect();
        assert_eq!(&placed, answer);
    }
    let filled: HashSet<usize> = placement.indices.iter().flatten().copied().collect();
    // The twelve letter cells, every cell except the five spaces.
    assert_eq!(filled.len(), 12);
}

#[test]
fn a_quote_word_that_one_answer_must_crowd_is_counted() {
    // A one-word quote leaves each answer one word to fill: FUZZ crowds 3 letters into it beyond
    // its first, and ED crowds 1.
    let placement =
        place_letters(&["fuzz", "ed"], "FUZZED").expect("the letters should be placeable");

    assert_eq!(placement.crowded_letter_count, 4);
}

#[test]
fn the_first_answers_that_spread_are_placed() {
    // AB puts both of its letters into one quote word. The other two sets spread theirs.
    let answer_sets = [["ab", "cdef"], ["ade", "cbf"], ["adf", "cbe"]]
        .map(|answers| answers.map(str::to_string).to_vec())
        .to_vec();

    let (answers, placement) =
        place_first_that_spreads(answer_sets, "AB CD EF").expect("the letters should be placeable");

    assert_eq!(answers, ["ade", "cbf"]);
    assert_eq!(placement.crowded_letter_count, 0);
}

#[test]
fn the_least_crowded_answers_are_placed_when_none_spread() {
    // AB crowds one letter and CDEF two. AE spreads its letters, and CBDF crowds one.
    let answer_sets = [["ab", "cdef"], ["ae", "cbdf"]]
        .map(|answers| answers.map(str::to_string).to_vec())
        .to_vec();

    let (answers, placement) =
        place_first_that_spreads(answer_sets, "AB CD EF").expect("the letters should be placeable");

    assert_eq!(answers, ["ae", "cbdf"]);
    assert_eq!(placement.crowded_letter_count, 1);
}

#[test]
fn each_letter_counts_its_most_copies_in_one_quote_word() {
    // The hyphen splits FUZZ-Z into two words, so Z counts the two copies in FUZZ rather than
    // three, and every other letter counts one.
    let most_copies = most_copies_in_one_word("FUZZ-Z ZEN");

    assert_eq!(most_copies, LetterSet::from_text("FUZZEN"));
}

#[test]
fn answers_whose_letters_differ_from_the_quotes_are_rejected() {
    let result = place_letters(&["almond"], "ALMONDS");

    assert!(result.is_err());
}
