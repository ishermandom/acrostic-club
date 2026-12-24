// Tests for `GiveawayCheck`: which clues count as giving their answer away.

use acrostic_generator::giveaway::GiveawayCheck;
use acrostic_generator::word_relations::WordRelations;
use serde_json::{Map, Value, json};

// A word, for saying how it comes from other words: `Word("bought").inflected_from("buy")` or
// `Word("northward").built_from(["north"])`. Each gives the word's entry in the word relations.
struct Word(&'static str);

impl Word {
    fn inflected_from(self, base_word: &str) -> (String, Value) {
        // The check treats every kind of inflected form alike, so `other` stands for them all.
        let inflections = [[base_word, "other"]];
        let morphology =
            json!({"inflections": inflections, "use_in_own_right": "none", "roots": []});
        (self.0.to_string(), morphology)
    }

    fn built_from<const N: usize>(self, roots: [&str; N]) -> (String, Value) {
        let morphology =
            json!({"inflections": [], "use_in_own_right": null, "roots": roots.to_vec()});
        (self.0.to_string(), morphology)
    }
}

// Returns a check whose word relations hold only `entries`.
fn make_check(entries: impl IntoIterator<Item = (String, Value)>) -> GiveawayCheck {
    let word_relations_json = Value::Object(Map::from_iter(entries));
    let word_relations = WordRelations::parse(&word_relations_json.to_string())
        .expect("the word relations should parse");
    GiveawayCheck::new(word_relations)
}

#[test]
fn a_clue_holding_the_answer_gives_it_away() {
    let check = make_check([]);

    assert!(check.gives_away("nephew", "A nephew, perhaps"));
}

#[test]
fn a_clue_splitting_the_answer_into_words_gives_it_away() {
    let check = make_check([]);

    assert!(check.gives_away("icecream", "Ice cream, say"));
}

#[test]
fn a_clue_hiding_the_answer_inside_other_words_gives_it_away() {
    let check = make_check([]);

    assert!(check.gives_away("sultan", "Ruler hidden in every consultant"));
}

#[test]
fn a_clue_holding_an_inflected_form_gives_the_base_word_away() {
    let check = make_check([Word("bought").inflected_from("buy")]);

    assert!(check.gives_away("buy", "Bought, but now"));
}

#[test]
fn a_clue_holding_the_base_word_gives_an_inflected_form_away() {
    let check = make_check([Word("bought").inflected_from("buy")]);

    assert!(check.gives_away("bought", "Did buy"));
}

#[test]
fn a_clue_holding_another_form_of_the_same_base_word_gives_the_answer_away() {
    let check = make_check([
        Word("bought").inflected_from("buy"),
        Word("buying").inflected_from("buy"),
    ]);

    assert!(check.gives_away("bought", "Finished buying"));
}

#[test]
fn a_clue_holding_a_root_of_the_answer_gives_it_away() {
    let check = make_check([Word("northward").built_from(["north"])]);

    assert!(check.gives_away("northward", "Toward the north"));
}

#[test]
fn a_clue_sharing_a_root_with_the_answer_gives_it_away() {
    let check = make_check([
        Word("colorful").built_from(["color"]),
        Word("discolor").built_from(["color"]),
    ]);

    assert!(check.gives_away("colorful", "Unlikely to discolor"));
}

#[test]
fn a_clue_holding_an_inflected_form_of_a_root_gives_the_answer_away() {
    let check = make_check([
        Word("typewriter").built_from(["type", "write"]),
        Word("typed").inflected_from("type"),
    ]);

    assert!(check.gives_away("typewriter", "It was typed on for years"));
}

#[test]
fn a_root_inside_a_longer_word_does_not_give_the_answer_away() {
    let check = make_check([Word("someone").built_from(["some", "one"])]);

    assert!(!check.gives_away("someone", "Person on the phone"));
}

#[test]
fn a_shared_root_of_two_letters_gives_the_answer_away() {
    let check = make_check([Word("oxen").inflected_from("ox")]);

    assert!(check.gives_away("oxen", "More than one ox"));
}

#[test]
fn a_shared_possessive_ending_does_not_give_the_answer_away() {
    let check = make_check([]);

    assert!(!check.gives_away("india's", "Like a South Asian country's"));
}

#[test]
fn a_clue_holding_part_of_a_hyphenated_answer_gives_it_away() {
    let check = make_check([]);

    assert!(check.gives_away("half-life", "How long half a sample takes to decay"));
}

#[test]
fn a_clue_of_unrelated_words_does_not_give_the_answer_away() {
    let check = make_check([Word("northward").built_from(["north"])]);

    assert!(!check.gives_away("northward", "How geese fly in spring"));
}
