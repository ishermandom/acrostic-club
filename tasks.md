# Tasks

Keep this file lean, so that it reads at a glance as the queue of open work.
Usually prune a finished task rather than marking it `[x]`, and keep each entry
to a sentence or two. Record any context worth keeping somewhere more durable,
such as a commit message or a code comment.

Tasks are grouped by milestone. The first two milestones matter most, in that
order; the rest are in no particular order.

Status key: `[ ]` not started · `[~]` in progress · `[x]` done · `[-]` dropped

---

## Answers for fresh puzzles {#fresh-answers}

**Goal:** choose the answers for a fresh batch of puzzles with the HiGHS solver,
after finishing or dropping the changes below that affect which answers it
chooses.

- [ ] **Relax the familiarity floors for quotes with no solution**
      {#relaxed-floors} — the floors in `answer_lexicon.rs` keep out answers
      that too few solvers know. When even the search's last step finds no
      answers that fit a quote, try again with lower floors, for that puzzle
      alone.
  - Note: lower `POP_CULTURE_COMBINED_FLOOR`, which weighs familiarity together
    with liveliness, from 13 to 12 and then 11. Only then lower
    `FAMILIARITY_FLOOR` from 3 to 2. The floors on liveliness alone stay put.
  - Note: a floor of 2 also needs a change to `FAMILIARITY_SHARES`. It covers
    ratings 3 to 7, and the search fails on a candidate rated outside them.
- [ ] **Cap the solves that one puzzle may take** — rethink the answer search's
      steps together under a reasonable cap on each puzzle's total. Depends on
      #relaxed-floors, which adds to those steps.
  - Note: one puzzle can now take 9 solves: one from the shortlist, then one
    with and one without room to spread at each of 4 count ranges.
  - Note: a quote whose words hold no letter twice repeats the same problems in
    its steps without room to spread.
- [ ] **Label the words that only phrases use** {#phrase-word-relations} — about
      220 words, such as `limos`, lack an entry in `data/word_relations.json`.
      About 40 of the phrases that use them are inflected forms such as STRETCH
      LIMOS, which may appear beside LIMO and escapes the cap on inflected
      forms.
- [ ] **Keep answers without a satisfying clue out of new puzzles** — a few
      little-known names and terms in published puzzles, such as `bromwich` and
      `sahitya`, resisted every kind of clue.
  - Note: neither can be an answer today: the lexicon lacks `sahitya`, and the
    floors keep out `bromwich`. But #relaxed-floors would let `bromwich` back
    in.
- [ ] **[maybe] Add rarer short words to the lexicon** — it lacks familiar ones
      such as `yodel` and `zesty`. Lowering wordfreq's cutoff for short words
      from Zipf 2.5 to 2 would add about 11,000 words, most of them junk.
- [ ] **[maybe] Keep out words that the quote spells across a space** — the
      answer I DIG IT keeps out the answer DIGIT, but a quote that says "I dig
      it" doesn't. `run_together_stretches` in `answer_lexicon.rs` finds such
      words.
- [ ] **[maybe] Prune British spellings from `data/lexicon.json`** — it keeps
      words such as `centre` and `humour`, whose clues must then signal the
      spelling; the clue grader flags most clues that don't, but can miss some.
  - Note: pruning could run the English Speller Database's British detector over
    the lexicon once, offline.
  - Note: some British spellings, such as `theatre`, are considered acceptable
    in American crosswords even when they are unflagged.
- [ ] **Run several puzzles at once in the answers stage** — `main.rs` runs one
      puzzle at a time, which the chat stage needs, but each HiGHS solve uses
      one thread, so the answers stage keeps only one core busy.
- [ ] **Choose the fresh puzzles' answers** — run the `quote`, `letters`, and
      `answers` stages on each quote that stage 0 now accepts but has no puzzle,
      leaving the existing puzzles untouched.
  - Note: build the generator with the `highs` feature. Without it, the answers
    stage runs the older search (#older-search).
  - Note: if the word lists, the word relations, or the answer search's rules
    have changed since `data/answer_prices.json` was learned, learn the prices
    again first ("Answer prices" in `data/README.md`).

---

## Clues for fresh puzzles

**Goal:** give the fresh puzzles satisfying clues that give away neither an
answer nor the source.

- [ ] **Keep a clue from sharing a root with the puzzle's other answers** — a
      clue reading "north" gives away NORTHWARD. `WordRelations::roots_of` gives
      each word's roots.
- [ ] **Keep clues from naming the puzzle's source** — the answers' first
      letters spell it out, so a clue naming its author or work gives it away.
- [ ] **Keep a clue from sharing a long run of letters with its answer** — as
      "cash" would in a clue for CASHMERE, without flagging generic endings such
      as "-tion".
- [ ] **Tell hidden-word clues from giveaways** — `GiveawayCheck` rejects every
      clue that spells out its answer, even one that hides it on purpose, as "a
      saga that baffles" hides AGATHA. `clue_style_guide.md` #no-giveaways says
      which hidden words are fine.
- [ ] **Let a phrase's clue hold the phrase's small words** {#phrase-giveaways}
      — `GiveawayCheck` rejects a clue when one of its words shares a root with
      the answer. For a phrase that holds "the" or "of", it rejects every clue
      that holds the same word. `REPEATABLE_QUOTE_ROOTS` in `answer_search.rs`
      lists the commonest of them.
- [ ] **Show a phrase answer's word breaks** {#phrase-word-breaks} — the answer
      search chooses phrases such as ICE CREAM, but a puzzle shows solvers only
      the letters. The New York Times marks nearly every break in the clue, as
      `(2 wds.)` or `(hyph.)`.
- [ ] **Find an answer's clues by its letters** — the clue bank looks up an
      answer's exact spelling, so about 300 answers miss clues listed under
      another one: BUBBLE WRAP's are under `bubblewrap`, and FABERGÉ's under
      `faberge`.
- [ ] **Write the fresh puzzles' clues** — cover the answers new to the clue
      bank, ideally with Fable writing the clues and Opus grading them. Depends
      on #fresh-answers.

---

## Puzzle curation

**Goal:** steer solvers toward the puzzles that are satisfying to solve.

- [ ] **Tell satisfying puzzles from icky, uncomfortable, or dull ones** — the
      quote likely matters most. Strong language alone doesn't make a puzzle
      unsatisfying.
  - Open question: should the site leave out the unsatisfying puzzles, or list
    them separately?

---

## Clue bank cleanup

**Goal:** rid the clue bank of clues that no puzzle should use.

- [ ] **Prune clues that better clues outrank** — importing only adds, so the
      bank still holds clues that no puzzle names and no new puzzle would pick,
      such as the wrong "Daughter's son." for `nephew` and "Michele's husband on
      'The Office'." for `dwight`.
- [ ] **Weed out banked clues that give their answer away** — such as "Stones
      set by the calendar" for `birthstones`. `GiveawayCheck` finds them, but
      judge each by hand, since it also flags some fair clues.

---

## Keyboard access in the player

**Goal:** let solvers use the whole puzzle page from the keyboard.

- [ ] **Make the puzzle page's links work from the keyboard** — the page uses
      Tab and Enter to move between answers, so the keyboard can't reach or open
      a link such as "Acknowledgements".
  - Open question: which keys should reach the links, given that solvers rely on
    Tab?

---

## Reproducible puzzle generation

**Goal:** make puzzle generation deterministic, reproducible, and hermetic.
Puzzle numbers must stay fixed forever, since completion is tracked by number.
Anything else about a puzzle, such as the words it solves to, may change through
a deliberate breaking change, but never as a side effect of some other change.

- [ ] **Decide how to keep a puzzle's answers the same on every machine** —
      HiGHS may choose different answers depending on how it was compiled. The
      fresh puzzles needn't wait for this.
- [ ] **Make the chat stage's xd fallback independent of row order** — when none
      of phi4's clues pass, `create_clue` takes the answer's first clue in
      `build/xd/clues.tsv`, so the pick depends on the file's row order. The
      order seems to have changed already: the bank holds 1943–1968 New York
      Times clues for answers whose first clues in today's file are modern.

---

## The older answer search {#older-search}

**Goal:** settle whether to keep the simulated-annealing search that chose
answers before HiGHS. The answers stage still runs it unless the generator is
built with the `highs` feature.

- [ ] **Decide whether to retire the older answer search** — decide this first,
      since retiring it would drop the other tasks in this milestone.
  - Open question: may building the generator require CMake? HiGHS needs it.
- [ ] **Take the older search's answers from `data/lexicon.json`**
      {#lexicon-source} — it draws on the most frequent words in Wikipedia,
      while the HiGHS search already chooses among the lexicon's rated words.
  - Open question: how can search results skew towards the best fitting words?
  - Open question: what is the impact on solvability and search time?
- [ ] **Revisit the 15,000-word cap on the tries** — the word-pair trie likely
      held the cap down; weigh how many more puzzles a higher cap solves against
      more obscure answers and slower searches.
  - Note: #lexicon-source could replace the cap with rating bars.
- [ ] **Spread answers across anagrams** — `Search::get_words` turns each trie
      entry into the most frequent word with its first letter and letters, so
      puzzles can use `abroad` but never `aboard`. A step after the search could
      choose among the anagrams instead.
- [ ] **Decide how `randomize1` should treat six-letter answers** — it only
      swaps an answer for a shorter word, but the tries hold no word under six
      letters, so it never changes a six-letter answer. On 40 sample puzzles,
      about three quarters of its searches found no word. Its `old.count() > 4`
      check suggests it expected five-letter words.
- [ ] **Replace the word-list and trie globals with values passed down** —
      `FLAT_WORDS` and `FLAT_TRIE_TABLE` fill on first use and hand out
      `'static` references. Building both in `main` and sharing them through
      `Arc` would make every reader's dependency explicit, at the cost of
      reworking `PersistentFile`, `FlatTrieTable`, and `Search`.

---

## Generator tidy-ups

**Goal:** make the generator's code easier to change, and keep a failed run from
losing work.

- [ ] **Split `cluebank.rs` into smaller modules** — it holds tag building,
      storage, editing, importing, and two command wrappers in one file. Giving
      tag building and importing modules of their own would let a change to one
      of them be made without reading the rest.
- [ ] **Share one fake chat client among the tests** — `tests/rpcs.rs` and
      `tests/joined_words.rs` each define their own.
- [ ] **Save the reply cache when a run fails** — `run_with_interrupts` returns
      the main future's error before running the cleanup that writes cached
      replies, so one failed model request loses every reply the run gathered.
