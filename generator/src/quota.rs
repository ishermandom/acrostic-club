use acrostic_core::letter::Letter;

use crate::answer_lexicon::LexiconEntry;
use crate::integer_program::Bound;

// How many of a puzzle's answers may be of one kind, such as at most 2 names.
#[derive(Clone, Copy, Debug)]
pub struct Quota {
    pub kind: AnswerKind,
    pub bound: Bound,
}

impl Quota {
    // Whether `answers` meet the quota.
    pub fn is_met_by(self, answers: &[&LexiconEntry]) -> bool {
        self.bound.allows(self.count(answers))
    }

    // Whether `answers` already include as many of the quota's kind as the quota allows.
    pub fn is_full(self, answers: &[&LexiconEntry]) -> bool {
        let limit = self.bound.highest();
        limit.is_some_and(|limit| self.count(answers) >= limit)
    }

    // How many of `answers` are of the quota's kind.
    fn count(self, answers: &[&LexiconEntry]) -> usize {
        answers
            .iter()
            .filter(|answer| self.kind.includes(answer))
            .count()
    }
}

// The kinds of answer that have quotas. One answer may be of several kinds: ICE CREAM is a phrase,
// and it also contains an E.
#[derive(Clone, Copy, Debug)]
pub enum AnswerKind {
    InflectedForm,
    Name,
    Phrase,
    // An answer of fewer than 6 letters, such as GLOBE.
    Short,
    WithLetter(Letter),
    WithLiveliness(u8),
    WithFamiliarity(u8),
}

impl AnswerKind {
    // Whether `entry` is of this kind.
    pub fn includes(self, entry: &LexiconEntry) -> bool {
        match self {
            AnswerKind::InflectedForm => entry.is_inflected,
            AnswerKind::Name => entry.is_name,
            AnswerKind::Phrase => entry.is_phrase,
            AnswerKind::Short => entry.letters.count() < 6,
            AnswerKind::WithLetter(letter) => entry.letters[letter] > 0,
            AnswerKind::WithLiveliness(rating) => entry.liveliness == rating,
            AnswerKind::WithFamiliarity(rating) => entry.familiarity == rating,
        }
    }
}
