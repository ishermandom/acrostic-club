// Tells whether a clue gives its answer away by using the answer itself or a related word, as
// "north" would in a clue for NORTHWARD.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::lemma::{LEMMA, Lemma};
use crate::string::LetterString;
use crate::util::lazy_async::CloneError;
use crate::word_relations::WordRelations;

// Checks clues for giveaways, holding the word lists that say which words are related.
pub struct GiveawayCheck {
    // Gives the roots that words are built from.
    word_relations: WordRelations,
    // Gives the base word of an inflected form that `word_relations` leaves out, such as TYPE for
    // TYPED.
    lemma: Arc<Lemma>,
}

impl GiveawayCheck {
    // Reads the word relations from `data/` and the lemma list from `build/`.
    pub async fn load() -> anyhow::Result<Self> {
        let lemma = LEMMA.get().await.clone_error_static()?.clone();
        Ok(Self::new(WordRelations::load().await?, lemma))
    }

    pub fn new(word_relations: WordRelations, lemma: Arc<Lemma>) -> Self {
        Self {
            word_relations,
            lemma,
        }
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
        let answer_roots = self.roots_with_lemma_list(answer);
        !self.roots_with_lemma_list(clue).is_disjoint(&answer_roots)
    }

    // Every root of the words in `text`, including the roots that only the lemma list leads to. The
    // word relations leave out some everyday inflected forms, such as "typed", and the lemma list
    // supplies their base words.
    fn roots_with_lemma_list(&self, text: &str) -> BTreeSet<String> {
        let mut roots = self.word_relations.roots_of_text(text);
        // Skip the lemma list for a word with an entry in the word relations, since some of the
        // list's links would mislead: it calls "some" a form of "an".
        let base_word_roots: Vec<String> = roots
            .iter()
            .filter(|word| self.word_relations.morphology(word).is_none())
            .flat_map(|word| self.lemma.canonicals(word))
            .flat_map(|base_word| self.word_relations.roots_of(base_word))
            .collect();
        roots.extend(base_word_roots);
        roots
    }
}

// Whether the answer's letters appear in a row in the clue, ignoring spaces and punctuation.
fn is_spelled_out(answer: &str, clue: &str) -> bool {
    let answer_letters = LetterString::from_str(answer);
    LetterString::from_str(clue)
        .windows(answer_letters.len())
        .any(|letters| letters == &*answer_letters)
}
