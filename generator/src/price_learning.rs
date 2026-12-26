// Learns the prices in `data/answer_prices.json`, which hold back the answers that would otherwise
// recur in too many puzzles.
//
// An answer's price should rise with how many puzzles use it, but raising one answer's price sends
// puzzles to others, which may then recur in turn. So after the search chooses answers for a sample
// of puzzles, the learning goes in rounds, starting with no prices at all. Each round starts over
// from those answers and swaps them at the prices learned so far, counts how many of the puzzles
// end up using each answer, and moves the prices towards what those counts call for.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{Context, ensure};
use futures::{StreamExt, TryStreamExt, stream};
use itertools::Itertools;
use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_xorshift::XorShiftRng;

use crate::add_letters::{quote_to_cells, source_to_letters};
use crate::answer_lexicon::letters_of;
use crate::answer_scores::AnswerPrices;
use crate::answer_search::{AnswerSearch, PuzzleText};
use crate::joined_words::{JoinedWordBank, joined_word_bank_path};
use crate::quote::QuoteCatalog;
use crate::stable_hash::stable_hash;
use crate::{PACKAGE_PATH, write_path};

// How many puzzles to learn from. Among far fewer, chance would sway the counts: even with this
// many, a round in which one puzzle uses an answer calls for a price of 0.18.
const PUZZLE_COUNT: usize = 600;

// How many rounds to learn for. In a trial, the number of answers above `RECURRING_SHARE` fell from
// 15 to 2 within 3 rounds, then stayed at 3 or fewer. The later rounds average out the luck of each
// round's random draws.
const ROUNDS: usize = 12;

// Each round reports how many answers appear in more than this share of the puzzles. Only one
// answer does in the New York Times' acrostics from 2000 to 2023.
const RECURRING_SHARE: f64 = 0.015;

// A puzzle whose answers the rounds swap.
struct AnsweredPuzzle {
    number: usize,
    text: PuzzleText,
    answers: Vec<String>,
}

// Learns the answers' prices, and writes them to `data/answer_prices.json`.
pub async fn learn_answer_prices() -> anyhow::Result<()> {
    ensure!(
        cfg!(feature = "highs"),
        "learning the answers' prices needs the `highs` feature"
    );
    // The old prices only save time, by helping the solver choose each puzzle's first answers. The
    // learning itself starts from no prices.
    let old_prices = AnswerPrices::load().await?;
    let search = Arc::new(AnswerSearch::load(old_prices).await?);
    let puzzles = answer_puzzles(&search).await?;

    let mut prices = AnswerPrices::default();
    for round in 1..=ROUNDS {
        let use_by_letters = measure_use(&search, &puzzles, &prices, round).await?;
        let recurring_count = use_by_letters
            .values()
            .filter(|&&share| share > RECURRING_SHARE)
            .count();
        println!(
            "Round {round} of {ROUNDS}: {recurring_count} answers recur in more than {:.1}% of the \
             puzzles (fewer is better)",
            100.0 * RECURRING_SHARE
        );
        // Steps of 1/2, 1/3, 1/4, and so on make each price the average of what the rounds call
        // for, counting its starting price of zero as one more round.
        prices.move_towards_use(&use_by_letters, 1.0 / (round + 1) as f64);
    }
    let path = PACKAGE_PATH.join("data/answer_prices.json");
    write_path(&path, prices.to_json()?.as_bytes()).await?;
    Ok(())
}

// Chooses answers for `PUZZLE_COUNT` puzzles, without touching the puzzles' own files. Takes quotes
// in a random order that's the same on every run, and passes over the few puzzles that the search
// can't answer well.
async fn answer_puzzles(search: &Arc<AnswerSearch>) -> anyhow::Result<Vec<Arc<AnsweredPuzzle>>> {
    let joined_word_bank = JoinedWordBank::read(&joined_word_bank_path()).await?;
    let quote_catalog = QuoteCatalog::load(joined_word_bank).await?;
    let mut puzzle_numbers = quote_catalog.puzzle_numbers().collect_vec();
    puzzle_numbers.shuffle(&mut XorShiftRng::seed_from_u64(0));

    // Many quotes can't make a puzzle, such as the ones that are too long.
    let texts = puzzle_numbers.into_iter().filter_map(|number| {
        let puzzle = quote_catalog.start_puzzle(number).ok()?;
        let text = PuzzleText {
            quote_letters: quote_to_cells(&puzzle.quote)
                .expect("a quote that starts a puzzle should have cells"),
            source_letters: source_to_letters(&puzzle.source),
            quote: puzzle.quote,
            source: puzzle.source,
        };
        Some((number, text))
    });
    let mut attempts = stream::iter(texts)
        .map(|(number, text)| {
            let search = search.clone();
            tokio::task::spawn_blocking(move || {
                let choice = search.choose_answers(number, &text);
                (number, text, choice)
            })
        })
        .buffered(num_cpus::get());

    let mut puzzles = vec![];
    while puzzles.len() < PUZZLE_COUNT {
        let (number, text, choice) = attempts
            .next()
            .await
            .with_context(|| {
                format!(
                    "only {} of {PUZZLE_COUNT} puzzles have answers",
                    puzzles.len()
                )
            })?
            .expect("the answer search should finish without panicking");
        let choice = match choice {
            Ok(choice) => choice,
            Err(error) => {
                println!("Skipping puzzle {number}: {error:#}");
                continue;
            }
        };
        // The swaps can only start from answers without shortfalls.
        let shortfalls = choice.shortfalls();
        if !shortfalls.is_empty() {
            println!(
                "Skipping puzzle {number}, with {}",
                shortfalls.join(" and ")
            );
            continue;
        }
        let answers = choice.answers.into_iter().map(|(answer, _)| answer);
        puzzles.push(Arc::new(AnsweredPuzzle {
            number,
            text,
            answers: answers.collect(),
        }));
        if puzzles.len() % 50 == 0 {
            println!(
                "Chose answers for {} of {PUZZLE_COUNT} puzzles",
                puzzles.len()
            );
        }
    }
    Ok(puzzles)
}

// Swaps every puzzle's answers at `prices`, and returns the share of the puzzles that end up using
// each answer, under the answer's letters. Each round draws the puzzles' preferences afresh, so
// that the prices follow lasting overuse rather than the luck of one draw.
async fn measure_use(
    search: &Arc<AnswerSearch>,
    puzzles: &[Arc<AnsweredPuzzle>],
    prices: &AnswerPrices,
    round: usize,
) -> anyhow::Result<HashMap<String, f64>> {
    let prices = Arc::new(prices.clone());
    let swapped_answers: Vec<Vec<String>> = stream::iter(puzzles.iter().cloned())
        .map(|puzzle| {
            let search = search.clone();
            let prices = prices.clone();
            tokio::task::spawn_blocking(move || {
                let draw_number = stable_hash(&format!("round:{round}:{}", puzzle.number)) as usize;
                search
                    .swap_existing_answers(
                        puzzle.number,
                        &puzzle.text,
                        &puzzle.answers,
                        &prices,
                        draw_number,
                    )
                    .with_context(|| format!("while swapping puzzle {}'s answers", puzzle.number))
            })
        })
        .buffered(num_cpus::get())
        .map(|result| result.expect("the swaps should finish without panicking"))
        .try_collect()
        .await?;

    let count_by_letters: HashMap<String, usize> = swapped_answers
        .iter()
        .flatten()
        .map(|answer| letters_of(answer))
        .counts();
    let puzzle_count = puzzles.len() as f64;
    Ok(count_by_letters
        .into_iter()
        .map(|(letters, count)| (letters, count as f64 / puzzle_count))
        .collect())
}
