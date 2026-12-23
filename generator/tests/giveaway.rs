// Tests for `GiveawayCheck`: which clues count as giving their answer away.

use std::sync::Arc;

use acrostic_generator::giveaway::GiveawayCheck;
use acrostic_generator::lemma::Lemma;
use acrostic_generator::word_relations::WordRelations;
use serde_json::{Map, Value, json};

// Returns a check that knows the word forms in `lemma_list`, such as "buy -> bought,buying", and
// the roots of each `(word, roots)` pair.
fn make_check(lemma_list: &str, roots_by_word: &[(&str, &[&str])]) -> GiveawayCheck {
    let lemma = Lemma::parse(lemma_list).expect("the lemma list should parse");
    let word_relations_json: Map<String, Value> = roots_by_word
        .iter()
        .map(|(word, roots)| {
            let morphology = json!({"inflections": [], "use_in_own_right": null, "roots": roots});
            (word.to_string(), morphology)
        })
        .collect();
    let word_relations = WordRelations::parse(&Value::Object(word_relations_json).to_string())
        .expect("the word relations should parse");
    GiveawayCheck::new(word_relations, Arc::new(lemma))
}

#[test]
fn a_clue_holding_the_answer_gives_it_away() {
    let check = make_check("", &[]);

    assert!(check.gives_away("nephew", "A nephew, perhaps"));
}

#[test]
fn a_clue_splitting_the_answer_into_words_gives_it_away() {
    let check = make_check("", &[]);

    assert!(check.gives_away("icecream", "Ice cream, say"));
}

#[test]
fn a_clue_hiding_the_answer_inside_other_words_gives_it_away() {
    let check = make_check("", &[]);

    assert!(check.gives_away("sultan", "Ruler hidden in every consultant"));
}

#[test]
fn a_clue_holding_an_inflected_form_gives_the_base_word_away() {
    let check = make_check("buy -> bought,buying", &[]);

    assert!(check.gives_away("buy", "Bought, but now"));
}

#[test]
fn a_clue_holding_the_base_word_gives_an_inflected_form_away() {
    let check = make_check("buy -> bought,buying", &[]);

    assert!(check.gives_away("bought", "Did buy"));
}

#[test]
fn a_clue_holding_another_form_of_the_same_base_word_gives_the_answer_away() {
    let check = make_check("buy -> bought,buying", &[]);

    assert!(check.gives_away("bought", "Finished buying"));
}

// "Practice" holds the letters of "act".
#[test]
fn a_base_word_inside_an_unrelated_word_does_not_give_the_answer_away() {
    let check = make_check("act -> acted,acting", &[]);

    assert!(!check.gives_away("acting", "Career that takes practice"));
}

#[test]
fn a_clue_holding_a_root_of_the_answer_gives_it_away() {
    let check = make_check("", &[("northward", &["north"])]);

    assert!(check.gives_away("northward", "Toward the north"));
}

#[test]
fn a_clue_sharing_a_root_with_the_answer_gives_it_away() {
    let check = make_check("", &[("colorful", &["color"]), ("discolor", &["color"])]);

    assert!(check.gives_away("colorful", "Unlikely to discolor"));
}

// The word relations leave out some inflected forms, as they do "typed" here.
#[test]
fn a_clue_holding_an_inflected_form_of_a_root_gives_the_answer_away() {
    let check = make_check("type -> typed,types", &[("typewriter", &["type", "write"])]);

    assert!(check.gives_away("typewriter", "It was typed on for years"));
}

// "An unnamed person" doesn't give SOMEONE away, though `build/lemma.en.txt` calls "some" a form of
// "an".
#[test]
fn the_lemma_list_is_ignored_for_a_word_that_the_word_relations_hold() {
    let check = make_check(
        "an -> some",
        &[("someone", &["some", "one"]), ("some", &[])],
    );

    assert!(!check.gives_away("someone", "An unnamed person"));
}

#[test]
fn a_root_inside_a_longer_word_does_not_give_the_answer_away() {
    let check = make_check("", &[("someone", &["some", "one"])]);

    assert!(!check.gives_away("someone", "Person on the phone"));
}

#[test]
fn a_shared_root_of_two_letters_gives_the_answer_away() {
    let check = make_check("", &[("oxen", &["ox"])]);

    assert!(check.gives_away("oxen", "More than one ox"));
}

#[test]
fn a_shared_possessive_ending_does_not_give_the_answer_away() {
    let check = make_check("", &[]);

    assert!(!check.gives_away("india's", "Like a South Asian country's"));
}

#[test]
fn a_clue_holding_part_of_a_hyphenated_answer_gives_it_away() {
    let check = make_check("", &[]);

    assert!(check.gives_away("half-life", "How long half a sample takes to decay"));
}

#[test]
fn a_clue_of_unrelated_words_does_not_give_the_answer_away() {
    let check = make_check("", &[("northward", &["north"])]);

    assert!(!check.gives_away("northward", "How geese fly in spring"));
}
