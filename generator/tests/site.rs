// Tests for the site build: `relative_path`, which lets build/site link to the checkout's files by
// paths that resolve inside whichever checkout holds the links; publishing a puzzle, which replaces
// each clue's tag with the clue's text from the clue bank; and the index of puzzles that the
// landing page lists.

use std::io::ErrorKind;
use std::path::Path;

use acrostic_generator::cluebank::{ClueBank, ClueSource};
use acrostic_generator::puzzle::{Clue, Puzzle};
use acrostic_generator::site::{
    PublishedClue, PublishedPuzzle, PuzzleIndex, PuzzleLink, relative_path,
};
use serde_json::json;

#[test]
fn path_climbs_from_the_folder_to_the_shared_prefix() -> anyhow::Result<()> {
    let path = relative_path(
        Path::new("/checkout/player/index.html"),
        Path::new("/checkout/build/site"),
    )?;
    assert_eq!(Path::new("../../player/index.html"), path);
    Ok(())
}

// The generator's paths all start from `generator/..`, so a `..` inside the prefix the two paths
// share must not count as a folder to climb out of.
#[test]
fn dot_dot_inside_the_shared_prefix_is_not_climbed() -> anyhow::Result<()> {
    let path = relative_path(
        Path::new("/checkout/generator/../LICENSE"),
        Path::new("/checkout/generator/../build/site"),
    )?;
    assert_eq!(Path::new("../../LICENSE"), path);
    Ok(())
}

#[test]
fn dot_dot_past_the_shared_prefix_is_refused() {
    let error = relative_path(
        Path::new("/checkout/player/index.html"),
        Path::new("/checkout/build/../build/site"),
    )
    .expect_err("a `..` past the shared prefix should leave no way back to that prefix");

    assert_eq!(ErrorKind::InvalidInput, error.kind());
    assert!(error.to_string().contains("no relative path"), "{error}");
}

// Returns a bank holding one person-written clue for each `(answer, text)` pair.
fn make_bank(clues: &[(&str, &str)]) -> ClueBank {
    let mut bank = ClueBank::default();
    for (answer, text) in clues {
        bank.add(answer, text, ClueSource::Person)
            .expect("each test clue should have a tag of its own");
    }
    bank
}

// Returns a puzzle whose entries name the given `(answer, clue tag)` pairs.
fn make_puzzle(entries: &[(&str, Option<&str>)]) -> Puzzle {
    let clues = entries
        .iter()
        .map(|(answer, clue_tag)| Clue {
            clue_tag: clue_tag.map(str::to_string),
            answer: answer.to_string(),
            answer_letters: answer.to_uppercase(),
            indices: vec![],
        })
        .collect();
    Puzzle {
        quote: "Brevity is the soul of wit.".to_string(),
        quote_letters: None,
        source: "Shakespeare, Hamlet".to_string(),
        source_letters: None,
        clues: Some(clues),
        chat: None,
    }
}

#[test]
fn publishing_replaces_each_tag_with_its_clue_text() {
    let bank = make_bank(&[("nephew", "Sibling's son."), ("redwood", "Tall tree")]);
    let puzzle = make_puzzle(&[
        ("nephew", Some("siblings-son")),
        ("redwood", Some("tall-tree")),
    ]);

    let published_puzzle = PublishedPuzzle::new(puzzle, &bank).expect("the puzzle should publish");

    let published_texts: Vec<&str> = published_puzzle
        .clues
        .iter()
        .map(|clue| clue.clue.as_str())
        .collect();
    assert_eq!(vec!["Sibling's son.", "Tall tree"], published_texts);
}

#[test]
fn a_published_puzzle_has_the_fields_the_player_reads() {
    let bank = make_bank(&[("nephew", "Sibling's son.")]);
    let puzzle = Puzzle {
        quote: "Brevity is the soul of wit.".to_string(),
        quote_letters: None,
        source: "Shakespeare, Hamlet".to_string(),
        source_letters: None,
        clues: Some(vec![Clue {
            clue_tag: Some("siblings-son".to_string()),
            answer: "nephew".to_string(),
            answer_letters: "NEPHEW".to_string(),
            indices: vec![4, 0, 2],
        }]),
        chat: None,
    };

    let published_puzzle = PublishedPuzzle::new(puzzle, &bank).expect("the puzzle should publish");

    let expected_json = json!({
        "quote": "Brevity is the soul of wit.",
        "quote_letters": null,
        "source": "Shakespeare, Hamlet",
        "source_letters": null,
        "clues": [
            {
                "clue": "Sibling's son.",
                "answer": "nephew",
                "answer_letters": "NEPHEW",
                "indices": [4, 0, 2],
            },
        ],
        "chat": null,
    });
    let published_json =
        serde_json::to_value(&published_puzzle).expect("a published puzzle should serialize");
    assert_eq!(expected_json, published_json);
}

#[test]
fn publishing_fails_when_a_tag_names_a_clue_the_bank_lacks() {
    let bank = make_bank(&[("nephew", "Sibling's son.")]);
    let puzzle = make_puzzle(&[("nephew", Some("daughters-son"))]);

    let error =
        PublishedPuzzle::new(puzzle, &bank).expect_err("a missing clue should fail to publish");

    assert!(error.to_string().contains("daughters-son"));
}

#[test]
fn publishing_fails_when_an_entry_names_no_clue() {
    let bank = make_bank(&[("nephew", "Sibling's son.")]);
    let puzzle = make_puzzle(&[("nephew", None)]);

    let error =
        PublishedPuzzle::new(puzzle, &bank).expect_err("an entry without a clue should fail");

    assert!(error.to_string().contains("names no clue"));
}

// Returns a published puzzle that has a short quote and shows the given clues.
fn make_published_puzzle(clue_texts: &[&str]) -> PublishedPuzzle {
    let clues = clue_texts
        .iter()
        .map(|text| PublishedClue {
            clue: text.to_string(),
            answer: "nephew".to_string(),
            answer_letters: "NEPHEW".to_string(),
            indices: vec![],
        })
        .collect();
    PublishedPuzzle {
        quote: "Brevity is the soul of wit.".to_string(),
        quote_letters: Some("BREVITY IS THE SOUL OF WIT".to_string()),
        source: "Shakespeare, Hamlet".to_string(),
        source_letters: None,
        clues,
        chat: None,
    }
}

#[test]
fn the_index_links_each_puzzle_file_with_a_sample_clue() {
    let published_puzzles = [
        (7, make_published_puzzle(&["Tall tree", "Sibling's son."])),
        (1455, make_published_puzzle(&["Stock holder?"])),
    ];

    let index = PuzzleIndex::new(&published_puzzles).expect("the index should build");

    let expected_links = vec![
        PuzzleLink {
            index: 7,
            url: "./puzzles/puzzle7.json".to_string(),
            sample_clue: "Tall tree".to_string(),
            is_shorter: true,
        },
        PuzzleLink {
            index: 1455,
            url: "./puzzles/puzzle1455.json".to_string(),
            sample_clue: "Stock holder?".to_string(),
            is_shorter: true,
        },
    ];
    assert_eq!(expected_links, index.links);
}

// Returns the sample clue that the index picks for a puzzle with the given clues.
fn sample_clue(clue_texts: &[&str]) -> String {
    let published_puzzles = [(7, make_published_puzzle(clue_texts))];
    let index = PuzzleIndex::new(&published_puzzles).expect("the index should build");
    index.links[0].sample_clue.clone()
}

#[test]
fn the_sample_is_the_first_clue_that_fits_on_one_line() {
    let long_clue = "Like the day of the December solstice, in Sydney";
    assert_eq!(
        "Architectural linchpin",
        sample_clue(&[long_clue, "Architectural linchpin", "Tall tree"])
    );
}

#[test]
fn the_sample_is_the_shortest_clue_when_none_fits_on_one_line() {
    let long_clue = "Like the day of the December solstice, in Sydney";
    let shorter_clue = "It comes out of its shell at the ballpark";
    assert_eq!(shorter_clue, sample_clue(&[long_clue, shorter_clue]));
}

#[test]
fn the_index_refuses_a_puzzle_without_clues() {
    let error = PuzzleIndex::new(&[(1455, make_published_puzzle(&[]))])
        .expect_err("a puzzle without clues should fail");

    assert!(error.to_string().contains("1455"), "{error}");
}

// Returns whether the index marks a puzzle with the given quote as shorter than new puzzles, whose
// quotes have at least 166 letters.
fn is_shorter(quote_letters: &str) -> bool {
    let published_puzzle = PublishedPuzzle {
        quote_letters: Some(quote_letters.to_string()),
        ..make_published_puzzle(&["Tall tree"])
    };
    let index = PuzzleIndex::new(&[(7, published_puzzle)]).expect("the index should build");
    index.links[0].is_shorter
}

#[test]
fn a_puzzle_with_165_quote_letters_is_shorter() {
    assert!(is_shorter(&"E".repeat(165)));
}

#[test]
fn a_puzzle_with_166_quote_letters_is_not_shorter() {
    assert!(!is_shorter(&"E".repeat(166)));
}

#[test]
fn only_letters_count_towards_a_quotes_length() {
    // The space, the hyphen, and the digit fill squares of their own, but aren't letters.
    let quote_letters = format!("{} -7", "E".repeat(165));

    assert!(is_shorter(&quote_letters));
}
