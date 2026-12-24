# Data

This folder holds data for the generator:

- `cluebank.json`: every clue written for each answer word. Its format is
  described in `generator/src/cluebank.rs`. Its newest clues were written with
  [`clue_setter.md`](../generator/prompts/clue_setter.md) and graded with
  [`clue_grading.md`](../generator/prompts/clue_grading.md).
- `lexicon.json`: candidate answer words, with metadata about each.
- `phrases.json`: candidate answer phrases, such as `ice cream` and
  `test-tube baby`, with the same metadata.
- `word_relations.json`: how words relate to one another, such as `leaves` to
  `leaf` and `leave`.

## The lexicon

`lexicon.json` rates English words as candidate puzzle answers. Each line holds
one word and its metadata:

```json
"spatula": {"familiarity": 7, "liveliness": 6, "name_knowledge": "none"},
```

Words appear as wordfreq writes them: lowercase, with any accents and
apostrophes. The file keeps every word that was rated, including the junk and
the poor answers, so that code can set its own cutoffs.

### The ratings

Both ratings run from 1 to 7. The rating prompt, linked at the end, gives the
full scales; in brief:

- **Familiarity** says how many American adults would know the word: recognize
  it as a word or a name and have a rough idea what it means or refers to. A 1
  means almost no one would, a 4 about half, a 5 most, and a 7 everyone.
- **Liveliness** says how good an answer the word would make, for a solver who
  knows it. A 1 is a poor answer, such as junk, an awkward form, or a grim word.
  A 2 is dull: jargon or a bland inflected form. A 4 is a solid ordinary answer,
  and a 6 is vivid, concrete, or fun.

The two are separate on purpose: an obscure word can still be lively, and an
everyday word can be dull. Each rating is one model's judgment, so expect some
noise word by word.

### Name knowledge

`name_knowledge` sorts names by how solvers come to know them. Familiarity is an
average over solvers, and for some names it hides a split: solvers who follow a
show or a sport know the name cold, while the rest draw a blank. The tag takes
one of three values:

- `pop_culture`: a name solvers know only by following entertainment, sports, or
  the news, such as an actor, a character, an athlete, or a politician known
  from news coverage.
- `general`: a name nearly every American picks up from school or everyday life,
  such as a place, an ordinary first name or surname, a brand, a holiday, or a
  figure from the history and literature taught in school.
- `none`: not a name. A name that is also an ordinary word, such as `turkey`,
  counts as `none`.

This tagging allows puzzle construction to hold names to a stricter familiarity
floor, pop culture names especially.

Every word carries the tag. Fame doesn't decide it: `clooney` is `pop_culture`
although nearly everyone knows George Clooney, and `aalborg` is `general`
although few Americans have heard of the city.

### How the words were chosen and rated

Most candidates are the words of six or more letters in wordfreq's English word
list, version 3.1.1. wordfreq blends word frequencies from several kinds of
text, such as subtitles, news, books, and Wikipedia. A word that only one kind
of text favors ranks low, as Wikipedia's markup and taxonomy terms do. The list
stops at a Zipf frequency of 1, about once per 100 million words.

- **Above Zipf 2**, about once per 10 million words: Claude Opus 5.5 rated every
  candidate.
- **Between Zipf 1 and 2**: Claude Haiku 5.5 first rated every candidate, with
  the same prompt. Opus then rated the words Haiku scored highly enough: a
  familiarity of 4 or more, or of 3 with a liveliness of 3 or more. Opus also
  rated a random sample of 2,000 words from this band. The other words that
  Haiku set aside are not in the file.

Two smaller sets complete the lexicon:

- **Short words**: the words of five or fewer letters in wordfreq's list at
  Zipf 2.5 or higher, spelled with plain letters and no letter three times in a
  row. Each word, or its base form, is also a lowercase entry in macOS's
  `/usr/share/dict/words`, which keeps out abbreviations and chat spellings.
- **Single words from the phrase list's sources**, such as `faultfinding`, which
  one source writes as `fault-finding`.

### How the names were tagged

Claude tagged each word, with a Haiku prefilter pass. Borderline names were
tagged several times and settled by vote, a few by hand, so expect some noise
among them, as with the ratings. Haiku's prompt is in
[`generator/prompts/name_knowledge_prefilter.md`](../generator/prompts/name_knowledge_prefilter.md),
and Opus's is in
[`generator/prompts/name_knowledge_decider.md`](../generator/prompts/name_knowledge_decider.md).

### The rating prompt

Each request sent the system prompt in
[`generator/prompts/lexicon_rating.md`](../generator/prompts/lexicon_rating.md),
then a batch of words, one per line. Replies had to match this JSON schema:

```json
{
  "type": "object",
  "properties": {
    "ratings": { "type": "array", "items": { "type": "string" } }
  },
  "required": ["ratings"],
  "additionalProperties": false
}
```

## The phrase list

`phrases.json` rates phrases and hyphenated compounds as candidate answers. It
takes the lexicon's layout, ratings, and name tags:

```json
"test-tube baby": {"familiarity": 5, "liveliness": 5, "name_knowledge": "none"},
```

Each phrase is spelled in lowercase as a current American dictionary prints it,
with its spaces, hyphens, and apostrophes. Spellings that differed only in those
marks, such as `yoga mat` and `yoga-mat`, are merged into one entry.

In some cases, phrases hold the same letters as lexicon entries: for example,
`ice cream` vs. `icecream` and `drag on` vs. `dragon`. Lexicon entries that are
simply run-together phrases were dropped, as evaluated by Claude with
[`generator/prompts/run_together_check.md`](../generator/prompts/run_together_check.md).

### How the phrases were chosen and rated

Answers must use up every letter of their quote, and W, H, F, and Y are the
hardest letters to use up. Answers that hold two or more of those four letters
are scarcest at E, A, R, N, O, L, I, and Y, the first letters that puzzle
sources supply most often. Most candidates come from a broad list. Others fill
that gap: each starts with one of those eight letters and holds two or more of
W, H, F, and Y.

- **The Brysbaert, Martínez, and Reviriego list**, which estimates with GPT-4o
  how familiar 417,118 English words and phrases are. The candidates are its
  phrases and hyphenated words of six or more letters with an estimated
  familiarity of 4.5 or higher on its 1-to-7 scale, plus the gap-filling ones
  from 3.5.
- **Wiktionary**: the gap-filling titles in its categories of English idioms and
  English phrasal verbs.
- **Freshly generated phrases**: phrases that Claude proposed to use up puzzles'
  hardest letters, or to fill the gap above.

Claude rated every candidate with
[`generator/prompts/phrase_rating.md`](../generator/prompts/phrase_rating.md),
the lexicon's rating prompt with a paragraph on phrases. Each batch mixed in
lexicon words as a check that the phrases' ratings sit on the lexicon's scale;
most of those words' new ratings fell within a point of their old ones. Claude
then gave each phrase its spelling and name tag, with
[`generator/prompts/phrase_labeling.md`](../generator/prompts/phrase_labeling.md).
A phrase whose standard spelling would change its letters is left out, as
`armour plate` is, which Claude respelled `armor plate`.

## Word relations

`word_relations.json` records how words relate to one another. This serves three
goals:

- Avoiding relatively less desirable inflected forms in answer words, such as
  `avoiding` in place of `avoid`.
- Avoiding near-duplication, such as cluing `avoid` in a puzzle whose quote
  contains the word `avoided`.
- Keeping a clue from giving its answer away with a related word, such as
  `title` in a clue for `retitled`.

Each word has one entry, in this form:

```json
"leaves": {
  "inflections": [["leaf", "plural"], ["leave", "verb_s"]],
  "use_in_own_right": "none",
  "roots": ["leaf", "leave"]
},
```

- **`inflections`**: every way the word is an inflected form of another word.
  Each item pairs the base word with the kind of form, as `["leaf", "plural"]`
  does for `leaves`. A form spelled the same as its base, such as the past tense
  `put`, lists none. The kinds are:
  - `plural`
  - `past`: a past tense or past participle
  - `ing`
  - `verb_s`: a verb's -S form, as in "she bakes"
  - `comparative`
  - `superlative`
  - `other`, such as a possessive
- **`use_in_own_right`**: whether an inflected form is also used as a word in
  its own right, and how. A word with no inflections reads `null`, and an
  inflected form reads one of these:
  - `none`: no use of its own, as for `amassed`
  - `base_meaning`: also an adjective or noun with its base's meaning, as for
    `broken`
  - `new_meaning`: a common meaning of its own, as for `glasses`
  - `name_only`: a meaning of its own only as a name, as for `orioles`, the
    baseball team
- **`roots`**: the simplest English words that the word is built from, through
  inflections, prefixes, suffixes, and compound parts, wherever each one's
  meaning still shows: `nightlight` lists `night` and `light`, while `cashmere`
  lists nothing. A rare reading counts too, as `number` lists `numb`. For three
  kinds of word, the list holds a related word instead of a part:
  - A spelling variant lists its standard American spelling, as `theatre` lists
    `theater`.
  - A nickname or another English form of a name lists the standard name, as
    `reggie` lists `reginald` and `roberta` lists `robert`.
  - A word built on a Latin or Greek stem lists an everyday English word with
    the same stem, as `gastritis` lists `gastric`.

  The list leaves out three kinds of related word on purpose:
  - The English form of a foreign name: `giovanni` doesn't list `john`, since a
    clue for one may fairly use the other. Names spelled nearly alike are the
    exception, as `roberto` lists `robert`.
  - The full name behind a nickname that's also an ordinary word with relatives
    of its own: `rob` doesn't list `robert`. Otherwise `robbery`, which lists
    `rob`, would count as a relative of `robert`.
  - A word that an abbreviation or a brand stands for but doesn't spell out:
    `costco` lists `cost` but not `company`.

  Many lists also skip a related word that other entries lead to: some stop at a
  word in between, as `knowledgeable` lists `knowledge` but not `know`, and
  others leave one out, as `bikers` lists `bike` but not `biker`. Finding every
  word that shares a root therefore means following both `roots` and the base
  words under `inflections` through their own entries.

The file covers every lexicon entry, plus the common words of three to five
letters that the lexicon lacks, such as `hands` and `john`.

Claude labeled the words with
[`generator/prompts/word_relations.md`](../generator/prompts/word_relations.md),
then weeded out unwanted roots with
[`root_link_check.md`](../generator/prompts/root_link_check.md) and
[`name_link_check.md`](../generator/prompts/name_link_check.md). Like the
ratings, each label is one model's judgment, so expect some noise word by word.
A few patterns are worth knowing:

- The least steady call is whether a past form such as `nourished` also serves
  as an adjective.
- Words of familiarity 1 or 2, which the answer search never uses, have the
  least complete roots.
- Some roots show only in the word's history, as `nuzzle` lists `nose`. They
  stay because some of them catch real giveaways.

## License and credits

`lexicon.json`, `phrases.json`, and `word_relations.json` adapt data from these
sources:

- [wordfreq](https://github.com/rspeer/wordfreq), by Robyn Speer, under the
  Creative Commons Attribution-ShareAlike 4.0 license
  ([CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/));
- the familiarity estimates of Marc Brysbaert, Gonzalo Martínez, and Pedro
  Reviriego, "Moving beyond word frequency based on tally counting: AI-generated
  familiarity estimates of words and phrases are an interesting additional index
  of language knowledge," _Behavior Research Methods_ 57, 28 (2025), available
  at <https://osf.io/c2yef/> under the Creative Commons Attribution 4.0 license
  ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/));
- the page titles in [Wiktionary](https://en.wiktionary.org/)'s categories of
  English idioms and English phrasal verbs, under CC BY-SA 4.0.

Since wordfreq's and Wiktionary's data are licensed under CC BY-SA 4.0, both
files are too. The adaptation changes the sources' data in these ways:

- It keeps only the entries chosen above.
- It drops their frequencies and familiarity estimates.
- It respells some phrases.
- It adds a few rare number words that wordfreq lacks.
- It adds metadata about each entry.

The metadata, and some of the candidate phrases, were made with Claude, by
Anthropic.

wordfreq's data draws on these sources, which its authors credit:

- the SUBTLEX word lists by Marc Brysbaert and others, which are freely
  available at <http://crr.ugent.be/programs-data/subtitle-frequencies>;
- OpenSubtitles (<http://www.opensubtitles.org/>), through the OPUS
  OpenSubtitles 2018 corpus;
- the Google Books Ngram Viewer (<http://books.google.com/ngrams>);
- Wikipedia, the Leeds Internet Corpus, and ParaCrawl.
