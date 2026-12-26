// How strongly each puzzle favors each answer.
//
// Any answers that fit a puzzle serve it equally well; but by default, the search gravitates to a
// few convenient ones, such as NEPHEW. Giving each puzzle its own favorites leads different puzzles
// to different answers.

use rand::{Rng, SeedableRng};
use rand_xorshift::XorShiftRng;

use crate::answer_lexicon::letters_of;
use crate::stable_hash::stable_hash;

// How strongly a puzzle favors `answer`, such as `ice cream`: a random score from 0 to 1. The score
// depends only on the puzzle and the answer's letters, so adding an entry to the lexicon leaves
// every other entry's score unchanged.
pub fn score_answer(puzzle_number: usize, answer: &str) -> f64 {
    let letters = letters_of(answer);
    let seed = stable_hash(&format!("preference:{puzzle_number}:{letters}"));
    XorShiftRng::seed_from_u64(seed).gen_range(0.0..1.0)
}
