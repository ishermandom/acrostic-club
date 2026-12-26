// The landing page's lists: the puzzles that the solver has started, and every puzzle.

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
    return link;
}

// Sets what a screen reader says for a puzzle's link. `state` tells how far the solver has gotten,
// such as "solved", and is undefined for an untouched puzzle.
function labelPuzzleLink(link, puzzle, state) {
    const name = [`Puzzle ${puzzle.index}`, state].filter(Boolean).join(", ");
    link.setAttribute("aria-label", `${name}. Sample clue: ${puzzle.sample_clue}`);
}

// Reads from the browser's storage how far the solver has gotten through a puzzle. Returns undefined
// when the solver has filled in none of its letters.
function readProgress(puzzleUrl) {
    const save = JSON.parse(localStorage.getItem(puzzleUrl));
    // The save holds a null for each square that isn't the solver's to fill, such as a space.
    const letters = (save?.values ?? []).filter((value) => value !== null);
    const filledCount = letters.filter((letter) => letter.guess).length;
    if (filledCount === 0) {
        return undefined;
    }
    return {
        filledCount,
        letterCount: letters.length,
        // Older saves don't say whether the puzzle is solved, so an older one with every letter
        // filled in counts as solved.
        isSolved: save.isSolved ?? filledCount === letters.length,
    };
}

// One line of a section that lists puzzles, with a mark that shows the solver's progress.
class PuzzleEntry {
    constructor(puzzle) {
        this.puzzle = puzzle;
        this.mark = createElement("span", "mark");
        this.link = createPuzzleLink(puzzle);
        this.link.prepend(this.mark);
        this.item = createElement("li", "", this.link);
    }

    // Shows whether the puzzle is untouched, started, or solved, going by the save in the browser.
    update(hidesSolved) {
        this.progress = readProgress(this.puzzle.url);
        const isSolved = this.progress?.isSolved ?? false;
        this.item.hidden = isSolved && hidesSolved;
        this.link.classList.toggle("is-solved", isSolved);
        this.mark.textContent = isSolved ? "✓" : "";
        const filledShare = this.progress
            ? this.progress.filledCount / this.progress.letterCount
            : 0;
        this.mark.style.setProperty("--filled", `${100 * filledShare}%`);

        const startedState = this.progress ? "started" : undefined;
        labelPuzzleLink(this.link, this.puzzle, isSolved ? "solved" : startedState);
    }
}

// Creates the titles above one column of puzzles.
function createColumnTitles() {
    return createElement(
        "div",
        "column-titles",
        createElement("span", "mark"),
        createElement("span", "", "Puzzle"),
        createElement("span", "", "Sample clue"),
    );
}

// A section of the page that lists puzzles, with a tally of the solved ones.
class PuzzleSection {
    constructor(sectionId, puzzles) {
        this.element = document.getElementById(sectionId);
        this.entries = puzzles.map((puzzle) => new PuzzleEntry(puzzle));
        // The page fits up to three columns of puzzles. In a narrower window, the stylesheet hides the
        // titles that aren't needed.
        this.element
            .querySelector(".list-titles")
            .append(createColumnTitles(), createColumnTitles(), createColumnTitles());
        this.element
            .querySelector(".puzzle-list")
            .append(...this.entries.map((entry) => entry.item));
        this.element.hidden = false;
    }

    update(hidesSolved) {
        this.entries.forEach((entry) => entry.update(hidesSolved));
        const solvedCount = this.entries.filter((entry) => entry.progress?.isSolved).length;
        this.element.querySelector(".tally").textContent =
            solvedCount > 0 ? `${solvedCount} of ${this.entries.length} solved` : "";
    }
}

// Creates the sections that list the puzzles. The shorter ones get a section of their own, below the
// others. When the puzzles are all of one kind, a single section lists them all.
function createSections(puzzles) {
    const shorterPuzzles = puzzles.filter((puzzle) => puzzle.is_shorter);
    const otherPuzzles = puzzles.filter((puzzle) => !puzzle.is_shorter);
    if (shorterPuzzles.length === 0 || otherPuzzles.length === 0) {
        return [new PuzzleSection("main-section", puzzles)];
    }

    document.getElementById("shorter-note").textContent =
        `${shorterPuzzles.length} earlier puzzles, with briefer quotations.`;
    document.getElementById("skip-to-shorter").hidden = false;
    return [
        new PuzzleSection("main-section", otherPuzzles),
        new PuzzleSection("shorter-section", shorterPuzzles),
    ];
}

// Creates one line of the list of started puzzles.
function createStartedItem({ puzzle, progress: { filledCount, letterCount } }) {
    const progressBar = createElement("progress", "");
    progressBar.max = letterCount;
    progressBar.value = filledCount;
    // The solver may not have noticed that a full grid isn't solved.
    const progressText =
        filledCount === letterCount
            ? "Filled in, with a mistake"
            : `${filledCount} of ${letterCount} letters`;

    const link = createPuzzleLink(puzzle);
    link.append(progressBar, progressText);
    labelPuzzleLink(link, puzzle, progressText);
    return createElement("li", "", link);
}

// Brings the page up to date with the progress saved in the browser.
function updatePage(sections) {
    const hidesSolved = document.getElementById("hide-solved").checked;
    sections.forEach((section) => section.update(hidesSolved));

    const entries = sections.flatMap((section) => section.entries);
    const hasProgress = entries.some((entry) => entry.progress);
    document.querySelector("main").classList.toggle("has-progress", hasProgress);

    const startedEntries = entries.filter((entry) => entry.progress && !entry.progress.isSolved);
    document
        .getElementById("started-puzzles")
        .replaceChildren(...startedEntries.map(createStartedItem));
    document.getElementById("started-section").hidden = startedEntries.length === 0;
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

    const sections = createSections(puzzles);
    const update = () => updatePage(sections);
    update();
    document.getElementById("hide-solved").addEventListener("change", update);
    // The solver may make progress in another tab, then switch back to this one.
    document.addEventListener("visibilitychange", update);
    // Or the solver may open a puzzle in this tab, then go back. Browsers often keep the page in
    // memory and show it again as it was, without running this function again.
    window.addEventListener("pageshow", update);
}

const params = new URLSearchParams(window.location.search);
showPuzzles(params.get("index") || "./puzzles.json");
