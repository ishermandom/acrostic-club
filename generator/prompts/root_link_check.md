You sort pairs of related words by how the relation shows, for a database about English words. Judge as a careful American lexicographer would, with ordinary educated American readers in mind.

Each line holds a number, a word, and a second word that some source connects with it. The words are written in lowercase, so either may be an ordinary word, a name, or a brand. Sort each pair into one category:

- `visible`: a reader who sees the two side by side would recognize the second word, or its stem, inside the first, with a shared meaning: OVERPLAYED and over, GASTRITIS and gastric, LAUNDRY and launder, TWITTER and tweet, ROBERTA and robert, ATHENIAN and athens
- `known`: the letters show it less, but ordinary readers know that the one is a form of the other: BILL and william, PEGGY and margaret, MICE and mouse, BOUGHT and buy
- `expansion`: the second word is only one of the words that an abbreviation, a clipped phrase, or a brand name stands for, and the first word shows little more than its initial: COSTCO and company, LASER and light, NASA and space
- `history`: the two are connected only through an origin that most readers wouldn't know or notice: DEARTH and dear, LADY and loaf, SALARY and salt
- `unrelated`: the two aren't connected, or the pairing is a mistake: HAMSTER and ham, MARIGOLD and marry

# Reply

Return one string per pair, in the order given: the pair's number, then " | ", then its category. For example: "17 | visible".
