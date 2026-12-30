// The panel along the bottom of a touch screen, with letter keys and the current clue. Without the
// panel, nobody could solve a puzzle on a phone. The phone's own keyboard opens only for a text
// field, which the puzzle's squares aren't, and it would cover much of the puzzle.

const LETTER_KEY_ROWS = ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM"];

// Makes a button that acts as soon as a finger lands. Waiting for a click would lose letters: when
// two thumbs type quickly, the second lands before the first lifts, and overlapping touches don't
// reliably click.
function makeKey(label, className, action) {
    const key = document.createElement("button");
    key.type = "button";
    key.className = className;
    key.append(label);
    key.addEventListener("pointerdown", action);
    return key;
}

class TypingPanel {
    constructor(puzzle) {
        this.puzzle = puzzle;
        this.node = document.createElement("div");
        this.node.className = "typing-panel";
        this.node.append(this.makeClueArea(), this.makeKeys());
        // The cursor may start on a square without a clue, such as a digit.
        this.showClue(puzzle.clues[0]);
        // Whatever the page scrolls to should stop above the panel, not behind it. The height is 0
        // where the stylesheet hides the panel.
        new ResizeObserver(() => {
            document.documentElement.style.scrollPaddingBottom = `${this.node.offsetHeight}px`;
        }).observe(this.node);
    }
    makeClueArea() {
        this.nodeClue = document.createElement("div");
        this.nodeClue.className = "panel-clue";

        const previousClue = makeKey("‹", "clue-arrow", () => this.moveToClue(-1));
        previousClue.ariaLabel = "Previous clue";
        const nextClue = makeKey("›", "clue-arrow", () => this.moveToClue(1));
        nextClue.ariaLabel = "Next clue";

        const clueArea = document.createElement("div");
        clueArea.className = "panel-clue-area";
        clueArea.append(previousClue, this.nodeClue, nextClue);
        return clueArea;
    }
    makeKeys() {
        const rows = LETTER_KEY_ROWS.map((letters) => {
            const row = document.createElement("div");
            row.className = "key-row";
            for (const letter of letters) {
                row.append(makeKey(letter, "key", () => this.typeLetter(letter)));
            }
            return row;
        });

        this.pencilKey = makeKey("Pencil", "key wide-key", () => this.puzzle.togglePencil());
        const deleteKey = makeKey("Delete", "key wide-key", () => this.deleteLetter());
        const lastRow = rows[rows.length - 1];
        lastRow.prepend(this.pencilKey);
        lastRow.append(deleteKey);

        const keys = document.createElement("div");
        keys.className = "panel-keys";
        keys.append(...rows);
        return keys;
    }
    // Shows the clue for the cursor's square. `highlightedValue` is the value that `Puzzle.render`
    // highlights in the puzzle's own grids.
    render(highlightedValue) {
        const { clues, selectedGrid, selectedValue, isCursorAtEnd, pencil } = this.puzzle;
        // A square that takes no letter, such as a space, belongs to no clue. While the cursor is on
        // one, the panel keeps the clue it has.
        const answerGrid = clues.find((grid) => grid.cellForValue(selectedValue));
        if (answerGrid && answerGrid !== this.answerGrid) {
            this.showClue(answerGrid);
        }
        this.squares.render(selectedGrid, highlightedValue);
        if (isCursorAtEnd && selectedGrid === this.answerGrid) {
            this.squares.drawCursorAtEnd();
        }
        this.pencilKey.ariaPressed = pencil.checked;
    }
    // Shows the clue whose answer belongs in `answerGrid`, along with a copy of that grid.
    showClue(answerGrid) {
        this.answerGrid = answerGrid;
        this.squares = new Grid(this.puzzle, answerGrid);
        this.squares.nodeGrid.className += " entry-grid-answer";
        for (const cell of answerGrid.cells) {
            this.squares.addCell(new Cell(cell.value));
        }
        const clueNumber = this.puzzle.clues.indexOf(answerGrid) + 1;
        this.nodeClue.replaceChildren(
            makeClueText(clueNumber, answerGrid.clue.clue),
            this.squares.nodeGridHolder,
        );
    }
    // Moves the cursor to the start of the next clue's answer or, when `delta` is -1, of the
    // previous clue's.
    moveToClue(delta) {
        const clues = this.puzzle.clues;
        const index = (clues.indexOf(this.answerGrid) + delta + clues.length) % clues.length;
        this.puzzle.placeCursor(clues[index], clues[index].cells[0].value);
        this.puzzle.render();
    }
    // Moves the cursor left or right to the nearest square that takes a letter. The panel has no
    // space bar for stepping past the squares that take none.
    moveToLetterSquare(direction) {
        do {
            this.puzzle.stepCursor(direction);
        } while (!this.puzzle.selectedValue.mutable);
    }
    // Writes a letter in the cursor's square or, when that square takes none, in the next that does.
    typeLetter(letter) {
        if (!this.puzzle.selectedValue.mutable) {
            this.moveToLetterSquare(Direction.RIGHT);
        }
        this.puzzle.fillSquare(letter);
        this.moveToLetterSquare(Direction.RIGHT);
        // comes after the move, which resets it
        this.puzzle.hasJustTyped = true;
        this.finishEdit();
    }
    // Erases the letter in the cursor's square. When that square has none, or the solver has just
    // typed, erases the letter before it instead, if there is one.
    deleteLetter() {
        const { selectedGrid, selectedValue, hasJustTyped } = this.puzzle;
        const hasLetter = selectedValue.mutable && selectedValue.guess;
        if (hasJustTyped || !hasLetter) {
            // Moving back from the grid's first letter would wrap around and erase the last. That's
            // right only when typing the last letter is what wrapped the cursor around.
            const index = selectedGrid.cells.findIndex((cell) => cell.value === selectedValue);
            const hasLetterSquareBefore = selectedGrid.cells
                .slice(0, index)
                .some((cell) => cell.value.mutable);
            if (!hasLetterSquareBefore && !hasJustTyped) {
                return;
            }
            this.moveToLetterSquare(Direction.LEFT);
        }
        this.puzzle.clearSquare();
        this.finishEdit();
    }
    finishEdit() {
        this.puzzle.saveToStorage();
        this.puzzle.render();
    }
}
