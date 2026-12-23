#[cfg(feature = "highs")]
use std::sync::Arc;

#[cfg(not(feature = "highs"))]
use anyhow::Context;

use crate::add_letters::add_letters;
#[cfg(feature = "highs")]
use crate::answer_search::{AnswerSearch, add_answers};
use crate::clues::{ClueClient, add_chat, preview_chat};
use crate::command_line::PuzzleStage;
use crate::joined_words::{JoinedWordBank, joined_word_bank_path};
use crate::maintenance::rebuild_cells::rebuild_cells_in_files;
use crate::quote::{QuoteCatalog, add_quote};
#[cfg(not(feature = "highs"))]
use crate::search::add_answers;
#[cfg(not(feature = "highs"))]
use crate::trie_table::{FLAT_TRIE_TABLE, FlatTrieTable};
use crate::util::interrupt::CleanupSender;
#[cfg(not(feature = "highs"))]
use crate::util::lazy_async::CloneError;

// A puzzle stage holding the inputs it shares across puzzles. Loading them before the first puzzle
// reports a missing input once, as an error. Inside `main`'s loop over puzzles, a missing file
// instead means a puzzle that doesn't exist, which the loop skips without printing anything.
pub enum LoadedPuzzleStage {
    Quote(QuoteCatalog),
    Letters,
    // With the `highs` feature, the answers stage chooses among the lexicon's rated words by
    // integer programming.
    #[cfg(feature = "highs")]
    Answers(Arc<AnswerSearch>),
    // Without it, the answers stage runs the annealing search over the word-list tries.
    #[cfg(not(feature = "highs"))]
    Answers(&'static FlatTrieTable),
    Chat {
        client: ClueClient,
        // Whether to show the clues without saving them.
        is_dry_run: bool,
    },
    RebuildCells,
}

impl LoadedPuzzleStage {
    // Loads the inputs that `stage` shares across puzzles. Only the chat stage reads `cleanup`,
    // `model`, and `is_dry_run`.
    pub async fn load(
        stage: PuzzleStage,
        cleanup: CleanupSender,
        model: &str,
        is_dry_run: bool,
    ) -> anyhow::Result<Self> {
        Ok(match stage {
            // Repairing the quotes and finding the duplicates among them takes a pass over the
            // whole quote list.
            PuzzleStage::Quote => {
                let joined_word_bank = JoinedWordBank::read(&joined_word_bank_path()).await?;
                Self::Quote(QuoteCatalog::load(joined_word_bank).await?)
            }
            PuzzleStage::Letters => Self::Letters,
            #[cfg(feature = "highs")]
            PuzzleStage::Answers => Self::Answers(Arc::new(AnswerSearch::load().await?)),
            // Without the `highs` feature, the answers stage searches tries built from the word
            // list.
            #[cfg(not(feature = "highs"))]
            PuzzleStage::Answers => {
                let trie_table =
                    FLAT_TRIE_TABLE.get().await.clone_error_static().context(
                        "The answers stage needs the word list that `global dict` builds",
                    )?;
                Self::Answers(trie_table)
            }
            // Building the clue client loads the lemma list, the word relations, and the clue
            // database.
            PuzzleStage::Chat => Self::Chat {
                client: ClueClient::new(cleanup, model).await?,
                is_dry_run,
            },
            PuzzleStage::RebuildCells => Self::RebuildCells,
        })
    }

    // Runs the stage on the puzzle numbered `puzzle_number`.
    pub async fn run(&self, puzzle_number: usize) -> anyhow::Result<()> {
        match self {
            Self::Quote(quote_catalog) => add_quote(puzzle_number, quote_catalog).await?,
            Self::Letters => add_letters(puzzle_number).await?,
            #[cfg(feature = "highs")]
            Self::Answers(search) => add_answers(puzzle_number, search).await?,
            #[cfg(not(feature = "highs"))]
            Self::Answers(trie_table) => add_answers(puzzle_number, trie_table).await?,
            Self::Chat {
                client,
                is_dry_run: true,
            } => preview_chat(puzzle_number, client).await?,
            Self::Chat {
                client,
                is_dry_run: false,
            } => add_chat(puzzle_number, client).await?,
            Self::RebuildCells => rebuild_cells_in_files(puzzle_number).await?,
        }
        Ok(())
    }
}
