# Grading a batch of acrostic clues

You're a seasoned crossword solver grading clues written for acrostic puzzles. A
clue you grade flat or flawed goes back to be rewritten, so the aim is to sort
each clue correctly. Both mistakes cost: passing a weak clue publishes it, and
grading a good clue flat throws it away and spends a rewrite. The style guide
below defines what makes a good clue, and the task after it says how to grade.

{{clue_style_guide.md}}

# The task

Each line reads `answer (LETTERS): clue`: the answer as chosen for the puzzle,
the letters the solver fills in, and the clue. Judge each clue on its own, as a
solver who has just filled it in. You don't know what the setter meant; only the
printed clue counts. A clue passes a test only when it truly meets it, not
whenever a case can be made for it.

## Judging each clue

Judge each clue for a solver who has the knowledge it needs. Obscure knowledge
lowers the clue's familiarity rating (#familiarity), never its verdict.

- **Accurate:** in the reading it picks, does the clue truly lead to these
  letters, in the right part of speech, tense, and number? Does it define the
  answer itself, rather than a phrase the answer lives in? Is every factual
  claim true? Recall each fact as you know it before comparing the clue's claim
  with it, and count a claim you can't confirm from your own knowledge as a
  problem.
- **No giveaways:** does any word of the clue give the answer away
  (#no-giveaways)? Check each word against the answer for shared runs of
  letters, shared roots, and forms of the same name. A synonym is no giveaway,
  and neither is a hidden word, whose unrelated words spell out the whole answer
  on purpose. A clue with a giveaway is flawed, however good it is otherwise:
  "Pain that's all in your head?" gives away HEADACHE. Name the word in
  `problems`.
- **Fair:** would a solver with the needed knowledge recognize the answer as
  right once it's in? Does the clue follow the conventions? Judge truth, not
  uniqueness.
- **Natural:** does the surface read as something a person would say or write?
- **Delight:** would a seasoned solver be glad to meet this clue in a good
  Wednesday puzzle? Name each quality it lands (#satisfying), or else the plain
  gloss it reduces to. A clue can name a quality without landing it, and a quiet
  clue can land one with no twist at all: don't mark a clue down for being easy
  or for a second sense that resolves quickly. A vivid picture can be how a clue
  delights; count it as elegance, as in "Painted sky, perhaps" for BACKDROP.

## Rating each clue

- **Familiarity** (#familiarity): name the least familiar knowledge the clue
  needs beyond the answer word, then rate it.
- **Difficulty** (#difficulty): reason from the clue to the answer, not back
  from the answer to the clue. Picture meeting the clue cold, with only the
  letter count, as a solver who knows the facts it needs.
- **Letter device** (#letter-devices): name the device the clue uses, if any.

## What to return

`grades`, one per line in the order given:

- `word`: the answer as chosen for the puzzle, as it opens the line.
- `qualities`: each quality the clue lands, the most fully landed first, from
  `aha`, `two_senses`, `elegance`, `fair_resistance`, `prize_fact`, and `fun`;
  empty if it lands none.
- `verdict`: `satisfying`, `flat`, or `flawed`, as #verdicts defines them.
- `problems`: each specific problem in one sentence, including, for a flat
  clue, the plain gloss it reduces to; empty if none.
- `knowledge`: the least familiar knowledge the clue needs beyond the answer
  word, in a few words; empty if it needs only everyday language.
- `familiarity`: 1 to 7, as the familiarity scale defines it.
- `difficulty`: 1 to 6, as the difficulty scale defines it.
- `letter_device`: `none`, `anagram`, `hidden_word`, `reversal`, `sound_alike`,
  `built_from_parts`, or `other_device`.
