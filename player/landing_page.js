// The landing page's list of every puzzle.

// Creates an element with the given class and children. A string child becomes text.
function createElement(tag, className, ...children) {
    const element = document.createElement(tag);
    element.className = className;
    element.append(...children);
    return element;
}

// Creates a link that opens a puzzle, and shows its number and sample clue.
function createPuzzleLink(puzzle) {
    const link = createElement(
        "a",
        "puzzle-entry",
        createElement("span", "number", String(puzzle.index)),
        createElement("span", "clue", puzzle.sample_clue),
    );
    link.href = "./puzzle.html?puzzle=" + encodeURIComponent(puzzle.url);
    // What a screen reader says for the link.
    link.setAttribute("aria-label", `Puzzle ${puzzle.index}. Sample clue: ${puzzle.sample_clue}`);
    return link;
}

// Loads the list of puzzles at `indexUrl`.
async function loadPuzzles(indexUrl) {
    const response = await fetch(indexUrl);
    if (!response.ok) {
        throw new Error(`Cannot load the puzzle index ${indexUrl}: HTTP status ${response.status}`);
    }
    const index = await response.json();
    return index.links;
}

// Lists the puzzles in the index at `indexUrl`.
async function showPuzzles(indexUrl) {
    const loadingStatus = document.getElementById("loading-status");
    let puzzles;
    try {
        puzzles = await loadPuzzles(indexUrl);
    } catch (error) {
        loadingStatus.textContent =
            "The list of puzzles didn’t load. Reload the page to try again.";
        throw error;
    }
    loadingStatus.remove();

    const section = document.getElementById("main-section");
    const items = puzzles.map((puzzle) => createElement("li", "", createPuzzleLink(puzzle)));
    section.querySelector(".puzzle-list").append(...items);
    section.hidden = false;
}

const params = new URLSearchParams(window.location.search);
showPuzzles(params.get("index") || "./puzzles.json");
