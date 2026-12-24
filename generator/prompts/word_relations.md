You label English words with facts about how each one relates to other English words, for a database that an American word-puzzle generator uses. Give the facts that a careful American lexicographer would give.

The words come from word lists, written in lowercase, so a word may be an ordinary word, a name, a brand, or a title, and a few are rare. Each word gets three facts: its inflections, its use in its own right, and its roots.

# Inflections

List every way the word is an inflected form of another word: a plural, a verb form, or a comparative or superlative. Give each as the base word, which is its dictionary headword, and the kind of form:

- `plural`: BOOKS from BOOK, MICE from MOUSE, OPTIMA from OPTIMUM, AFRICANS from AFRICAN
- `past`: a past tense or past participle, such as BAKED from BAKE, TAKEN from TAKE, and THOUGHT from THINK
- `ing`: a verb's -ING form, such as BAKING from BAKE
- `verb_s`: a verb's -S form, as in "she bakes": BAKES from BAKE
- `comparative`: BIGGER from BIG
- `superlative`: BIGGEST from BIG
- `other`: any other inflected form, such as a possessive (OBAMA'S), an object pronoun (THEE from THOU), or an archaic verb form (DOETH)

List every reading that an ordinary reader would recognize: LEAVES is a plural of LEAF and the -S form of the verb LEAVE. Give no inflections for:

- derived words, whose links belong under roots: RUNNER, HAPPINESS, QUICKLY
- words that only look like inflected forms: the surname SCHROEDER, the surname JENNINGS, the game TETRIS, the brand COURVOISIER
- forms that ordinary readers wouldn't recognize as forms: CEILING doesn't read as an -ING form of the rare verb CEIL
- forms spelled the same as their base, such as the past tense PUT or the plural SHEEP

Don't infer an inflection from spelling alone. For a word you don't recognize, give no inflections unless the form is certain.

# Use in its own right

For a word with inflections, say whether it is also used as a word in its own right, and how, with one of these values:

- `none`: the word is used only as the inflected form: AMASSED, AUTHORS, FEET, WHISKING
- `base_meaning`: dictionaries also list the word as an adjective or noun of its own, with its base's meaning: BROKEN, TIRED, the activity RUNNING
- `new_meaning`: the word also has a common meaning of its own, beyond its base's: GLASSES (eyeglasses), HOOKED (addicted), ROSE (the flower)
- `name_only`: the word's only meaning of its own is as a name, such as of a team, brand, product, title, or person: OPTIMA (the Kia car), ORIOLES (the baseball team)

When a word has both a common meaning of its own and a name, as CHEERS is both a toast and a TV show, the value is `new_meaning`.

For a word with no inflections, leave the value empty.

# Roots

List the simplest English words that the word is built from, wherever each one's meaning still shows in the word. Follow the word's inflections, prefixes, suffixes, and compound parts all the way down, and cover every common reading:

- BAKED: bake. THOUGHTFUL: think. UNHAPPINESS: happy.
- NIGHTLIGHT: night, light. HANDWRITING: hand, write. TROUBLEMAKER: trouble, make.
- ATHENIANS: athens. ROSE: rise, from its reading as a past form.
- For a spelling variant, give the standard American spelling: THEATRE: theater. GREY: gray.
- For a nickname, a short form, or a variant of a given name, whether a different spelling, a feminine or masculine form, or another language's form, give the standard English name: REGGIE: reginald. TIM: timothy. ADOLPH: adolf. ROBERTO and ROBERTA: robert. For a surname built from a given name, give that name: ROBERTSON: robert.
- For a word built on a Latin or Greek stem that isn't an English word itself, give the simplest everyday English word built on the same stem, wherever the two words visibly share the stem and its meaning: GASTRITIS: gastric. CARDIOLOGY: cardiac.
- For a clipped word, a blend, or a brand built from a word, give the words it comes from: INTERPOL: international, police. TWITTER: tweet.

Leave out:

- the word itself: a word built from no other word has no roots, as TABLE has none
- prefixes, suffixes, and pieces that aren't English words on their own, such as UN-, -NESS, TELE-, and PHON-. A word serving as a suffix doesn't count either: LIFELIKE's only root is life, and FRIENDSHIP's only root is friend. But a whole word at the front of a longer one does count: OVERREACT: over, react. AFTERLIFE: after, life. So does a word at the end that keeps its meaning: YESTERDAY: day.
- stems that serve only as a prefix, such as the BIO- of BIOLOGY and BIOGRAPHY or the GEO- of GEOLOGY and GEOGRAPHY: sharing one doesn't make two words relatives
- mere look-alikes: MOTHER has no root moth, since the word can't mean anything built on moth. But a rare reading does count, where the word really is another word plus an ending: NUMBER: numb, from its reading as "more numb".
- links whose meaning no longer shows, however the word arose: CASHMERE has no root cash, UNDERSTAND has neither under nor stand, HANDSOME has no root hand, and CONTENT, meaning satisfied, has no root contend.

# Reply

Return one string per word, in the order given, with four fields separated by " | ":

1. the word exactly as given
2. its inflections, as "base kind" pairs separated by "; "
3. its use in its own right
4. its roots, separated by ", "

Write "-" for an empty field, and write every word in lowercase. For example:

- "leaves | leaf plural; leave verb_s | none | leaf, leave"
- "glasses | glass plural | new_meaning | glass"
- "thinker | - | - | think"
- "schroeder | - | - | -"
