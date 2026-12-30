// Stands in for the site: serves the pages in `player/` to the tests' browser, along with a made-up
// puzzle that is short enough for each test to spell out the letters it expects.

import { fileURLToPath } from "node:url";
import { test as baseTest, expect } from "@playwright/test";

const PLAYER_FOLDER = new URL("../player/", import.meta.url);

// The quotation is LESS IS MORE, and its answers are LEE, MISO, and RSS. Each answer's `indices`
// are its letters' positions in `quote_letters`. The real puzzles have a few more fields, which the
// page doesn't read. `PublishedPuzzle` in `generator/src/site.rs` lists them all.
const PUZZLE = {
    quote: "Less is more.",
    quote_letters: "LESS IS MORE",
    source: "Ludwig Mies van der Rohe",
    clues: [
        { clue: "Sheltered side", answer_letters: "LEE", indices: [0, 1, 11] },
        { clue: "Paste in a Japanese soup", answer_letters: "MISO", indices: [8, 5, 6, 9] },
        { clue: "Feed format for blogs", answer_letters: "RSS", indices: [10, 2, 3] },
    ],
};

// Answers the browser's requests without any network. The tests' made-up address ends in `.test`,
// which is reserved for uses like this one, so it can never reach a real site.
async function serveSite(context) {
    // Blocks everything else, such as the web font. The page then falls back to another font.
    await context.route("**/*", (route) => route.abort());
    await context.route("https://player.test/**", (route) => {
        const { pathname } = new URL(route.request().url());
        const fileName = pathname === "/" ? "index.html" : pathname.slice(1);
        return route.fulfill({ path: fileURLToPath(new URL(fileName, PLAYER_FOLDER)) });
    });
    await context.route("https://player.test/puzzles/puzzle1.json", (route) =>
        route.fulfill({ json: PUZZLE }),
    );
}

// Playwright's `test`, in a browser where `https://player.test` opens the pages in `player/`. A
// test also fails when a page's script throws an error, unless the test sets `allowsPageErrors`.
export const test = baseTest.extend({
    allowsPageErrors: [false, { option: true }],
    context: async ({ context, allowsPageErrors }, use) => {
        const pageErrors = [];
        context.on("weberror", (webError) => pageErrors.push(webError.error()));
        await serveSite(context);
        await use(context);
        if (!allowsPageErrors) {
            expect(pageErrors).toEqual([]);
        }
    },
});

// Finds the squares of the quotation, including the ones that stand for the gaps between words.
export function quotationSquares(page) {
    return page.locator(".entry-grid-quote .entry-cell");
}

// Finds the squares of the answer to the clue with the given text.
export function answerSquares(page, clueText) {
    return page.locator(".clue", { hasText: clueText }).locator(".entry-cell");
}

// Opens a puzzle's page, and waits for the puzzle to load: until then, the page ignores keys.
export async function openPuzzle(page, address = "/puzzle.html?puzzle=./puzzles/puzzle1.json") {
    await page.goto(address);
    await expect(quotationSquares(page).first()).toBeVisible();
}

// Expects squares to hold the given letters, with `_` for an empty square and a space for the gap
// between two words, as in "LESS I_ ____".
export async function expectLetters(squares, letters) {
    const readLetters = () =>
        squares.evaluateAll((nodes) =>
            nodes
                .map((node) =>
                    node.classList.contains("content-space") ? " " : node.textContent || "_",
                )
                .join(""),
        );
    await expect.poll(readLetters).toBe(letters);
}

// Expects the letter in a square to look written in "pen" or in "pencil". The page shows penciled
// letters in italics.
export async function expectMarker(square, marker) {
    await expect(square).toHaveCSS("font-style", marker === "pencil" ? "italic" : "normal");
}
