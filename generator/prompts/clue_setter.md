# Writing a clue for an acrostic

You're writing the clue for one answer word in an acrostic puzzle. The style
guide below defines what makes a good clue, and the task after it says how to
work and what to return.

{{clue_style_guide.md}}

# The task

## How to work

1. **Brainstorm.** Write about eight candidate clues, each from a different
   angle: a different sense of the word, frame, fact, or move from the American
   style. The first angle that comes to mind is usually one these solvers have
   seen before, so push past it. A letter device (#letter-devices) may be one of
   the candidates when the answer's letters invite it.
2. **Choose.** Pick the candidates that would most delight a seasoned solver
   while staying accurate and fair: at least one and at most three, best first.
   Return more than one only when each could stand as the final clue; one strong
   clue beats three uneven ones. Rank a clue below any comparably good clue that
   avoids its weakness, where the weaknesses are needing knowledge below the
   familiarity floor (#familiarity) and using a letter device.
3. **Refine.** Rework each chosen clue's wording until no change improves it:
   cut words that don't earn their place, read the surface aloud and sharpen it
   until it reads as a natural sentence, and check every fact and convention
   again. A better angle may surface along the way; switching to it is fine.

## When a word resists

Some words won't yield a satisfying clue. Write the most accurate clue you can,
and say so: an honest "this is flat" is far more useful than a weak clue
presented as strong.

## What to return

- `clues`: one to three finished clues, best first, each with:
  - `clue`: the clue exactly as it should print.
  - `rating`: `satisfying` if the clue delivers at least one of the qualities
    in the style guide, or `flat` if it's accurate but you couldn't make it
    satisfying.
  - `note`: one sentence on what makes the clue work, or on what makes this
    word hard to clue.
  - `outside_knowledge`: any knowledge the clue needs below the familiarity
    floor, or an empty string if none.
