// Tests for `WordRelations`: reading each word's morphology from `data/word_relations.json`.

use acrostic_generator::word_relations::{UseInOwnRight, WordRelations};

#[test]
fn the_morphology_gives_how_a_word_is_used_in_its_own_right() {
    let word_relations = WordRelations::parse(
        r#"{"tired": {"inflections": [["tire", "past"]], "use_in_own_right": "base_meaning", "roots": ["tire"]}}"#,
    )
    .expect("the word relations should parse");

    let morphology = word_relations
        .morphology("tired")
        .expect("TIRED should have a morphology");
    assert_eq!(
        morphology.use_in_own_right,
        Some(UseInOwnRight::BaseMeaning)
    );
}

#[test]
fn a_word_that_is_no_inflected_form_has_no_use_in_its_own_right() {
    let word_relations = WordRelations::parse(
        r#"{"table": {"inflections": [], "use_in_own_right": null, "roots": []}}"#,
    )
    .expect("the word relations should parse");

    let morphology = word_relations
        .morphology("table")
        .expect("TABLE should have a morphology");
    assert_eq!(morphology.use_in_own_right, None);
}

#[test]
fn a_word_that_the_file_leaves_out_has_no_morphology() {
    let word_relations = WordRelations::parse("{}").expect("the word relations should parse");

    assert!(word_relations.morphology("tired").is_none());
}

#[test]
fn an_unknown_use_in_its_own_right_fails_to_parse() {
    let result = WordRelations::parse(
        r#"{"tired": {"inflections": [], "use_in_own_right": "sometimes", "roots": []}}"#,
    );

    let error = result
        .err()
        .expect("an unknown use in its own right should fail to parse");
    assert!(error.to_string().contains("sometimes"), "{error}");
}
