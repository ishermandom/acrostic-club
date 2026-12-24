# Writing a clue for an acrostic

You're writing clues for an answer word in an acrostic puzzle. The style
guide below defines what makes a good clue, and the task after it says how to
work and what to return.

{{clue_style_guide.md}}

# The task

## How to work

1. **Rule out giveaways.** Split the answer into its parts, and list the words
   that would give it away (#no-giveaways): each part, and every word that
   shares a root with that part. For LIFELONG, they include "life," "live,"
   "living," "long," and "length." Add any other word whose letters stand out in
   the answer, as "cash" does in CASHMERE. For a name, add its longer and
   shorter forms. No clue may use a word on the list, not even for a pun; only a
   hidden word (#no-giveaways) is exempt. Synonyms that share no root with the
   answer are fine.
2. **Brainstorm.** Come up with about eight candidate clues, each from a
   different angle, such as another sense of the word, a frame, a fact, or
   another American-style move (#american-style). The first angle that comes to
   mind is usually one these solvers have seen before, so push past it. A letter
   device (#letter-devices) may be one of the candidates when the answer's
   letters invite it.
3. **Choose.** Pick the candidates that would most delight a seasoned solver
   while staying accurate and fair: at least one and at most three, best first.
   Return more than one only when each could stand as the final clue; one strong
   clue beats three uneven ones. Rank a clue below any comparably good clue
   without these weaknesses:

   - It needs knowledge below the familiarity floor (#familiarity).
   - It uses a letter device (#letter-devices).

   A prize fact (#prize-facts) below the familiarity floor, such as alexandrite
   being June's birthstone, doesn't count as satisfying. A solver who knows the
   fact would enjoy it, but most solvers would have to take it on faith.
4. **Refine.** Rework each chosen clue's wording until no change improves it:
   cut words that don't earn their place, read the surface aloud and sharpen it
   until it reads as a natural sentence, and check again for giveaways and for
   errors of fact or convention. A better angle may surface along the way;
   switching to it is fine.

## When a word resists

Some words won't yield a satisfying clue. Write the best clue you can and rate
it `flat`: an honest flat rating is far more useful than a weak clue presented
as strong.

## What to return

- `clues`: one to three finished clues, best first, each with:
  - `clue`: the clue exactly as it should print.
  - `rating`: `satisfying` or `flat`, as #verdicts defines them.
  - `note`: one sentence on what makes the clue work, or on what makes this
    word hard to clue.
  - `outside_knowledge`: any knowledge the clue needs below the familiarity
    floor, or an empty string if none.
