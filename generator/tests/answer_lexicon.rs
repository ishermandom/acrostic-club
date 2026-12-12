// Tests for `AnswerLexicon`: which lexicon words may serve as answers.

use acrostic_generator::answer_lexicon::AnswerLexicon;
use serde_json::{Map, Value, json};

// A lexicon entry for a test to parse. `make_entry` rates it to clear every floor, and each test
// overrides only the ratings it checks, as in `make_entry("rhythm").liveliness(3)`.
#[derive(Clone, Copy)]
struct LexiconEntry {
    word: &'static str,
    familiarity: u8,
    liveliness: u8,
    name_knowledge: &'static str,
}

// An entry for `word` that clears every floor: a familiar, lively word that names nothing.
fn make_entry(word: &'static str) -> LexiconEntry {
    LexiconEntry {
        word,
        familiarity: 7,
        liveliness: 5,
        name_knowledge: "none",
    }
}

impl LexiconEntry {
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
}

// Parses a lexicon that holds `entries`.
fn build_lexicon(entries: &[LexiconEntry]) -> AnswerLexicon {
    let lexicon_json: Map<String, Value> = entries
        .iter()
        .map(|entry| {
            let ratings = json!({
                "familiarity": entry.familiarity,
                "liveliness": entry.liveliness,
                "name_knowledge": entry.name_knowledge,
            });
            (entry.word.to_string(), ratings)
        })
        .collect();
    AnswerLexicon::parse(&Value::Object(lexicon_json).to_string())
        .expect("the lexicon should parse")
}

fn words_of(lexicon: &AnswerLexicon) -> Vec<&str> {
    lexicon
        .words()
        .iter()
        .map(|word| word.word.as_str())
        .collect()
}

// --- the floors ---

#[test]
fn words_below_the_liveliness_floor_are_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("rhythm").liveliness(3),
        make_entry("aforementioned").liveliness(2),
    ]);

    assert_eq!(words_of(&lexicon), ["rhythm"]);
}

#[test]
fn words_below_the_familiarity_floor_are_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("rhizome").familiarity(3),
        make_entry("zymurgy").familiarity(2),
    ]);

    assert_eq!(words_of(&lexicon), ["rhizome"]);
}

#[test]
fn general_names_meet_the_familiarity_floor_of_other_words() {
    let lexicon = build_lexicon(&[
        make_entry("elkhart")
            .name_knowledge("general")
            .familiarity(3),
        make_entry("pahrump")
            .name_knowledge("general")
            .familiarity(2),
    ]);

    assert_eq!(words_of(&lexicon), ["elkhart"]);
}

#[test]
fn pop_culture_names_score_13_on_twice_familiarity_plus_liveliness() {
    // Both clear the familiarity floor of other words, but only LIZZO scores 13: 2 × 4 + 5.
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

    assert_eq!(words_of(&lexicon), ["lizzo"]);
}

// --- spellings ---

#[test]
fn stretched_spellings_are_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("shhhhh"),
        make_entry("mwahahaha"),
        make_entry("nephew"),
    ]);

    assert_eq!(words_of(&lexicon), ["nephew"]);
}

#[test]
fn doubled_letters_and_pairs_are_kept() {
    let lexicon = build_lexicon(&[
        make_entry("bookkeeper"),
        make_entry("banana"),
        make_entry("cancan"),
    ]);

    assert_eq!(words_of(&lexicon), ["banana", "bookkeeper", "cancan"]);
}

#[test]
fn entries_other_than_lowercase_words_are_dropped() {
    let lexicon = build_lexicon(&[
        make_entry("0.0million"),
        make_entry("www.npr.org"),
        make_entry("Nephew"),
        make_entry("nephew"),
    ]);

    assert_eq!(words_of(&lexicon), ["nephew"]);
}

// --- name tags ---

#[test]
fn a_missing_name_tag_fails_to_parse() {
    let result = AnswerLexicon::parse(r#"{"nephew": {"familiarity": 7, "liveliness": 4}}"#);

    let error = result
        .err()
        .expect("an entry without a name tag should fail to parse");
    assert!(error.to_string().contains("name_knowledge"), "{error}");
}

#[test]
fn an_unknown_name_tag_fails_to_parse() {
    let result = AnswerLexicon::parse(
        r#"{"beyonce": {"familiarity": 6, "liveliness": 6, "name_knowledge": "unsure"}}"#,
    );

    let error = result
        .err()
        .expect("an unknown name tag should fail to parse");
    assert!(error.to_string().contains("unsure"), "{error}");
}

// --- ratings ---

#[test]
fn answer_words_keep_their_ratings() {
    let lexicon = build_lexicon(&[make_entry("rhythm").familiarity(6).liveliness(4)]);

    let rhythm = &lexicon.words()[0];
    assert_eq!((rhythm.familiarity, rhythm.liveliness), (6, 4));
}
