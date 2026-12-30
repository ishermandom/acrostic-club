// Addresses other than a puzzle's own that should still lead somewhere useful. Links to a puzzle
// used to have the landing page's address. The puzzle page also had multiplayer rooms once, and a
// link to a room named both the puzzle and the room.

import { expect } from "@playwright/test";
import { expectLetters, openPuzzle, quotationSquares, test } from "./test_site.js";

test("an old link opens its puzzle on the puzzle page", async ({ page }) => {
    await openPuzzle(page, "/?puzzle=./puzzles/puzzle1.json");

    await expect(page).toHaveURL("/puzzle.html?puzzle=./puzzles/puzzle1.json");
    await expect(page.getByRole("heading")).toHaveText("Puzzle 1");
});

test("an old link shows the progress made through a new one", async ({ page }) => {
    await openPuzzle(page, "/puzzle.html?puzzle=./puzzles/puzzle1.json");
    await page.keyboard.type("less");
    await openPuzzle(page, "/?puzzle=./puzzles/puzzle1.json");

    await expectLetters(quotationSquares(page), "LESS __ ____");
});

test("an old link to a multiplayer room shows the puzzle's saved letters", async ({ page }) => {
    await openPuzzle(page, "/puzzle.html?puzzle=./puzzles/puzzle1.json");
    await page.keyboard.type("less");
    await openPuzzle(
        page,
        "/puzzle.html?puzzle=./puzzles/puzzle1.json&room=wss://ws.acrostic.club/room/abcde",
    );

    await expectLetters(quotationSquares(page), "LESS __ ____");
});

test("the puzzle page leads to the landing page when its address names no puzzle", async ({
    page,
}) => {
    await page.route("/puzzles.json", (route) => route.fulfill({ json: { links: [] } }));
    await page.goto("/puzzle.html");

    await expect(page).toHaveURL("/");
});
