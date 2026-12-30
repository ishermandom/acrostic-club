// Tells whether a clue gives its answer away by using the answer itself or a related word, as
// "north" would in a clue for NORTHWARD.

use crate::string::LetterString;
use crate::word_relations::WordRelations;

// Checks clues for giveaways.
pub struct GiveawayCheck {
    // Gives the roots that words are built from.
    word_relations: WordRelations,
}

impl GiveawayCheck {
    // Reads the word relations from `data/`.
    pub async fn load() -> anyhow::Result<Self> {
        Ok(Self::new(WordRelations::load().await?))
    }

    pub fn new(word_relations: WordRelations) -> Self {
        Self { word_relations }
    }

    // Whether `clue` gives `answer` away, in either of two ways:
    //
    // - The clue spells the answer out, even across words, as "ice cream" does ICECREAM. A clue
    //   that hides the answer on purpose counts too, as "every consultant" hides SULTAN, since the
    //   check can't tell it from an accident.
    // - A word of the clue shares a root with the answer, as "title" does with RETITLED and
    //   "buying" does with BOUGHT.
    pub fn gives_away(&self, answer: &str, clue: &str) -> bool {
        is_spelled_out(answer, clue) || self.shares_root(answer, clue)
    }

    // Whether a word of the clue shares a root with the answer, or with one word of an answer such
    // as HALF-LIFE. Each word counts as a root of itself. A root inside a longer word doesn't
    // count, so "phone" doesn't give away SOMEONE by holding the letters of "one".
    fn shares_root(&self, answer: &str, clue: &str) -> bool {
        let answer_roots = self.word_relations.roots_of_text(answer);
        let clue_roots = self.word_relations.roots_of_text(clue);
        !clue_roots.is_disjoint(&answer_roots)
    }
}

// Whether the answer's letters appear in a row in the clue, ignoring spaces and punctuation.
fn is_spelled_out(answer: &str, clue: &str) -> bool {
    let answer_letters = LetterString::from_text(answer);
    LetterString::from_text(clue)
        .windows(answer_letters.len())
        .any(|letters| letters == &*answer_letters)
}
