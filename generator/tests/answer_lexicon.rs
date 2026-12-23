// Tests for `AnswerLexicon`: which entries may serve as answers, and what the answer search needs
// to know about each, such as whether it counts as an inflected form.

use acrostic_core::letter::{Letter, LetterSet};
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

// Parses a lexicon file that holds `entries`, with an empty phrase list.
fn build_lexicon(entries: &[TestEntry]) -> AnswerLexicon {
    build_lexicon_with_phrases(entries, &[])
}

// The metadata of `entries` as the lexicon and the phrase list store them.
fn to_metadata_json(entries: &[TestEntry]) -> String {
    let metadata_by_spelling: Map<String, Value> = entries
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
    Value::Object(metadata_by_spelling).to_string()
}

// Parses a lexicon file that holds `entries` and a phrase list that holds `phrases`. As in the
// data, the word relations cover only the lexicon's words.
fn build_lexicon_with_phrases(entries: &[TestEntry], phrases: &[TestEntry]) -> AnswerLexicon {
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
    AnswerLexicon::parse(
        &to_metadata_json(entries),
        &to_metadata_json(phrases),
        &word_relations,
    )
    .expect("the lexicon and phrases should parse")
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
    AnswerLexicon::parse(lexicon_json, "{}", &word_relations)
}

// The spelling of each of the lexicon's entries, in the lexicon's order.
fn spellings_of(lexicon: &AnswerLexicon) -> Vec<&str> {
    lexicon
        .entries()
        .iter()
        .map(|entry| entry.spelling.as_str())
        .collect()
}

// Where the lexicon holds `spelling`, which it must hold.
fn index_of(lexicon: &AnswerLexicon, spelling: &str) -> usize {
    spellings_of(lexicon)
        .iter()
        .position(|held_spelling| *held_spelling == spelling)
        .unwrap_or_else(|| panic!("the lexicon should hold {spelling}"))
}

// Whether the lexicon marks `spelling`, which it must hold, as an inflected form.
fn is_marked_inflected(lexicon: &AnswerLexicon, spelling: &str) -> bool {
    lexicon.entries()[index_of(lexicon, spelling)].is_inflected
}

// The roots of `spelling`, which the lexicon must hold.
fn roots_of(lexicon: &AnswerLexicon, spelling: &str) -> Vec<String> {
    let roots = &lexicon.entries()[index_of(lexicon, spelling)].roots;
    roots.iter().cloned().collect()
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
fn entries_that_hold_digits_or_dots_are_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("0.0million"),
        make_entry("www.npr.org"),
        make_entry("nephew"),
    ]);

    assert_eq!(spellings_of(&lexicon), ["nephew"]);
}

#[test]
fn words_with_accents_or_apostrophes_are_kept() {
    let lexicon = build_lexicon(&[make_entry("frappé"), make_entry("s'mores").liveliness(6)]);

    assert_eq!(spellings_of(&lexicon), ["frappé", "s'mores"]);
}

#[test]
fn only_the_livelier_of_two_words_with_the_same_letters_is_kept() {
    let lexicon = build_lexicon(&[
        make_entry("chateau").liveliness(6),
        make_entry("château").liveliness(5),
        make_entry("smores").liveliness(6),
        make_entry("s'mores").liveliness(7),
    ]);

    assert_eq!(spellings_of(&lexicon), ["chateau", "s'mores"]);
}

// --- name tags ---

#[test]
fn a_missing_name_tag_fails_to_parse() {
    let result = parse_raw_lexicon(r#"{"nephew": {"familiarity": 7, "liveliness": 4}}"#);

    let error = result
        .err()
        .expect("an entry without a name tag should fail to parse");
    assert!(format!("{error:#}").contains("name_knowledge"), "{error:#}");
}

#[test]
fn an_unknown_name_tag_fails_to_parse() {
    let result = parse_raw_lexicon(
        r#"{"beyonce": {"familiarity": 6, "liveliness": 6, "name_knowledge": "unsure"}}"#,
    );

    let error = result
        .err()
        .expect("an unknown name tag should fail to parse");
    assert!(format!("{error:#}").contains("unsure"), "{error:#}");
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
        "{}",
        &word_relations,
    );

    let error = result
        .err()
        .expect("a word missing from the word relations should fail to parse");
    assert!(format!("{error:#}").contains("rhythm"), "{error:#}");
}

// --- roots ---

#[test]
fn an_entrys_roots_include_the_entry_itself() {
    let lexicon = build_lexicon(&[make_entry("nightlight").roots(&["night", "light"])]);

    assert_eq!(
        roots_of(&lexicon, "nightlight"),
        ["light", "night", "nightlight"]
    );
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

#[test]
fn a_word_with_an_apostrophe_below_its_higher_liveliness_floor_is_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("couldn't").liveliness(5),
        make_entry("lizard's").liveliness(5),
        make_entry("hershey's").liveliness(6),
    ]);

    assert_eq!(spellings_of(&lexicon), ["hershey's"]);
}

#[test]
fn a_phrase_with_an_apostrophe_needs_only_the_usual_liveliness_floor() {
    let lexicon = build_lexicon_with_phrases(&[], &[make_entry("devil's advocate").liveliness(4)]);

    assert_eq!(spellings_of(&lexicon), ["devil's advocate"]);
}

#[test]
fn a_clumsy_inflected_phrase_below_its_higher_liveliness_floor_is_dropped() {
    let lexicon = build_lexicon_with_phrases(
        &[
            make_entry("pay"),
            make_entry("paying").liveliness(6).ing_form_of("pay"),
        ],
        &[
            make_entry("pay attention"),
            make_entry("paying attention").liveliness(5),
        ],
    );

    assert_eq!(spellings_of(&lexicon), ["pay", "pay attention", "paying"]);
}

// --- phrases ---

#[test]
fn phrases_that_clear_the_floors_join_the_words_in_alphabetical_order() {
    let lexicon = build_lexicon_with_phrases(
        &[make_entry("rhythm"), make_entry("icicle")],
        &[
            make_entry("ice cream"),
            make_entry("as per usual").liveliness(2),
            make_entry("quid pro quo").familiarity(2),
        ],
    );

    assert_eq!(spellings_of(&lexicon), ["ice cream", "icicle", "rhythm"]);
}

#[test]
fn only_the_livelier_of_a_word_and_a_phrase_with_the_same_letters_is_kept() {
    let lexicon = build_lexicon_with_phrases(
        &[
            make_entry("dragon").liveliness(7),
            make_entry("carwash").liveliness(5),
        ],
        &[
            make_entry("drag on").liveliness(4),
            make_entry("car wash").liveliness(6),
        ],
    );

    assert_eq!(spellings_of(&lexicon), ["car wash", "dragon"]);
}

#[test]
fn a_phrases_spaces_and_apostrophes_are_left_out_of_its_letters() {
    let lexicon = build_lexicon_with_phrases(&[], &[make_entry("'nuff said")]);

    let phrase = &lexicon.entries()[0];
    assert_eq!(phrase.letters, LetterSet::from_text("NUFFSAID"));
    assert_eq!(
        phrase.first_letter,
        Letter::new(b'n').expect("n should be a letter")
    );
}

#[test]
fn accented_letters_count_as_their_plain_letters() {
    let lexicon = build_lexicon_with_phrases(
        &[make_entry("cafe")],
        &[make_entry("à la mode"), make_entry("cat café")],
    );

    let phrase = &lexicon.entries()[index_of(&lexicon, "à la mode")];
    assert_eq!(phrase.letters, LetterSet::from_text("ALAMODE"));
    assert_eq!(
        phrase.first_letter,
        Letter::new(b'a').expect("a should be a letter")
    );
    assert_eq!(roots_of(&lexicon, "cat café"), ["cafe", "cat", "catcafe"]);
}

#[test]
fn a_phrase_has_the_roots_of_its_words() {
    let lexicon = build_lexicon_with_phrases(
        &[make_entry("flashy").roots(&["flash"])],
        &[make_entry("flashy car")],
    );

    assert_eq!(
        roots_of(&lexicon, "flashy car"),
        ["car", "flash", "flashy", "flashycar"]
    );
}

#[test]
fn a_phrase_has_each_stretch_of_adjacent_words_run_together_as_a_root() {
    let lexicon = build_lexicon_with_phrases(&[], &[make_entry("i dig it")]);

    assert_eq!(
        roots_of(&lexicon, "i dig it"),
        ["dig", "digit", "i", "idig", "idigit", "it"]
    );
}

#[test]
fn a_phrase_listed_with_its_base_form_is_marked_inflected() {
    let lexicon = build_lexicon_with_phrases(
        &[make_entry("swan"), make_entry("swans").plural_of("swan")],
        &[make_entry("black swan"), make_entry("black swans")],
    );

    assert!(is_marked_inflected(&lexicon, "black swans"));
    assert!(!is_marked_inflected(&lexicon, "black swan"));
}

// No one says MEAT AND POTATO, so the plural stands on its own.
#[test]
fn a_phrase_listed_without_a_base_form_is_not_marked_inflected() {
    let lexicon = build_lexicon_with_phrases(
        &[
            make_entry("potato"),
            make_entry("potatoes").plural_of("potato"),
        ],
        &[make_entry("meat and potatoes")],
    );

    assert!(!is_marked_inflected(&lexicon, "meat and potatoes"));
}
