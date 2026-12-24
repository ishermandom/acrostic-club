// Tests for `AnswerLexicon`: which entries may serve as answers, and what the answer search needs
// to know about each, such as whether it counts as an inflected form.

use acrostic_generator::answer_lexicon::AnswerLexicon;
use acrostic_generator::word_relations::{InflectionKind, UseInOwnRight, WordRelations};
use serde_json::{Map, Value, json};

// A lexicon entry for a test to parse. `make_entry` rates it to clear every floor, and each test
// overrides only the ratings it checks, as in `make_entry("rhythm").liveliness(3)`.
#[derive(Clone)]
struct TestEntry {
    spelling: &'static str,
    familiarity: u8,
    liveliness: u8,
    name_knowledge: &'static str,
    // The entry's inflections, each a base word and a kind, such as `("pear", Plural)` for PEARS.
    inflections: Vec<(&'static str, InflectionKind)>,
    // Whether the entry is an inflected form, and if so, whether it's also a word in its own right.
    use_in_own_right: Option<UseInOwnRight>,
    // The roots that the word relations list for the entry.
    roots: Vec<&'static str>,
}

// An entry with the given spelling, which clears every floor: a familiar, lively word that names
// nothing and is not an inflected form of another word.
fn make_entry(spelling: &'static str) -> TestEntry {
    TestEntry {
        spelling,
        familiarity: 7,
        liveliness: 5,
        name_knowledge: "none",
        inflections: Vec::new(),
        use_in_own_right: None,
        roots: Vec::new(),
    }
}

impl TestEntry {
    fn familiarity(self, familiarity: u8) -> Self {
        Self {
            familiarity,
            ..self
        }
    }

    fn liveliness(self, liveliness: u8) -> Self {
        Self { liveliness, ..self }
    }

    fn name_knowledge(self, name_knowledge: &'static str) -> Self {
        Self {
            name_knowledge,
            ..self
        }
    }

    fn plural_of(self, base: &'static str) -> Self {
        self.inflected_as(base, InflectionKind::Plural)
    }

    fn past_of(self, base: &'static str) -> Self {
        self.inflected_as(base, InflectionKind::Past)
    }

    fn ing_form_of(self, base: &'static str) -> Self {
        self.inflected_as(base, InflectionKind::PresentParticiple)
    }

    fn verb_form_in_s_of(self, base: &'static str) -> Self {
        self.inflected_as(base, InflectionKind::ThirdPersonSingular)
    }

    fn comparative_of(self, base: &'static str) -> Self {
        self.inflected_as(base, InflectionKind::Comparative)
    }

    fn roots(self, roots: &[&'static str]) -> Self {
        Self {
            roots: roots.to_vec(),
            ..self
        }
    }

    fn use_in_own_right(self, use_in_own_right: UseInOwnRight) -> Self {
        Self {
            use_in_own_right: Some(use_in_own_right),
            ..self
        }
    }

    // Records the entry as a `kind` of inflected form of `base`, and as only an inflected form
    // unless `use_in_own_right` says otherwise.
    fn inflected_as(mut self, base: &'static str, kind: InflectionKind) -> Self {
        self.inflections.push((base, kind));
        if self.use_in_own_right.is_none() {
            self.use_in_own_right = Some(UseInOwnRight::NoUse);
        }
        self
    }
}

// Parses a lexicon file that holds `entries`.
fn build_lexicon(entries: &[TestEntry]) -> AnswerLexicon {
    let lexicon_json: Map<String, Value> = entries
        .iter()
        .map(|entry| {
            let metadata = json!({
                "familiarity": entry.familiarity,
                "liveliness": entry.liveliness,
                "name_knowledge": entry.name_knowledge,
            });
            (entry.spelling.to_string(), metadata)
        })
        .collect();
    let word_relations_json: Map<String, Value> = entries
        .iter()
        .map(|entry| {
            let morphology = json!({
                "inflections": entry.inflections,
                "use_in_own_right": entry.use_in_own_right,
                "roots": entry.roots,
            });
            (entry.spelling.to_string(), morphology)
        })
        .collect();
    let word_relations = WordRelations::parse(&Value::Object(word_relations_json).to_string())
        .expect("the word relations should parse");
    AnswerLexicon::parse(&Value::Object(lexicon_json).to_string(), &word_relations)
        .expect("the lexicon should parse")
}

// Parses raw lexicon JSON, for the tests of malformed input. Gives every word a word-relations
// entry as a plain word, so that the lexicon JSON holds a test's only defect.
fn parse_raw_lexicon(lexicon_json: &str) -> anyhow::Result<AnswerLexicon> {
    let entries: Map<String, Value> =
        serde_json::from_str(lexicon_json).expect("the lexicon JSON should be an object");
    let plain_word_morphology = json!({"inflections": [], "use_in_own_right": null, "roots": []});
    let word_relations_json: Map<String, Value> = entries
        .keys()
        .map(|word| (word.clone(), plain_word_morphology.clone()))
        .collect();
    let word_relations = WordRelations::parse(&Value::Object(word_relations_json).to_string())
        .expect("the word relations should parse");
    AnswerLexicon::parse(lexicon_json, &word_relations)
}

// The spelling of each of the lexicon's entries, in the lexicon's order.
fn spellings_of(lexicon: &AnswerLexicon) -> Vec<&str> {
    lexicon
        .entries()
        .iter()
        .map(|entry| entry.spelling.as_str())
        .collect()
}

// Whether the lexicon marks `spelling`, which it must hold, as an inflected form.
fn is_marked_inflected(lexicon: &AnswerLexicon, spelling: &str) -> bool {
    lexicon
        .entries()
        .iter()
        .find(|entry| entry.spelling == spelling)
        .unwrap_or_else(|| panic!("the lexicon should hold {spelling}"))
        .is_inflected
}

// --- the floors ---

#[test]
fn entries_below_the_liveliness_floor_are_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("rhythm").liveliness(3),
        make_entry("aforementioned").liveliness(2),
    ]);

    assert_eq!(spellings_of(&lexicon), ["rhythm"]);
}

#[test]
fn entries_below_the_familiarity_floor_are_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("rhizome").familiarity(3),
        make_entry("zymurgy").familiarity(2),
    ]);

    assert_eq!(spellings_of(&lexicon), ["rhizome"]);
}

#[test]
fn general_names_meet_the_familiarity_floor_of_other_entries() {
    let lexicon = build_lexicon(&[
        make_entry("elkhart")
            .name_knowledge("general")
            .familiarity(3),
        make_entry("pahrump")
            .name_knowledge("general")
            .familiarity(2),
    ]);

    assert_eq!(spellings_of(&lexicon), ["elkhart"]);
}

#[test]
fn pop_culture_names_score_13_on_twice_familiarity_plus_liveliness() {
    // Both clear the familiarity floor of other entries, but only LIZZO scores 13: 2 × 4 + 5.
    let lexicon = build_lexicon(&[
        make_entry("lizzo")
            .name_knowledge("pop_culture")
            .familiarity(4)
            .liveliness(5),
        make_entry("pulisic")
            .name_knowledge("pop_culture")
            .familiarity(4)
            .liveliness(4),
    ]);

    assert_eq!(spellings_of(&lexicon), ["lizzo"]);
}

// --- spellings ---

#[test]
fn stretched_spellings_are_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("shhhhh"),
        make_entry("mwahahaha"),
        make_entry("nephew"),
    ]);

    assert_eq!(spellings_of(&lexicon), ["nephew"]);
}

#[test]
fn doubled_letters_and_pairs_are_kept() {
    let lexicon = build_lexicon(&[
        make_entry("bookkeeper"),
        make_entry("banana"),
        make_entry("cancan"),
    ]);

    assert_eq!(spellings_of(&lexicon), ["banana", "bookkeeper", "cancan"]);
}

#[test]
fn entries_other_than_lowercase_words_are_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("0.0million"),
        make_entry("www.npr.org"),
        make_entry("Nephew"),
        make_entry("nephew"),
    ]);

    assert_eq!(spellings_of(&lexicon), ["nephew"]);
}

// --- name tags ---

#[test]
fn a_missing_name_tag_fails_to_parse() {
    let result = parse_raw_lexicon(r#"{"nephew": {"familiarity": 7, "liveliness": 4}}"#);

    let error = result
        .err()
        .expect("an entry without a name tag should fail to parse");
    assert!(error.to_string().contains("name_knowledge"), "{error}");
}

#[test]
fn an_unknown_name_tag_fails_to_parse() {
    let result = parse_raw_lexicon(
        r#"{"beyonce": {"familiarity": 6, "liveliness": 6, "name_knowledge": "unsure"}}"#,
    );

    let error = result
        .err()
        .expect("an unknown name tag should fail to parse");
    assert!(error.to_string().contains("unsure"), "{error}");
}

// --- ratings ---

#[test]
fn entries_keep_their_ratings() {
    let lexicon = build_lexicon(&[make_entry("rhythm").familiarity(6).liveliness(4)]);

    let rhythm = &lexicon.entries()[0];
    assert_eq!((rhythm.familiarity, rhythm.liveliness), (6, 4));
}

// --- inflected forms ---

#[test]
fn an_inflected_form_is_marked_as_one() {
    let lexicon = build_lexicon(&[make_entry("pear"), make_entry("pears").plural_of("pear")]);

    assert!(is_marked_inflected(&lexicon, "pears"));
}

#[test]
fn a_form_that_dictionaries_list_as_an_adjective_is_not_marked_inflected() {
    let lexicon = build_lexicon(&[
        make_entry("tire"),
        make_entry("tired")
            .past_of("tire")
            .use_in_own_right(UseInOwnRight::BaseMeaning),
    ]);

    assert!(!is_marked_inflected(&lexicon, "tired"));
}

// GLASSES also means eyeglasses.
#[test]
fn a_form_with_a_meaning_of_its_own_is_not_marked_inflected() {
    let lexicon = build_lexicon(&[
        make_entry("glass"),
        make_entry("glasses")
            .plural_of("glass")
            .use_in_own_right(UseInOwnRight::NewMeaning),
    ]);

    assert!(!is_marked_inflected(&lexicon, "glasses"));
}

// CARDINALS names teams as well as being a plural of CARDINAL.
#[test]
fn a_form_whose_only_meaning_of_its_own_is_a_name_is_marked_inflected() {
    let lexicon = build_lexicon(&[
        make_entry("cardinal"),
        make_entry("cardinals")
            .plural_of("cardinal")
            .use_in_own_right(UseInOwnRight::NameOnly),
    ]);

    assert!(is_marked_inflected(&lexicon, "cardinals"));
}

#[test]
fn a_word_missing_from_the_word_relations_fails_to_parse() {
    let word_relations = WordRelations::parse("{}").expect("the word relations should parse");

    let result = AnswerLexicon::parse(
        r#"{"rhythm": {"familiarity": 7, "liveliness": 5, "name_knowledge": "none"}}"#,
        &word_relations,
    );

    let error = result
        .err()
        .expect("a word missing from the word relations should fail to parse");
    assert!(error.to_string().contains("rhythm"), "{error}");
}

// --- roots ---

#[test]
fn an_entrys_roots_include_the_entry_itself() {
    let lexicon = build_lexicon(&[make_entry("nightlight").roots(&["night", "light"])]);

    let roots: Vec<&str> = lexicon.entries()[0]
        .roots
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(roots, ["light", "night", "nightlight"]);
}

// --- names ---

#[test]
fn names_of_either_kind_count_as_names() {
    let lexicon = build_lexicon(&[
        make_entry("beyonce").name_knowledge("pop_culture"),
        make_entry("boston").name_knowledge("general"),
        make_entry("nephew").name_knowledge("none"),
    ]);

    let names: Vec<bool> = lexicon
        .entries()
        .iter()
        .map(|entry| entry.is_name)
        .collect();
    assert_eq!(names, [true, true, false]);
}

// --- clumsy inflected forms ---

#[test]
fn a_clumsy_inflected_form_below_its_higher_liveliness_floor_is_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("bake"),
        make_entry("baking").liveliness(5).ing_form_of("bake"),
    ]);

    assert_eq!(spellings_of(&lexicon), ["bake"]);
}

#[test]
fn an_especially_lively_clumsy_inflected_form_is_kept() {
    let lexicon = build_lexicon(&[
        make_entry("bamboozle"),
        make_entry("bamboozling")
            .liveliness(6)
            .ing_form_of("bamboozle"),
    ]);

    assert_eq!(spellings_of(&lexicon), ["bamboozle", "bamboozling"]);
}

#[test]
fn a_plural_needs_only_the_usual_liveliness_floor() {
    let lexicon = build_lexicon(&[
        make_entry("pear"),
        make_entry("pears").liveliness(5).plural_of("pear"),
    ]);

    assert_eq!(spellings_of(&lexicon), ["pear", "pears"]);
}

// RUNS is a plural as well as a verb form.
#[test]
fn a_form_that_is_also_a_plural_needs_only_the_usual_liveliness_floor() {
    let lexicon = build_lexicon(&[
        make_entry("run"),
        make_entry("runs")
            .liveliness(5)
            .verb_form_in_s_of("run")
            .plural_of("run"),
    ]);

    assert_eq!(spellings_of(&lexicon), ["run", "runs"]);
}

// RAINIER names a mountain as well as being a comparative of RAINY.
#[test]
fn a_name_that_is_also_a_clumsy_inflected_form_needs_only_the_usual_liveliness_floor() {
    let lexicon = build_lexicon(&[
        make_entry("rainy"),
        make_entry("rainier")
            .liveliness(5)
            .name_knowledge("general")
            .comparative_of("rainy"),
    ]);

    assert_eq!(spellings_of(&lexicon), ["rainier", "rainy"]);
}

// BAKING is also a noun, as in "the baking took all day".
#[test]
fn a_clumsy_form_that_is_also_a_word_in_its_own_right_needs_only_the_usual_liveliness_floor() {
    let lexicon = build_lexicon(&[
        make_entry("bake"),
        make_entry("baking")
            .liveliness(5)
            .ing_form_of("bake")
            .use_in_own_right(UseInOwnRight::BaseMeaning),
    ]);

    assert_eq!(spellings_of(&lexicon), ["bake", "baking"]);
}
