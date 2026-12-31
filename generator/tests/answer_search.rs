// Tests for `AnswerSearch`: choosing a puzzle's answers by integer programming.
#![cfg(feature = "highs")]

use std::collections::{BTreeSet, HashSet};

use acrostic_generator::answer_lexicon::AnswerLexicon;
use acrostic_generator::answer_scores::AnswerPrices;
use acrostic_generator::answer_search::{
    AnswerChoice, AnswerSearch, LengthLimits, PuzzleText, RatingTargets,
};
use acrostic_generator::word_relations::WordRelations;
use serde_json::{Map, Value, json};

// The puzzle number that the search tests pass. Answers must land close to their puzzle's rating
// targets, and few puzzles' targets suit answers that all share the same ratings, as the entries
// from `make_entry` do. This number was picked because its targets suit any number of such answers
// from one to six.
const PUZZLE_NUMBER: usize = 28690;

// An entry for a test search. `make_entry` rates it to clear every floor, and each test overrides
// only the ratings it checks, as in `make_entry("alter").liveliness(7)`.
#[derive(Clone, Copy)]
struct TestEntry {
    spelling: &'static str,
    familiarity: u8,
    liveliness: u8,
    // What kind of name the entry is, as the lexicon tags it: `"pop_culture"`, `"general"`, or
    // `"none"`.
    name_knowledge: &'static str,
    // The word that this entry is a plural of, if any.
    base: Option<&'static str>,
    // The roots that the word relations list for the entry.
    roots: &'static [&'static str],
}

fn make_entry(spelling: &'static str) -> TestEntry {
    TestEntry {
        spelling,
        familiarity: 6,
        liveliness: 5,
        name_knowledge: "none",
        base: None,
        roots: &[],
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

    fn roots(self, roots: &'static [&'static str]) -> Self {
        Self { roots, ..self }
    }

    fn plural_of(self, base: &'static str) -> Self {
        Self {
            base: Some(base),
            ..self
        }
    }
}

// A search over `entries`, which holds each puzzle's answers to `length_limits`.
fn build_search_with_length_limits(
    entries: &[TestEntry],
    length_limits: LengthLimits,
) -> AnswerSearch {
    build_search_with_prices_and_limits(entries, AnswerPrices::default(), length_limits)
}

// A search over `entries` at `prices`, which holds each puzzle's answers to `length_limits`.
fn build_search_with_prices_and_limits(
    entries: &[TestEntry],
    prices: AnswerPrices,
    length_limits: LengthLimits,
) -> AnswerSearch {
    // Splits the phrases, such as `ice cream`, from the words, as the two files do.
    let (phrases_json, lexicon_json): (Vec<_>, Vec<_>) = entries
        .iter()
        .map(|entry| {
            let metadata = json!({
                "familiarity": entry.familiarity,
                "liveliness": entry.liveliness,
                "name_knowledge": entry.name_knowledge,
            });
            (entry.spelling.to_string(), metadata)
        })
        .partition(|(spelling, _)| spelling.contains(' '));
    let phrases_json = Map::from_iter(phrases_json);
    let lexicon_json = Map::from_iter(lexicon_json);
    // The morphology of each entry, marking a plural as only an inflected form.
    let word_relations_json: Map<String, Value> = entries
        .iter()
        .map(|entry| {
            let morphology = match entry.base {
                Some(base) => {
                    json!({
                        "inflections": [[base, "plural"]],
                        "use_in_own_right": "none",
                        "roots": entry.roots,
                    })
                }
                None => json!({"inflections": [], "use_in_own_right": null, "roots": entry.roots}),
            };
            (entry.spelling.to_string(), morphology)
        })
        .collect();
    let word_relations = WordRelations::parse(&Value::Object(word_relations_json).to_string())
        .expect("the word relations should parse");
    let lexicon = AnswerLexicon::parse(
        &Value::Object(lexicon_json).to_string(),
        &Value::Object(phrases_json).to_string(),
        &word_relations,
    )
    .expect("the lexicon and phrases should parse");
    AnswerSearch::new(lexicon, word_relations, prices, length_limits)
}

// Limits that let a test puzzle have answers of any length: none has as many as 100 answers.
const ANY_LENGTH: LengthLimits = LengthLimits {
    shortest_answer: 1,
    short_answer_cap: 100,
};

// A search over `entries`, whose puzzles may hold answers of any length, since most test entries
// are short.
fn build_rated_search(entries: &[TestEntry]) -> AnswerSearch {
    build_search_with_length_limits(entries, ANY_LENGTH)
}

// A search over entries with the given `spellings`, each rated as `make_entry` rates it.
fn build_search(spellings: &[&'static str]) -> AnswerSearch {
    build_priced_search(spellings, "{}")
}

// The same search at `prices`, written as `data/answer_prices.json` writes them.
fn build_priced_search(spellings: &[&'static str], prices: &str) -> AnswerSearch {
    let entries: Vec<TestEntry> = spellings
        .iter()
        .map(|spelling| make_entry(spelling))
        .collect();
    let prices = AnswerPrices::parse(prices).expect("the prices should parse");
    build_search_with_prices_and_limits(&entries, prices, ANY_LENGTH)
}

// A puzzle whose written quote and source are left empty, so that neither rules out any answers.
fn build_puzzle(quote_letters: &str, source_letters: &str) -> PuzzleText {
    PuzzleText {
        quote: String::new(),
        source: String::new(),
        quote_letters: quote_letters.to_string(),
        source_letters: source_letters.to_string(),
    }
}

fn answers_of(choice: &AnswerChoice) -> Vec<&str> {
    choice
        .answers
        .iter()
        .map(|(answer, _)| answer.as_str())
        .collect()
}

#[test]
fn the_answers_start_with_the_source_letters_and_spell_the_quote() {
    let search = build_search(&["almond", "apples", "bottle", "butter"]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter"]);
}

#[test]
fn the_answers_follow_the_order_of_the_source() {
    let search = build_search(&["almond", "butter"]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("Ab Lu Mt Ot Ne Dr", "BA"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["butter", "almond"]);
}

#[test]
fn every_letter_fills_its_own_cell_in_a_distinct_quote_word() {
    let search = build_search(&["almond", "butter"]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"))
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
    // ALMOND fits, but no entry starting with B uses the rest of the quote's letters.
    let search = build_search(&["almond", "bottle"]);

    let result = search.choose_answers(PUZZLE_NUMBER, &build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"));

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn a_puzzle_that_no_entry_suits_has_no_answers() {
    let search = build_search(&[]);

    let result = search.choose_answers(PUZZLE_NUMBER, &build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"));

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn a_repeated_source_letter_starts_that_many_answers() {
    let search = build_search(&["almond", "art", "butter"]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("AbA LuR MtT Ot Ne Dr", "ABA"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter", "art"]);
}

#[test]
fn entries_that_start_with_no_source_letter_are_never_chosen() {
    // TURBO fits within the quote's letters, but the source holds no T.
    let search = build_search(&["almond", "butter", "turbo"]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter"]);
}

#[test]
fn entries_that_need_letters_the_quote_lacks_are_never_chosen() {
    // APPLES starts with a source letter, but the quote holds no P or S.
    let search = build_search(&["almond", "apples", "butter"]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter"]);
}

#[test]
fn answers_that_cannot_spread_are_kept_with_their_crowded_letters_counted() {
    // The quote's only word must hold all four letters of HAND and all four of SOME, so each answer
    // crowds the three letters after its first.
    let search = build_search(&["hand", "some"]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("HANDSOME", "HS"))
        .expect("crowded answers should still be chosen");

    assert_eq!(answers_of(&choice), ["hand", "some"]);
    assert_eq!(choice.crowded_letter_count, 6);
}

#[test]
fn a_puzzle_whose_only_answers_leave_no_room_to_spread_has_no_answers() {
    // Spreading the two Z's of FUZZED takes two answers that hold a Z, and only FUZZ does.
    let search = build_search(&["ed", "fuzz"]);

    let result = search.choose_answers(PUZZLE_NUMBER, &build_puzzle("FUZZED", "FE"));

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn the_answers_leave_room_to_spread() {
    // The quote word ZZ needs its two Z's from two different answers. Of the nine answer sets that
    // fit, only AZD and CZB split the Z's. In each of the other eight, one answer holds both Z's
    // and must crowd them into ZZ.
    let search = build_search(&[
        "azz", "cbd", "azzb", "cd", "azzd", "cb", "azzbd", "c", "a", "czzbd", "ab", "czzd", "ad",
        "czzb", "abd", "czz", "azd", "czb",
    ]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("ZZ AB CD", "AC"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["azd", "czb"]);
    assert_eq!(choice.crowded_letter_count, 0);
}

// --- rating targets ---

#[test]
fn the_test_puzzles_rating_targets_suit_the_ratings_that_test_entries_default_to() {
    // The test puzzles hold up to six answers, which usually all share the same ratings. Such
    // answers fit when a rating's target is at most one short of the number of answers.
    for answer_count in 1..=6 {
        let targets = RatingTargets::draw(PUZZLE_NUMBER, answer_count);
        assert!(targets.liveliness[&5] + 1 >= answer_count, "{targets:?}");
        assert!(targets.familiarity[&6] + 1 >= answer_count, "{targets:?}");
    }
    // Some tests rely on both of a puzzle's two answers being meant to rate 5 for liveliness.
    assert_eq!(RatingTargets::draw(PUZZLE_NUMBER, 2).liveliness[&5], 2);
}

#[test]
fn rating_targets_follow_the_times_shares() {
    // 34.5% of the Times' answers rate 5 for liveliness, and 2.1% rate 7, so about 3,450 and 210 of
    // 10,000 answers should.
    let targets = RatingTargets::draw(PUZZLE_NUMBER, 10_000);

    assert!(
        (3_300..=3_600).contains(&targets.liveliness[&5]),
        "{targets:?}"
    );
    assert!((150..=270).contains(&targets.liveliness[&7]), "{targets:?}");
}

#[test]
fn rating_targets_are_fixed_by_the_puzzle_number() {
    assert_eq!(RatingTargets::draw(42, 20), RatingTargets::draw(42, 20));
}

#[test]
fn rating_targets_cover_every_answer() {
    let targets = RatingTargets::draw(42, 20);

    assert_eq!(targets.liveliness.values().sum::<usize>(), 20);
    assert_eq!(targets.familiarity.values().sum::<usize>(), 20);
}

#[test]
fn rating_targets_differ_between_puzzles() {
    let draws: HashSet<RatingTargets> = (0..20)
        .map(|puzzle_number| RatingTargets::draw(puzzle_number, 20))
        .collect();

    assert!(draws.len() > 10, "only {} distinct draws", draws.len());
}

#[test]
fn the_answers_follow_their_rating_targets() {
    // The puzzle's rating targets call for two answers rated 5 for liveliness. ALTER and BONUS land
    // within 1 of that target, while ALERT and BONUS, both rated 7, miss it by 2.
    let search = build_rated_search(&[
        make_entry("alert").liveliness(7),
        make_entry("alter").liveliness(5),
        make_entry("bonus").liveliness(7),
    ]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("Ab Lo En Ru Ts", "AB"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["alter", "bonus"]);
}

#[test]
fn a_puzzle_whose_only_answers_miss_a_rating_target_by_two_has_no_answers() {
    // The puzzle's rating targets call for two answers rated 5 for liveliness, and the only answers
    // rate 7.
    let search = build_rated_search(&[
        make_entry("almond").liveliness(7),
        make_entry("butter").liveliness(7),
    ]);

    let result = search.choose_answers(PUZZLE_NUMBER, &build_puzzle("Ab Lu Mt Ot Ne Dr", "AB"));

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

// --- inflected forms ---

#[test]
fn the_answers_hold_at_most_one_inflected_form() {
    // PRASE, a green quartz, and BEAKS hold one inflected form, while PEARS and BEAKS hold two.
    // Without the cap, the solver would choose PEARS, which comes first.
    let search = build_rated_search(&[
        make_entry("beaks").plural_of("beak"),
        make_entry("pears").plural_of("pear"),
        make_entry("prase"),
    ]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("Pb Aa Rk Se Es", "PB"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["prase", "beaks"]);
}

#[test]
fn a_puzzle_whose_only_answers_hold_two_inflected_forms_has_no_answers() {
    // Only PEARS and BEAKS fit, and both are inflected forms.
    let search = build_rated_search(&[
        make_entry("beaks").plural_of("beak"),
        make_entry("pears").plural_of("pear"),
    ]);

    let result = search.choose_answers(PUZZLE_NUMBER, &build_puzzle("Pb Aa Rk Se Es", "PB"));

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

// --- names ---

#[test]
fn a_puzzle_may_hold_two_names() {
    let search = build_rated_search(&[
        make_entry("almond").name_knowledge("general"),
        make_entry("art"),
        make_entry("butter").name_knowledge("pop_culture"),
    ]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("AbA LuR MtT Ot Ne Dr", "ABA"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter", "art"]);
}

#[test]
fn a_puzzle_whose_only_answers_hold_three_names_has_no_answers() {
    // Only ALMOND, BUTTER, and ART fit, and all three are names.
    let search = build_rated_search(&[
        make_entry("almond").name_knowledge("general"),
        make_entry("art").name_knowledge("general"),
        make_entry("butter").name_knowledge("pop_culture"),
    ]);

    let result = search.choose_answers(PUZZLE_NUMBER, &build_puzzle("AbA LuR MtT Ot Ne Dr", "ABA"));

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

// --- phrases ---

#[test]
fn a_phrase_fills_one_cell_for_each_of_its_letters() {
    let search = build_search(&["ad lib"]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("B D I L A", "A"))
        .expect("the puzzle should have answers");

    assert_eq!(
        choice.answers,
        [("ad lib".to_string(), vec![8, 2, 6, 4, 0])]
    );
}

#[test]
fn a_phrases_accented_letters_fill_cells() {
    let search = build_search(&["rosé wine"]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("R O S E W I N E", "R"))
        .expect("the puzzle should have answers");

    let filled_cells: BTreeSet<usize> = choice.answers[0].1.iter().copied().collect();
    assert_eq!(filled_cells, BTreeSet::from([0, 2, 4, 6, 8, 10, 12, 14]));
}

#[test]
fn a_phrase_that_the_quote_holds_is_never_chosen() {
    let search = build_search(&["after all"]);
    let puzzle = PuzzleText {
        quote: "After all...".to_string(),
        ..build_puzzle("A F T E R A L L", "A")
    };

    let result = search.choose_answers(PUZZLE_NUMBER, &puzzle);

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn a_phrase_may_share_a_small_word_with_the_quote() {
    let search = build_search(&["on the go"]);
    let puzzle = PuzzleText {
        quote: "The goon".to_string(),
        ..build_puzzle("T H E G O O N", "O")
    };

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &puzzle)
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["on the go"]);
}

#[test]
fn two_phrases_that_share_a_small_word_are_never_chosen_together() {
    let search = build_search(&["over the moon", "to the side"]);

    let result = search.choose_answers(
        PUZZLE_NUMBER,
        &build_puzzle("O V E R T H E M O O N T O T H E S I D E", "OT"),
    );

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn a_puzzle_may_hold_five_phrases() {
    let search = build_search(&["b n", "c o", "f p", "g q", "h r", "ku"]);

    let choice = search
        .choose_answers(
            PUZZLE_NUMBER,
            &build_puzzle("B C F G H K N O P Q R U", "BCFGHK"),
        )
        .expect("the puzzle should have answers");

    assert_eq!(
        answers_of(&choice),
        ["b n", "c o", "f p", "g q", "h r", "ku"]
    );
}

#[test]
fn a_puzzle_whose_only_answers_hold_six_phrases_has_no_answers() {
    let search = build_search(&["b n", "c o", "f p", "g q", "h r", "k u"]);

    let result = search.choose_answers(
        PUZZLE_NUMBER,
        &build_puzzle("B C F G H K N O P Q R U", "BCFGHK"),
    );

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn a_phrase_that_spells_a_word_across_a_break_is_never_chosen_with_it() {
    let search = build_search(&["tic-tac-toe", "tictac"]);

    let result = search.choose_answers(
        PUZZLE_NUMBER,
        &build_puzzle("Tt Ii Cc Tt Aa Cc T O E", "TT"),
    );

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

// --- shared roots ---

#[test]
fn two_entries_that_share_a_root_are_never_chosen_together() {
    let search = build_rated_search(&[
        make_entry("thinker").roots(&["think"]),
        make_entry("thought").roots(&["think"]),
    ]);

    let result = search.choose_answers(PUZZLE_NUMBER, &build_puzzle("Tt Hh Io Nu Kg Eh Rt", "TT"));

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn two_entries_of_different_roots_may_be_chosen_together() {
    let search = build_rated_search(&[
        make_entry("thinker").roots(&["think"]),
        make_entry("thought"),
    ]);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("Tt Hh Io Nu Kg Eh Rt", "TT"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["thinker", "thought"]);
}

#[test]
fn an_entry_that_appears_in_the_quote_is_never_chosen() {
    // ALERT and ALTER are anagrams, so either would complete the puzzle.
    let search = build_search(&["alert", "alter"]);
    let puzzle = PuzzleText {
        quote: "Alert!".to_string(),
        ..build_puzzle("ALERT", "A")
    };

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &puzzle)
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["alter"]);
}

#[test]
fn an_entry_whose_possessive_appears_in_the_quote_is_never_chosen() {
    // BAKER and BRAKE are anagrams, so either would complete the puzzle.
    let search = build_search(&["baker", "brake", "soda"]);
    let puzzle = PuzzleText {
        quote: "Baker's ado".to_string(),
        ..build_puzzle("BAKERS ADO", "BS")
    };

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &puzzle)
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["brake", "soda"]);
}

#[test]
fn an_entry_that_appears_in_the_quote_with_accents_is_never_chosen() {
    // PATE and PEAT are anagrams, so either would complete the puzzle.
    let search = build_search(&["pate", "peat"]);
    let puzzle = PuzzleText {
        quote: "Pâté!".to_string(),
        ..build_puzzle("PATE", "P")
    };

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &puzzle)
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["peat"]);
}

#[test]
fn an_entry_that_shares_a_root_with_the_source_is_never_chosen() {
    // BEING and BINGE are anagrams, so either would complete the puzzle.
    let search = build_rated_search(&[
        make_entry("being").roots(&["be"]),
        make_entry("binge"),
        make_entry("elbow"),
    ]);
    let puzzle = PuzzleText {
        source: "Be".to_string(),
        ..build_puzzle("Be El Ib No Gw", "BE")
    };

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &puzzle)
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["binge", "elbow"]);
}

// --- short answers ---

#[test]
fn the_answers_may_hold_as_many_short_answers_as_the_cap_allows() {
    // The answers ALMOND, BUTTER, and ART hold one short answer.
    let entries = [
        make_entry("almond"),
        make_entry("art"),
        make_entry("butter"),
    ];
    let length_limits = LengthLimits {
        shortest_answer: 3,
        short_answer_cap: 1,
    };
    let search = build_search_with_length_limits(&entries, length_limits);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("AbA LuR MtT Ot Ne Dr", "ABA"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["almond", "butter", "art"]);
}

#[test]
fn a_puzzle_whose_only_answers_hold_more_short_answers_than_the_cap_has_no_answers() {
    // Only ALMOND, BUTTER, and ART fit, and ART is short.
    let entries = [
        make_entry("almond"),
        make_entry("art"),
        make_entry("butter"),
    ];
    let length_limits = LengthLimits {
        shortest_answer: 3,
        short_answer_cap: 0,
    };
    let search = build_search_with_length_limits(&entries, length_limits);

    let result = search.choose_answers(PUZZLE_NUMBER, &build_puzzle("AbA LuR MtT Ot Ne Dr", "ABA"));

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

#[test]
fn an_entry_with_too_few_letters_is_never_chosen() {
    // Only ALMOND, BUTTER, and ART fit, and ART has just three letters.
    let entries = [
        make_entry("almond"),
        make_entry("art"),
        make_entry("butter"),
    ];
    let length_limits = LengthLimits {
        shortest_answer: 4,
        short_answer_cap: 1,
    };
    let search = build_search_with_length_limits(&entries, length_limits);

    let result = search.choose_answers(PUZZLE_NUMBER, &build_puzzle("AbA LuR MtT Ot Ne Dr", "ABA"));

    let error = result.expect_err("no answer set should fit");
    assert!(error.to_string().contains("no answers"), "{error}");
}

// --- swaps ---

#[test]
fn the_search_swaps_in_the_answers_that_each_puzzle_favors() {
    // ALERT and ALTER are anagrams, so either completes the puzzle alongside the other three.
    let search = build_search(&["alert", "alter", "binge", "coast", "dusty"]);
    let puzzle = build_puzzle("ABCD LIOU ENAS RGST TETY", "ABCD");

    // Each puzzle number has rating targets that suit four of the test entries.
    for (puzzle_number, favorite, other) in [(322, "alert", "alter"), (128, "alter", "alert")] {
        let score = |answer| AnswerPrices::default().score(puzzle_number, answer);
        assert!(score(favorite) > score(other));

        let choice = search
            .choose_answers(puzzle_number, &puzzle)
            .expect("the puzzle should have answers");

        assert_eq!(answers_of(&choice), [favorite, "binge", "coast", "dusty"]);
    }
}

#[test]
fn swaps_that_crowd_letters_are_undone() {
    // ALERT and DUSTY use the same letters as ALERTS and DUTY. The quote's five words can spread
    // the letters of ALERT and DUSTY, but not the six letters of ALERTS.
    let search = build_search(&["alert", "alerts", "binge", "coast", "dusty", "duty"]);
    let puzzle = build_puzzle("ABCD LIOU ENAS RGST TETY", "ABCD");
    // This puzzle favors ALERTS and DUTY, and its rating targets suit four of the test entries.
    let puzzle_number = 322;
    let score = |answer| AnswerPrices::default().score(puzzle_number, answer);
    assert!(score("alerts") + score("duty") > score("alert") + score("dusty"));

    let choice = search
        .choose_answers(puzzle_number, &puzzle)
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["alert", "binge", "coast", "dusty"]);
    assert_eq!(choice.crowded_letter_count, 0);
}

#[test]
fn the_search_swaps_out_an_answer_with_a_high_price() {
    // ALERT and ALTER are anagrams, so either completes the puzzle alongside the other three. A
    // price of 1 outweighs even the strongest preference for the one that has it.
    let spellings = ["alert", "alter", "binge", "coast", "dusty"];
    let puzzle = build_puzzle("ABCD LIOU ENAS RGST TETY", "ABCD");

    // The solver may choose either one before the swaps, so give each of them the price in turn.
    for (prices, expected) in [(r#"{"alert": 1}"#, "alter"), (r#"{"alter": 1}"#, "alert")] {
        let search = build_priced_search(&spellings, prices);

        let choice = search
            .choose_answers(PUZZLE_NUMBER, &puzzle)
            .expect("the puzzle should have answers");

        assert_eq!(answers_of(&choice), [expected, "binge", "coast", "dusty"]);
    }
}

#[test]
fn existing_answers_are_swapped_at_the_prices_given() {
    // Existing answers must match their puzzle's rating targets closely. This puzzle's targets call
    // for four answers with the ratings that every entry here has.
    let puzzle_number = 48322;
    let targets = RatingTargets::draw(puzzle_number, 4);
    assert_eq!(targets.liveliness[&5], 4);
    assert_eq!(targets.familiarity[&7], 4);
    let entries = ["alert", "alter", "binge", "coast", "dusty"]
        .map(|spelling| make_entry(spelling).liveliness(5).familiarity(7));
    let search = build_rated_search(&entries);

    // ALERT and ALTER are anagrams, so either completes the puzzle alongside the other three. A
    // price of 1 outweighs even the strongest preference for the one that has it.
    let puzzle = build_puzzle("ABCD LIOU ENAS RGST TETY", "ABCD");
    for (prices, existing, expected) in [
        (r#"{"alert": 1}"#, "alert", "alter"),
        (r#"{"alter": 1}"#, "alter", "alert"),
    ] {
        let prices = AnswerPrices::parse(prices).expect("the prices should parse");
        let answers = [existing, "binge", "coast", "dusty"].map(str::to_string);

        let swapped = search
            .swap_existing_answers(puzzle_number, &puzzle, &answers, &prices, puzzle_number)
            .expect("the answers should be candidates");

        assert_eq!(swapped, [expected, "binge", "coast", "dusty"]);
    }
}

#[test]
fn swapping_answers_that_are_not_candidates_fails() {
    // BINGO isn't among the search's entries.
    let search = build_search(&["alert", "binge", "coast", "dusty"]);
    let puzzle = build_puzzle("ABCD LIOU ENAS RGST TETY", "ABCD");
    let answers = ["alert", "bingo", "coast", "dusty"].map(str::to_string);

    let result = search.swap_existing_answers(
        PUZZLE_NUMBER,
        &puzzle,
        &answers,
        &AnswerPrices::default(),
        PUZZLE_NUMBER,
    );

    let error = result.expect_err("bingo shouldn't be a candidate");
    assert!(error.to_string().contains("aren't candidates"), "{error}");
}

// --- shortlist ---

#[test]
fn the_solver_chooses_from_the_shortlist_first() {
    // DAIRY and DIARY are anagrams, so either would complete the puzzle, and the one with a price
    // is on the shortlist. The swaps skip a puzzle of fewer than four answers, so this one keeps
    // the solver's choice.
    let puzzle = build_puzzle("D A I R Y", "D");
    for (prices, expected) in [
        (r#"{"dairy": 0.1}"#, "dairy"),
        (r#"{"diary": 0.1}"#, "diary"),
    ] {
        let search = build_priced_search(&["dairy", "diary"], prices);

        let choice = search
            .choose_answers(PUZZLE_NUMBER, &puzzle)
            .expect("the puzzle should have answers");

        assert_eq!(answers_of(&choice), [expected]);
    }
}

#[test]
fn a_puzzle_that_the_shortlist_cannot_answer_uses_the_rest() {
    // Only ADEPT is on the shortlist, and it doesn't spell the quote.
    let search = build_priced_search(&["alert", "adept"], r#"{"adept": 0.1}"#);

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &build_puzzle("A L E R T", "A"))
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["alert"]);
}

#[test]
fn the_swaps_draw_on_more_than_the_shortlist() {
    // Every entry except ALTER is on the shortlist, so the solver chooses its anagram, ALERT. A
    // price of 1 outweighs even the strongest preference, so the swaps then favor ALTER.
    let search = build_priced_search(
        &["alert", "alter", "binge", "coast", "dusty"],
        r#"{"alert": 1, "binge": 0.1, "coast": 0.1, "dusty": 0.1}"#,
    );
    let puzzle = build_puzzle("ABCD LIOU ENAS RGST TETY", "ABCD");

    let choice = search
        .choose_answers(PUZZLE_NUMBER, &puzzle)
        .expect("the puzzle should have answers");

    assert_eq!(answers_of(&choice), ["alter", "binge", "coast", "dusty"]);
}
