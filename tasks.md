# Tasks

Keep this file lean, so that it reads at a glance as the queue of open work.
Usually prune a finished task rather than marking it `[x]`, and keep each entry
to a sentence or two. Record any context worth keeping somewhere more durable,
such as a commit message or a code comment.

Status key: `[ ]` not started · `[~]` in progress · `[x]` done · `[-]` dropped

- [~] **Take candidate answers from `data/lexicon.json`** {#lexicon-source}
  - Note: the generator's `highs` feature chooses answers among the words that
    clear the floors in `answer_lexicon.rs`.
  - Open question: how can search results skew towards the best fitting words?
  - Open question: what is the impact on solvability and search time?
- [ ] **Reevaluate how puzzles use short words** {#short-answers} — the answer
      search caps each puzzle's answers of fewer than six letters at
      `SHORT_ANSWER_CAP`, zero for now, so the lexicon's short words never reach
      a puzzle. A small cap above zero is the likely direction.
  - Note: the 4- and 5-letter words that hold W, H, F, or Y were part of a
    prototype mix that matched the New York Times' answer reuse, so the cap may
    want room for those words.
  - Note: the lexicon's short words include abbreviations that clear the answer
    floors, such as `cfo` and `ufo`. A cap above zero may call for a rule about
    them.
  - Note: the lexicon lacks the rarer short words, even familiar ones such as
    `yodel` and `zesty`. Lowering wordfreq's cutoff for them from Zipf 2.5 to 2
    would add about 11,000 words, most of them junk.
- [ ] **Load `data/phrases.json` in the answer search** — the loader reads only
      `data/lexicon.json`.
  - Open question: how should a puzzle show an answer's word breaks? The Times
    marks nearly all of them in the clue, as `(2 wds.)` or `(hyph.)`.
  - Note: `GiveawayCheck` rejects a clue when one of its words shares a root
    with the answer. For a phrase that holds "the" or "of", it would reject
    every clue that holds the same word.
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
- [ ] **Tell satisfying puzzles from icky, uncomfortable, or dull ones** — the
      quote likely matters most. Strong language alone doesn't make a puzzle
      unsatisfying.
  - Open question: should the site leave out the unsatisfying puzzles, or list
    them separately?
- [ ] **Generate fresh puzzles** — run the `quote`, `letters`, and `answers`
      stages on each quote that stage 0 now accepts but has no puzzle, leaving
      the existing puzzles untouched. Then write clues for the answers new to
      the clue bank, ideally with Fable as the setter and Opus as the grader.

## Backlog

- [ ] **Run several puzzles at once in the answers stage** — `main.rs` runs one
      puzzle at a time, which the chat stage needs, but each HiGHS solve uses
      one thread, so the answers stage keeps only one core busy.
- [ ] **Cap the solves that one puzzle may take** — once the answer search gains
      its other planned steps, such as relaxed familiarity floors, rethink its
      steps and retries together under a reasonable cap on each puzzle's total.
  - Note: one puzzle can now take 32 solves: 8 steps, with or without room to
    spread at each of 4 count ranges, each solving up to 4 times.
  - Note: a quote whose words hold no letter twice repeats the same problems in
    its steps without room to spread.
  - Open question: do the retries for crowded letters (`excluded_sets` in
    `answer_search.rs`) still earn their solves? With room to spread required, 2
    of the repository's 225 puzzles needed a retry, and both spread on the
    first.
- [ ] **Make the chat stage's xd fallback independent of row order** — when none
      of phi4's clues pass, `create_clue` takes the answer's first clue in
      `build/xd/clues.tsv`, so the pick depends on the file's row order. The
      order seems to have changed already: the bank holds 1943–1968 New York
      Times clues for answers whose first clues in today's file are modern.
- [ ] **[maybe] Prune British spellings from `data/lexicon.json`** — it keeps
      words such as `centre` and `humour`, whose clues must then signal the
      spelling; the clue grader flags most clues that don't, but can miss some.
  - Note: pruning could run the English Speller Database's British detector over
    the lexicon once, offline.
  - Note: some British spellings, such as `theatre`, are considered acceptable
    in American crosswords even when they are unflagged.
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

### Multiplayer server

- [ ] **Renew the server's certificate** — the one for `ws.acrostic.club`
      expired on January 29, 2026, so browsers refuse to join a multiplayer
      room. The server reads its certificate only when it starts, so restart it
      afterwards.
- [ ] **Keep the old server running until the new one is copied** —
      `server/deploy.sh` stops the running server first, so a failed copy leaves
      multiplayer down.
  - Note: Linux refuses to overwrite the file of a running program, so copy the
    new one under another name first.
  - Note: the server uses unstable Rust features, so its build needs
    `RUSTC_BOOTSTRAP=1` on a stable compiler, as in `generator/deploy-site.sh`.

### Player

- [ ] **Keep a solver's saved letters when a multiplayer room can't connect** —
      the room's page never shows the saved letters, and typing one letter then
      saves over all of them. Every room fails to connect until the server's
      certificate is renewed.
- [ ] **Test the player in a browser** — nothing tests the pages in `player/`,
      so a change could break solving, saved progress, or old links to puzzles
      without anyone noticing.
- [ ] **Make the puzzle page's links work from the keyboard** — the page uses
      Tab and Enter to move between answers, so the keyboard can't reach or open
      a link such as "Enable multiplayer".
  - Open question: which keys should reach the links, given that solvers rely on
    Tab?

### Known data issues {#known-data-issues}

- [ ] **Prune clues that better clues outrank** — importing only adds, so the
      bank still holds clues that no puzzle names and no new puzzle would pick,
      such as the wrong "Daughter's son." for `nephew` and "Michele's husband on
      'The Office'." for `dwight`.
- [ ] **Keep answers without a satisfying clue out of new puzzles** — a few
      little-known names and terms in published puzzles, such as `bromwich` and
      `sahitya`, resisted every kind of clue.
- [ ] **Weed out banked clues that give their answer away** — such as "Stones
      set by the calendar" for `birthstones`. `GiveawayCheck` finds them, but
      judge each by hand, since it also flags some fair clues.

### Tidy-ups

- [ ] **Replace the word-list and trie globals with values passed down** —
      `FLAT_WORDS` and `FLAT_TRIE_TABLE` fill on first use and hand out
      `'static` references. Building both in `main` and sharing them through
      `Arc` would make every reader's dependency explicit, at the cost of
      reworking `PersistentFile`, `FlatTrieTable`, and `Search`.
- [ ] **Split `cluebank.rs` into smaller modules** — it holds tag building,
      storage, editing, importing, and two command wrappers in one file. Giving
      tag building and importing modules of their own would let a change to one
      of them be made without reading the rest.
- [ ] **Fix the clippy findings in the workspace's crates**
- [ ] **Share one fake chat client among the tests** — `tests/rpcs.rs` and
      `tests/joined_words.rs` each define their own.
- [ ] **Save the reply cache when a run fails** — `run_with_interrupts` returns
      the main future's error before running the cleanup that writes cached
      replies, so one failed model request loses every reply the run gathered.

## Long-term goals

- [ ] **Make puzzle generation deterministic, reproducible, and hermetic** —
      puzzle numbers must stay fixed forever, since completion is tracked by
      number. Anything else about a puzzle, such as the words it solves to, may
      change through a deliberate breaking change, but never as a side effect of
      some other change.
