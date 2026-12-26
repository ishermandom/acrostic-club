// How strongly each puzzle favors each answer.
//
// Any answers that fit a puzzle serve it equally well; but by default, the search gravitates to a
// few convenient ones, such as NEPHEW. Giving each puzzle its own favorites leads different puzzles
// to different answers.
//
// An answer's score has two parts. The puzzle's preference for it is a random draw, which spreads
// the puzzles' choices out. The answer's price is the same for every puzzle, and holds back the
// answers that would recur anyway, such as RHYTHM and EIGHTH, because few others use up the same
// letters.

use std::collections::{BTreeMap, HashMap};

use anyhow::Context;
use rand::{Rng, SeedableRng};
use rand_xorshift::XorShiftRng;

use crate::answer_lexicon::letters_of;
use crate::stable_hash::stable_hash;
use crate::{PACKAGE_PATH, read_path_to_string};

// The price of an answer that every puzzle uses, which sets how steeply prices rise with use. An
// answer in 1% of the puzzles costs 1.1, enough to outweigh the strongest preference.
const PRICE_AT_FULL_USE: f64 = 110.0;

// The lowest price that the file lists. In a trial, listing every price made the file 2.7 times as
// long and doubled the search's time, since the shortlist grew too, but answers recurred just as
// often.
const LOWEST_LISTED_PRICE: f64 = 0.05;

// Each answer's price. The more often an answer would otherwise recur across puzzles, the higher
// its price.
//
// Prices share the scale of the puzzles' preferences, which run from 0 to 1. For example, a puzzle
// that draws 0.7 for RHYTHM and 0.2 for OCEAN favors RHYTHM, unless RHYTHM costs at least 0.5 more.
// An answer that costs 1 or more always scores lower than one without a price.
#[derive(Clone, Default)]
pub struct AnswerPrices {
    // Each price under its answer's letters, as in `ICECREAM`.
    price_by_letters: HashMap<String, f64>,
}

impl AnswerPrices {
    // Reads `data/answer_prices.json`, which `data/README.md` describes.
    pub async fn load() -> anyhow::Result<Self> {
        let path = PACKAGE_PATH.join("data/answer_prices.json");
        let json = read_path_to_string(&path).await?;
        Self::parse(&json).with_context(|| format!("while parsing {path:?}"))
    }

    // Parses the file's JSON, an object mapping the letters of each priced answer to its price, as
    // in `{"eighth": 0.9, "youwish": 0.59}`.
    pub fn parse(json: &str) -> anyhow::Result<Self> {
        let prices: HashMap<String, f64> = serde_json::from_str(json)?;
        let price_by_letters = prices
            .into_iter()
            .map(|(letters, price)| (letters.to_uppercase(), price))
            .collect();
        Ok(Self { price_by_letters })
    }

    // How strongly a puzzle favors `answer`, such as `ice cream`: the puzzle's preference for it, a
    // random draw from 0 to 1, less its price. The score depends only on the puzzle, the answer's
    // letters, and the price, so adding an entry to the lexicon leaves every other entry's score
    // unchanged.
    pub fn score(&self, puzzle_number: usize, answer: &str) -> f64 {
        let letters = letters_of(answer);
        let seed = stable_hash(&format!("preference:{puzzle_number}:{letters}"));
        let preference = XorShiftRng::seed_from_u64(seed).gen_range(0.0..1.0);
        preference - self.price_by_letters.get(&letters).unwrap_or(&0.0)
    }

    // Whether `answer` has a price, which means that some of the puzzles that taught the prices
    // used it.
    pub fn has_price(&self, answer: &str) -> bool {
        self.price_by_letters.contains_key(&letters_of(answer))
    }

    // Moves every price part of the way towards the price that the answer's use calls for. Moving
    // all the way would overshoot. For example, an answer in 5% of the puzzles would jump to a
    // price of 5.5. Few puzzles would use it at that price, so the price would fall back towards 0,
    // and the answer would come back into wide use. Smaller steps let the price settle in between.
    //
    // `use_by_letters` holds the share of puzzles that use each answer, and `step` says how far to
    // move, from 0 for not at all to 1 for all the way. For example, an answer in 1% of the puzzles
    // calls for a price of 1.1, so with a step of 0.5, its price moves from 0.5 to 0.8.
    pub fn move_towards_use(&mut self, use_by_letters: &HashMap<String, f64>, step: f64) {
        // An answer without a price moves up from zero.
        for letters in use_by_letters.keys() {
            self.price_by_letters.entry(letters.clone()).or_default();
        }
        for (letters, price) in &mut self.price_by_letters {
            let share = use_by_letters.get(letters).unwrap_or(&0.0);
            *price += step * (PRICE_AT_FULL_USE * share - *price);
        }
    }

    // The prices as the file stores them: in alphabetical order, and rounded to hundredths, since
    // finer digits would only record the luck of the draws. Leaves out the prices below
    // `LOWEST_LISTED_PRICE`.
    pub fn to_json(&self) -> anyhow::Result<String> {
        let rounded_prices: BTreeMap<String, f64> = self
            .price_by_letters
            .iter()
            .filter(|&(_, &price)| price >= LOWEST_LISTED_PRICE)
            .map(|(letters, price)| (letters.to_lowercase(), (price * 100.0).round() / 100.0))
            .collect();
        Ok(serde_json::to_string_pretty(&rounded_prices)? + "\n")
    }
}
