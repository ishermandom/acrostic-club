// Tests for `WordRelations`: reading each word's morphology from `data/word_relations.json`.

use acrostic_generator::word_relations::{
    Inflection, InflectionKind, UseInOwnRight, WordRelations,
};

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

// LEAVES is both a plural of LEAF and the verb form of LEAVE.
#[test]
fn the_morphology_gives_every_way_that_a_word_is_an_inflected_form() {
    let word_relations = WordRelations::parse(
        r#"{"leaves": {"inflections": [["leaf", "plural"], ["leave", "verb_s"]], "use_in_own_right": "none", "roots": ["leaf", "leave"]}}"#,
    )
    .expect("the word relations should parse");

    let morphology = word_relations
        .morphology("leaves")
        .expect("LEAVES should have a morphology");
    let plural = Inflection {
        base: "leaf".to_string(),
        kind: InflectionKind::Plural,
    };
    let verb_form = Inflection {
        base: "leave".to_string(),
        kind: InflectionKind::ThirdPersonSingular,
    };
    assert_eq!(morphology.inflections, [plural, verb_form]);
}

#[test]
fn roots_are_followed_through_their_own_entries() {
    let word_relations = WordRelations::parse(
        r#"{
            "knowledgeable": {"inflections": [], "use_in_own_right": null, "roots": ["knowledge"]},
            "knowledge": {"inflections": [], "use_in_own_right": null, "roots": ["know"]},
            "know": {"inflections": [], "use_in_own_right": null, "roots": []}
        }"#,
    )
    .expect("the word relations should parse");

    let roots: Vec<String> = word_relations
        .roots_of("knowledgeable")
        .into_iter()
        .collect();
    assert_eq!(roots, ["know", "knowledge", "knowledgeable"]);
}

#[test]
fn the_base_word_of_an_inflected_form_is_a_root() {
    let word_relations = WordRelations::parse(
        r#"{"bikers": {"inflections": [["biker", "plural"]], "use_in_own_right": "none", "roots": ["bike"]}}"#,
    )
    .expect("the word relations should parse");

    let roots: Vec<String> = word_relations.roots_of("bikers").into_iter().collect();
    assert_eq!(roots, ["bike", "biker", "bikers"]);
}

#[test]
fn a_word_that_the_file_leaves_out_has_no_root_but_itself() {
    let word_relations = WordRelations::parse("{}").expect("the word relations should parse");

    let roots: Vec<String> = word_relations.roots_of("tired").into_iter().collect();
    assert_eq!(roots, ["tired"]);
}

#[test]
fn following_roots_ends_when_two_words_list_each_other() {
    let word_relations = WordRelations::parse(
        r#"{
            "sorcerer": {"inflections": [], "use_in_own_right": null, "roots": ["sorcery"]},
            "sorcery": {"inflections": [], "use_in_own_right": null, "roots": ["sorcerer"]}
        }"#,
    )
    .expect("the word relations should parse");

    let roots: Vec<String> = word_relations.roots_of("sorcerer").into_iter().collect();
    assert_eq!(roots, ["sorcerer", "sorcery"]);
}
