// The width of the line between two squares, and around a grid. Each line counts as part of a
// square beside it, so that a click on the line still moves the cursor.
const GRID_LINE_WIDTH = 1;

// The ways that the cursor can move within a grid.
const Direction = Object.freeze({
    LEFT: "left",
    RIGHT: "right",
    UP: "up",
    DOWN: "down",
});

class CellValue {
    constructor(id, correct) {
        this.id = id;
        this.correct = correct;
        this.mutable = correct.match(/[A-Z]/i);
        this.marker = "";
        if (!this.mutable) {
            this.guess = this.correct;
        }
    }
}

class Cell {
    constructor(value) {
        this.nodeCell = document.createElement("div");
        this.nodeText = document.createTextNode("");
        this.nodeCell.appendChild(this.nodeText);
        this.nodeCursor = document.createElement("div");
        this.nodeCell.appendChild(this.nodeCursor);
        this.value = value;
    }
    render(isGridSelected, highlightedValue) {
        this.nodeCell.className = "entry-cell ";

        if (this.value.guess === " ") {
            this.nodeText.nodeValue = "";
            this.nodeCell.className += "content-space ";
        } else if (this.value.mutable) {
            this.nodeText.nodeValue = this.value.guess;
            this.nodeCell.className += "content-guess ";
            if (this.value.marker) {
                this.nodeCell.className += "content-guess-" + this.value.marker + " ";
            }
        } else {
            this.nodeText.nodeValue = this.value.correct;
            this.nodeCell.className += "content-correct ";
        }

        this.nodeCursor.className = "cursor ";
        if (isGridSelected) {
            if (highlightedValue === this.value) {
                this.nodeCursor.className += "cursor-both ";
                if (this.value.mutable) {
                    this.nodeCell.className += "content-guess-both ";
                }
            } else {
                this.nodeCursor.className += "cursor-grid ";
                if (this.value.mutable) {
                    this.nodeCell.className += "content-guess-grid ";
                }
            }
        } else {
            if (highlightedValue === this.value) {
                this.nodeCursor.className += "cursor-cell ";
                if (this.value.mutable) {
                    this.nodeCell.className += "content-guess-cell ";
                }
            } else {
                this.nodeCursor.className += "cursor-none ";
                if (this.value.mutable) {
                    this.nodeCell.className += "content-guess-none ";
                }
            }
        }
    }
}

// Tells whether the solver mainly points with a finger, as on a phone or a tablet. The page's width
// can't tell: zooming in on a computer makes the page as narrow as a phone's. `typing_panel.css`
// asks the same question.
function isTouchScreen() {
    return window.matchMedia("(pointer: coarse)").matches;
}

// Makes the page element that shows a clue's text after its number, as in "7. Tall tree".
function makeClueText(number, text) {
    const clueNumber = document.createElement("span");
    clueNumber.className = "clue-number";
    clueNumber.append(`${number}.`);
    const clueText = document.createElement("div");
    clueText.className = "clue-text";
    clueText.append(clueNumber, ` ${text}`);
    return clueText;
}

class Grid {
    // The typing panel shows a copy of the current answer's grid. For a copy, `original` is the grid
    // that it shows. Selecting a square in the copy puts the cursor in the original, and both then
    // show the cursor.
    constructor(puzzle, original = null) {
        this.original = original ?? this;
        this.nodeGridHolder = document.createElement("div");
        this.nodeGridHolder.className = "entry-grid-holder";
        this.nodeGrid = document.createElement("div");
        this.nodeGrid.className = "entry-grid";
        this.nodeGridHolder.appendChild(this.nodeGrid);
        var grid = this;
        this.nodeGrid.addEventListener("click", function (e) {
            for (var i = 0; i < grid.cells.length; i++) {
                var cell = grid.cells[i];
                var rect = cell.nodeCell.getBoundingClientRect();
                var x = e.clientX - rect.left; //x position within the element.
                var y = e.clientY - rect.top;
                var right = rect.right;
                if (i === grid.cells.length - 1) {
                    right = Infinity;
                }
                if (
                    e.clientY >= rect.top - GRID_LINE_WIDTH &&
                    e.clientY < rect.bottom + GRID_LINE_WIDTH &&
                    e.clientX >= rect.left - GRID_LINE_WIDTH &&
                    e.clientX < right + GRID_LINE_WIDTH
                ) {
                    // Puts the cursor before the square, so that the next letter goes in it.
                    puzzle.placeCursor(grid.original, cell.value);
                    puzzle.render();
                    return;
                }
            }
        });
        this.cells = [];
        this.puzzle = puzzle;
    }
    addCell(cell) {
        this.nodeGrid.appendChild(cell.nodeCell);
        this.cells.push(cell);
    }
    render(selectedGrid, highlightedValue) {
        for (const cell of this.cells) {
            cell.render(selectedGrid === this.original, highlightedValue);
        }
    }
    // Draws the cursor after the grid's last square.
    drawCursorAtEnd() {
        this.cells.at(-1).nodeCursor.className = "cursor cursor-end";
    }
    cellForValue(value) {
        return this.cells.find((cell) => cell.value === value);
    }
    // Finds the next cell in a direction. Left and right follow the order of the letters, from row
    // to row, while up and down stay in one column. All four wrap around at the end.
    neighborCell(cell, direction) {
        var index = this.cells.findIndex((c2) => cell === c2);
        let puzzleWidth = window
            .getComputedStyle(this.nodeGrid)
            .gridTemplateColumns.split(" ").length;
        if (direction === Direction.LEFT) {
            index = (index - 1 + this.cells.length) % this.cells.length;
        } else if (direction === Direction.RIGHT) {
            index = (index + 1) % this.cells.length;
        } else if (direction === Direction.DOWN) {
            index = index + puzzleWidth;
            if (index >= this.cells.length) {
                index = index % puzzleWidth;
            }
        } else if (direction === Direction.UP) {
            index = index - puzzleWidth;
            if (index < 0) {
                while (index + puzzleWidth < this.cells.length) {
                    index += puzzleWidth;
                }
            }
        }
        var result = this.cells[index];
        console.assert(result);
        return result;
    }
    neighborValue(value, direction) {
        return this.neighborCell(this.cellForValue(value), direction).value;
    }
}

class Puzzle {
    constructor(url, puzzle, socket) {
        this.div = document.createElement("div");
        this.puzzle = puzzle;
        this.socket = socket;
        this.grids = [];
        const controls = document.createElement("div");
        controls.className = "puzzle-controls";
        this.div.appendChild(controls);
        if (!this.socket) {
            var a = document.createElement("a");
            a.appendChild(document.createTextNode("Enable multiplayer"));
            a.setAttribute(
                "href",
                window.location.href +
                    "&room=wss://ws.acrostic.club/room/" +
                    (Math.random() + 1).toString(36).substring(7),
            );
            controls.appendChild(a);
        } else {
            let shareBox = document.createElement("p");
            let input = document.createElement("input");
            input.type = "text";
            input.value = window.location.href;
            input.readonly = "readonly";
            shareBox.appendChild(input);
            let button = document.createElement("button");
            button.appendChild(document.createTextNode("Copy multiplayer link"));
            let div = document.createElement("span");
            alert = document.createTextNode("Copied multiplayer link to clipboard.");
            div.style.display = "none";
            button.addEventListener("click", () => {
                input.select();
                input.setSelectionRange(0, 9999);
                navigator.clipboard.writeText(window.location.href);
                if (div.style.display === "none") {
                    div.style.display = "";
                    setTimeout(() => {
                        div.style.display = "none";
                    }, 3000);
                }
            });
            shareBox.appendChild(button);
            div.appendChild(alert);
            shareBox.appendChild(div);
            controls.appendChild(shareBox);
        }
        this.pencilp = document.createElement("p");
        this.pencilp.className = "pencil-checkbox";
        this.pencil = document.createElement("input");
        this.pencil.type = "checkbox";
        this.pencil.id = "pencil";
        this.pencill = document.createElement("label");
        this.pencill.htmlFor = "pencil";
        this.pencill.appendChild(document.createTextNode("Pencil (key: `)"));
        this.pencilp.appendChild(this.pencil);
        this.pencilp.appendChild(this.pencill);
        controls.appendChild(this.pencilp);

        this.solution = document.createElement("p");
        this.solution.className = "solution";
        this.solution.appendChild(document.createTextNode(puzzle.quote));
        this.solution.appendChild(document.createElement("br"));
        this.solution.appendChild(document.createTextNode(puzzle.source));
        this.solution.hidden = true;
        this.div.appendChild(this.solution);

        this.quote = new Grid(this);
        this.quote.nodeGrid.className += " entry-grid-quote";
        this.quote.nodeGridHolder.className = "entry-grid-holder-quote";
        this.grids.push(this.quote);
        for (var i = 0; i < puzzle.quote_letters.length; i++) {
            var cell = new Cell(new CellValue(i, puzzle.quote_letters[i]));
            this.quote.addCell(cell, i);
        }
        this.source = new Grid(this);
        this.source.nodeGrid.className += " entry-grid-source";
        this.grids.push(this.source);
        this.sourceNote = document.createElement("span");
        this.sourceNote.className = "source-note";
        this.sourceNote.append("Quotation’s source: the answers’ first letters");
        this.mistakeNote = document.createElement("span");
        this.mistakeNote.append("All filled in, with a mistake somewhere");
        const sourceRow = document.createElement("div");
        sourceRow.className = "source-row";
        sourceRow.append(this.source.nodeGridHolder, this.sourceNote, this.mistakeNote);
        // The quotation and its source stay in view together.
        const quotation = document.createElement("div");
        quotation.className = "quotation";
        quotation.append(this.quote.nodeGridHolder, sourceRow);
        this.div.appendChild(quotation);
        this.clues = [];
        this.nodeClues = document.createElement("div");
        this.nodeClues.className = "clues-holder";
        // The stylesheet makes the columns of clues wide enough for the longest answer.
        const longestAnswer = Math.max(...puzzle.clues.map((clue) => clue.answer_letters.length));
        this.nodeClues.style.setProperty("--longest-answer", longestAnswer);
        // The quotation may cover the top of the window. The stylesheet keeps a clue that the page
        // scrolls to from landing behind the quotation, going by the quotation's height, which
        // changes with the window's width.
        new ResizeObserver(() => {
            const quotationHeight = `${quotation.offsetHeight}px`;
            this.nodeClues.style.setProperty("--quotation-height", quotationHeight);
        }).observe(quotation);
        this.div.appendChild(this.nodeClues);
        for (const [index, clue] of puzzle.clues.entries()) {
            var cell = new Cell(this.quote.cells[clue.indices[0]].value);
            this.source.addCell(cell);
            var p = document.createElement("div");
            p.className = "clue";
            this.nodeClues.appendChild(p);
            const grid = new Grid(this);
            // the clue's text and answer
            grid.nodeClue = p;
            grid.nodeGrid.className += " entry-grid-answer";
            grid.clue = clue;
            const clueText = makeClueText(index + 1, clue.clue);
            // On a touch screen, tapping the clue's text selects its answer too, since the answer's
            // squares are small targets for a finger.
            clueText.addEventListener("click", () => {
                if (isTouchScreen()) {
                    this.placeCursor(grid, grid.cells[0].value);
                    this.render();
                }
            });
            p.appendChild(clueText);
            p.appendChild(grid.nodeGridHolder);
            for (var i = 0; i < clue.answer_letters.length; i++) {
                var cell = new Cell(this.quote.cells[clue.indices[i]].value);
                grid.addCell(cell);
            }
            this.clues[index] = grid;
            this.grids.push(grid);
        }
        this.placeCursor(this.quote, this.quote.cells[0].value);
        this.typingPanel = new TypingPanel(this);
        this.div.appendChild(this.typingPanel.node);
        this.completionSound = new CompletionSound();
        // Whether the page has filled in the letters saved from before. Until then, no sound plays.
        // Otherwise, just opening a finished puzzle would play the sound.
        this.hasFinishedLoading = false;
        this.url = url;
    }
    loadFromStorage() {
        var local = JSON.parse(localStorage.getItem(this.url));
        var upload = {};
        if (local && local.guesses) {
            for (const [index, cell] of this.quote.cells.entries()) {
                if (cell && cell.value.mutable && local.guesses[index]) {
                    cell.value.guess = local.guesses[index];
                    upload[index] = { time: 1, breaker: 1, guess: local.guesses[index] };
                }
            }
        }
        if (local && local.values) {
            for (const [index, cell] of this.quote.cells.entries()) {
                if (cell && cell.value.mutable && local.values[index]) {
                    cell.value.guess = local.values[index].guess;
                    cell.value.marker = local.values[index].marker;
                    upload[index] = {
                        time: 1,
                        breaker: 1,
                        guess: local.values[index].guess,
                        marker: local.values[index].marker,
                    };
                }
            }
        }
        if (this.socket) {
            upload = JSON.stringify(upload);
            this.socket.send(upload);
        }
    }
    saveToStorage() {
        var values = [];
        for (const cell of this.quote.cells) {
            values.push(
                cell.value.mutable
                    ? {
                          guess: cell.value.guess,
                          marker: cell.value.marker,
                      }
                    : null,
            );
        }
        localStorage.setItem(
            this.url,
            JSON.stringify({ values: values, isSolved: this.isSolved() }),
        );
    }
    render() {
        // After its grid's last square, the cursor has no square ahead of it to highlight. The next
        // letter's clue is still highlighted, below.
        const highlightedValue = this.isCursorAtEnd ? null : this.selectedValue;
        this.quote.render(this.selectedGrid, highlightedValue);
        this.source.render(this.selectedGrid, highlightedValue);
        for (var clue of this.clues) {
            clue.render(this.selectedGrid, highlightedValue);
            const hasSelectedLetter = clue.cellForValue(this.selectedValue) !== undefined;
            clue.nodeClue.classList.toggle("is-current", hasSelectedLetter);
        }
        if (this.isCursorAtEnd) {
            this.selectedGrid.drawCursorAtEnd();
        }
        this.typingPanel.render(highlightedValue);
        const wasHidden = this.solution.hidden;
        this.solution.hidden = !this.isSolved();
        if (wasHidden && !this.solution.hidden) {
            // The solution appears above the quotation, which the solver may have scrolled past.
            this.solution.scrollIntoView({ block: "nearest" });
            if (this.hasFinishedLoading) {
                this.completionSound.play();
            }
        }

        // The note about a mistake takes the other note's place.
        const isFilledIn = this.quote.cells.every((cell) => cell.value.guess);
        const hasMistake = isFilledIn && !this.isSolved();
        this.mistakeNote.hidden = !hasMistake;
        this.sourceNote.hidden = hasMistake;
    }
    isSolved() {
        return this.quote.cells.every((cell) => cell.value.guess === cell.value.correct);
    }
    // Puts the cursor before a square of a grid, leaving the page where it is.
    placeCursor(grid, value) {
        // The grid that the cursor is in.
        this.selectedGrid = grid;
        // The value of the square that the next letter goes in.
        this.selectedValue = value;
        // Whether the cursor is drawn after the grid's last square, as it is once the solver types
        // an answer's last letter. The next letter then goes in the first square, so
        // `selectedValue` is that square's value.
        this.isCursorAtEnd = false;
        // Whether the solver has just typed a letter on the typing panel, which moved the cursor on
        // to this square. The panel sets this after each letter, and any other move ends it.
        this.hasJustTyped = false;
    }
    // Moves the cursor to a square in a grid, and scrolls the page if the square is out of view.
    moveCursor(grid, value) {
        this.placeCursor(grid, value);
        this.scrollToCursor();
    }
    stepCursor(direction) {
        const grid = this.selectedGrid;
        // Moving right from the last square selects the first one, but the page then draws the
        // cursor after the last.
        const wrapsToStart =
            direction === Direction.RIGHT && this.selectedValue === grid.cells.at(-1).value;
        const isUpOrDown = direction === Direction.UP || direction === Direction.DOWN;
        // When the cursor is drawn after the last square, Up and Down start from that square.
        const isFromLastSquare = isUpOrDown && this.isCursorAtEnd;
        const startValue = isFromLastSquare ? grid.cells.at(-1).value : this.selectedValue;
        this.placeCursor(grid, grid.neighborValue(startValue, direction));
        this.isCursorAtEnd = wrapsToStart;
        this.scrollToCursor();
    }
    scrollToCursor() {
        const grid = this.selectedGrid;
        // On a touch screen, an answer's square is always in view: the typing panel shows it.
        if (grid.nodeClue && isTouchScreen()) {
            return;
        }
        const cell = this.isCursorAtEnd ? grid.cells.at(-1) : grid.cellForValue(this.selectedValue);
        // An answer's square needs its clue in view too. The quotation and source have no clues.
        const target = grid.nodeClue ?? cell.nodeCell;
        target.scrollIntoView({ block: "nearest" });
    }
    setGuess(guess, marker) {
        var time = Date.now();
        if (this.selectedValue.time >= time) {
            time = this.selectedValue.time + 1;
        }
        var breaker = Math.round(Math.random() * 1000000000);
        this.selectedValue.guess = guess;
        this.selectedValue.marker = marker;
        this.selectedValue.time = time;
        this.selectedValue.breaker = breaker;
        if (this.socket) {
            let message = {};
            message[this.selectedValue.id] = { time, breaker, guess: guess, marker: marker };
            this.socket.send(JSON.stringify(message));
        }
    }
    // Writes a letter in the cursor's square, if the square takes letters.
    fillSquare(letter) {
        if (this.selectedValue.mutable) {
            this.setGuess(letter, this.pencil.checked ? "pencil" : "pen");
        }
    }
    // Empties the cursor's square, if the square takes letters.
    clearSquare() {
        if (this.selectedValue.mutable) {
            this.setGuess("", "");
        }
    }
    togglePencil() {
        this.pencil.checked = !this.pencil.checked;
        this.render();
    }
    setGuessAt(position, guess, marker, time, breaker) {
        var value = this.quote.cells[position].value;
        if (time < value.time) {
            return;
        }
        if (time === value.time && breaker <= value.breaker) {
            return;
        }
        value.guess = guess;
        value.marker = marker;
        value.time = time;
        value.breaker = breaker;
        this.render();
    }
    onKeydown(event) {
        if (event.metaKey || event.ctrlKey) {
            return;
        }
        if (event.key.match(/^[a-zA-Z0-9]$/)) {
            event.preventDefault();
            this.fillSquare(event.key.toUpperCase());
            this.stepCursor(Direction.RIGHT);
            this.saveToStorage();
            this.render();
        } else if (event.code === "ArrowLeft") {
            event.preventDefault();
            this.stepCursor(Direction.LEFT);
            this.render();
        } else if (event.code === "ArrowRight") {
            event.preventDefault();
            this.stepCursor(Direction.RIGHT);
            this.render();
        } else if (event.code === "ArrowUp") {
            event.preventDefault();
            if (this.selectedGrid === this.quote) {
                this.stepCursor(Direction.UP);
                this.render();
            }
        } else if (event.code === "ArrowDown") {
            event.preventDefault();
            if (this.selectedGrid === this.quote) {
                this.stepCursor(Direction.DOWN);
                this.render();
            }
        } else if (event.code === "Tab" || event.code === "Enter") {
            event.preventDefault();
            var delta = 1;
            if (event.shiftKey) {
                delta = -1;
            }
            const grid =
                this.grids[
                    (this.grids.indexOf(this.selectedGrid) + delta + this.grids.length) %
                        this.grids.length
                ];
            this.moveCursor(grid, grid.cells[0].value);
            this.render();
        } else if (event.code === "Backspace") {
            event.preventDefault();
            this.stepCursor(Direction.LEFT);
            this.clearSquare();
            this.saveToStorage();
            this.render();
        } else if (event.code === "Space") {
            event.preventDefault();
            this.clearSquare();
            this.stepCursor(Direction.RIGHT);
            this.saveToStorage();
            this.render();
        } else if (event.key === "`") {
            event.preventDefault();
            this.togglePencil();
        }
    }
}

async function loadPuzzle(url, room) {
    var data = await fetch(url);
    var socket;
    if (room) {
        socket = new WebSocket(room);
    }
    var puzzle = await data.json();
    puzzle = new Puzzle(url, puzzle, socket);
    document.getElementById("contents").appendChild(puzzle.div);
    document.addEventListener("keydown", function (event) {
        puzzle.onKeydown(event);
    });
    if (room) {
        socket.addEventListener("open", (event) => {
            console.log("connected websocket", event);
        });
        firstMessage = true;
        socket.addEventListener("message", (event) => {
            let data = JSON.parse(event.data);
            if (firstMessage) {
                if (Object.keys(data).length === 0) {
                    puzzle.loadFromStorage();
                }
            }
            firstMessage = false;
            for (var x in data) {
                puzzle.setGuessAt(x, data[x].guess, data[x].marker, data[x].time, data[x].breaker);
            }
            puzzle.saveToStorage();
            puzzle.render();
            puzzle.hasFinishedLoading = true;
        });

        socket.addEventListener("error", (event) => {
            console.log("Error ", event);
            // No letters will arrive, but the solver can still finish the puzzle alone.
            puzzle.hasFinishedLoading = true;
        });
    } else {
        puzzle.loadFromStorage();
    }
    puzzle.render();
    // In a multiplayer room, the earlier letters arrive with the first message instead.
    puzzle.hasFinishedLoading = !room;
}

async function main() {
    var params = new URLSearchParams(window.location.search);
    var puzzle = params.get("puzzle");
    var room = params.get("room");

    if (puzzle) {
        // The puzzle's number is in its file's name, as in `./puzzles/puzzle1455.json`.
        const puzzleNumber = puzzle.match(/(\d+)\.json$/)?.[1] ?? "";
        document.querySelector("h1").textContent = `Puzzle ${puzzleNumber}`;
        await loadPuzzle(puzzle, room);
    } else {
        // With no puzzle to open, go to the list of them.
        window.location.replace(".");
    }
}

window.onload = main;
