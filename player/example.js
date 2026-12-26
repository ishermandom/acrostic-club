// The landing page's example, a tiny acrostic that shows newcomers how the puzzles work.

// Each answer's `squareNumbers` say where its letters go in the quotation, whose letters are
// numbered from 1. The clues are written for this page: one from the clue bank would give away an
// answer in any puzzle that used it.
const EXAMPLE = {
    quotation: "PERSUASION IS OFTEN MORE EFFECTUAL THAN FORCE",
    answers: [
        {
            answer: "AFFECTION",
            clue: "A hug shows it",
            squareNumbers: [6, 14, 23, 2, 26, 15, 8, 9, 10],
        },
        {
            answer: "EARMUFFS",
            clue: "Fuzzy pair worn in the snow",
            squareNumbers: [16, 29, 3, 18, 5, 24, 35, 4],
        },
        {
            answer: "SCREENSHOT",
            clue: "Proof of a text message, often",
            squareNumbers: [7, 38, 20, 21, 22, 17, 12, 32, 13, 27],
        },
        {
            answer: "ORIOLE",
            clue: "Bird that weaves a hanging nest",
            squareNumbers: [19, 37, 11, 36, 30, 25],
        },
        {
            answer: "PEANUT",
            clue: "Legume that passes for a nut",
            squareNumbers: [1, 39, 33, 34, 28, 31],
        },
    ],
};

// Creates a square that holds a letter, with the letter's number in the corner.
function createSquare(letter, squareNumber) {
    const cornerNumber = document.createElement("small");
    cornerNumber.append(squareNumber);

    const square = document.createElement("span");
    square.className = "square";
    square.dataset.number = squareNumber;
    square.append(cornerNumber, letter);
    return square;
}

// Creates a row of squares that spells a word.
function createSquares(word, squareNumbers) {
    const squares = document.createElement("span");
    squares.className = "squares";
    squares.append(...squareNumbers.map((squareNumber, i) => createSquare(word[i], squareNumber)));
    return squares;
}

// Highlights an answer's letters in the quotation and in the answer, whose first letter stays yellow.
function highlightAnswer({ squareNumbers }) {
    for (const square of document.querySelectorAll("#how-acrostics-work .square")) {
        const isHighlighted = squareNumbers.includes(Number(square.dataset.number));
        square.classList.toggle("is-highlighted", isHighlighted);
    }
}

// Fills in the example. Pointing at an answer highlights its letters.
function showExample() {
    let letterCount = 0;
    for (const word of EXAMPLE.quotation.split(" ")) {
        const squareNumbers = Array.from(word, () => ++letterCount);
        document.getElementById("example-quotation").append(createSquares(word, squareNumbers));
    }

    for (const answer of EXAMPLE.answers) {
        const item = document.createElement("li");
        item.append(createSquares(answer.answer, answer.squareNumbers), answer.clue);
        // A finger counts as a pointer too, so tapping an answer also highlights it.
        item.addEventListener("pointerenter", () => highlightAnswer(answer));
        document.getElementById("example-answers").append(item);
    }
    highlightAnswer(EXAMPLE.answers[0]);
}

showExample();
// The puzzle page names each save after its puzzle's file, as in `./puzzles/puzzle1455.json`. A
// solver with a save already knows how acrostics work.
if (Object.keys(localStorage).some((key) => key.startsWith("./puzzles/"))) {
    document.getElementById("how-acrostics-work").open = false;
}
