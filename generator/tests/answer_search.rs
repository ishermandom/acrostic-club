// Tests for `AnswerSearch`: choosing a puzzle's answers by integer programming.
#![cfg(feature = "highs")]

use std::collections::HashSet;

use acrostic_generator::answer_lexicon::AnswerLexicon;
use acrostic_generator::answer_search::{AnswerChoice, AnswerSearch, PuzzleText};
use serde_json::{Map, Value, json};

// A search over `words`, each rated familiar and lively enough to clear every floor.
fn build_search(words: &[&str]) -> AnswerSearch {
    let lexicon_json: Map<String, Value> = words
        .iter()
        .map(|word| {
            let entry = json!({"familiarity": 7, "liveliness": 5, "name_knowledge": "none"});
            (word.to_string(), entry)
        })
        .collect();
    let lexicon = AnswerLexicon::parse(&Value::Object(lexicon_json).to_string())
        .expect("the lexicon should parse");
    AnswerSearch::new(lexicon)
}

fn build_puzzle(quote_letters: &str, source_letters: &str) -> PuzzleText {
    PuzzleText {
        quote_letters: quote_letters.to_string(),
        source_letters: source_letters.to_string(),
    }
}

fn answers_of(choice: &AnswerChoice) -> Vec<&str> {
    choice
        .answers
        .iter()
        .map(|(word, _)| word.as_str())
        .collect()
}

#[test]
fn the_answers_start_with_the_source_letters_and_spell_the_quote() {
    let search = build_search(&["almond", "apples", "bottle", "butter"]);

    let choice = search
        .choose_answers(&build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter"]);
}

#[test]
fn the_answers_follow_the_order_of_the_source() {
    let search = build_search(&["almond", "butter"]);

    let choice = search
        .choose_answers(&build_puzzle("Ab Lu Mt Ot Ne Dr", "BA"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["butter", "almond"]);
}

#[test]
fn every_letter_fills_its_own_cell_in_a_distinct_quote_word() {
    let search = build_search(&["almond", "butter"]);

    let choice = search
        .choose_answers(&build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"))
        .expect("the puzzle should have answers");

    assert_eq!(choice.crowded_letter_count, 0);
    let cells: HashSet<usize> = choice
        .answers
        .iter()
        .flat_map(|(_, indices)| indices.iter().copied())
        .collect();
    // The twelve letter cells, every cell except the five spaces.
    assert_eq!(cells.len(), 12);
}

#[test]
fn a_puzzle_whose_letters_no_answers_spell_has_no_answers() {
    // ALMOND fits, but no word starting with B uses the rest of the quote's letters.
    let search = build_search(&["almond", "bottle"]);

    let result = search.choose_answers(&build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"));

    let error = result.err().expect("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn a_puzzle_that_no_word_suits_has_no_answers() {
    let search = build_search(&[]);

    let result = search.choose_answers(&build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"));

    let error = result.err().expect("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn a_repeated_source_letter_starts_that_many_answers() {
    let search = build_search(&["almond", "art", "butter"]);

    let choice = search
        .choose_answers(&build_puzzle("AbA LuR MtT Ot Ne Dr", "ABA"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter", "art"]);
}

#[test]
fn words_that_start_with_no_source_letter_are_never_chosen() {
    // TURBO fits within the quote's letters, but the source holds no T.
    let search = build_search(&["almond", "butter", "turbo"]);

    let choice = search
        .choose_answers(&build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter"]);
}

#[test]
fn words_that_need_letters_the_quote_lacks_are_never_chosen() {
    // APPLES starts with a source letter, but the quote holds no P or S.
    let search = build_search(&["almond", "apples", "butter"]);

    let choice = search
        .choose_answers(&build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter"]);
}

#[test]
fn answers_that_cannot_spread_are_kept_with_their_crowded_letters_counted() {
    // A one-word quote leaves each answer one word to fill: FUZZ crowds 3 letters into it beyond
    // its first, and ED crowds 1.
    let search = build_search(&["ed", "fuzz"]);

    let choice = search
        .choose_answers(&build_puzzle("FUZZED", "FE"))
        .expect("crowded answers should still be chosen");

    assert_eq!(answers_of(&choice), ["fuzz", "ed"]);
    assert_eq!(choice.crowded_letter_count, 4);
}

#[test]
fn the_answers_leave_room_to_spread_when_any_answers_do() {
    // The quote word ZZ needs its two Z's from two different answers. Of the nine answer sets that
    // fit, only AZD and CZB split the Z's. In each of the other eight, one answer holds both Z's
    // and must crowd them into ZZ.
    let search = build_search(&[
        "azz", "cbd", "azzb", "cd", "azzd", "cb", "azzbd", "c", "a", "czzbd", "ab", "czzd", "ad",
        "czzb", "abd", "czz", "azd", "czb",
    ]);

    let choice = search
        .choose_answers(&build_puzzle("ZZ AB CD", "AC"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["azd", "czb"]);
    assert_eq!(choice.crowded_letter_count, 0);
}

#[test]
fn retries_find_answers_that_spread_after_three_crowded_sets() {
    // Only ADE and CBF put each answer's letters into distinct quote words. The other three answer
    // sets crowd, so the retries reach ADE and CBF in whatever order the search finds the sets.
    let search = build_search(&["ab", "cdef", "ae", "cbdf", "adef", "cb", "ade", "cbf"]);

    let choice = search
        .choose_answers(&build_puzzle("AB CD EF", "AC"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["ade", "cbf"]);
    assert_eq!(choice.crowded_letter_count, 0);
}

#[test]
fn the_least_crowded_answers_are_kept_when_no_retry_spreads_them() {
    // AB and CDEF crowd 3 letters, and AE and CBDF crowd 1. The search keeps AE and CBDF in
    // whatever order it finds the two sets.
    let search = build_search(&["ab", "cdef", "ae", "cbdf"]);

    let choice = search
        .choose_answers(&build_puzzle("AB CD EF", "AC"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["ae", "cbdf"]);
    assert_eq!(choice.crowded_letter_count, 1);
}
