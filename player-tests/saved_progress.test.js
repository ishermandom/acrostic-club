// Letters that the solver typed on an earlier visit. The browser saves them under the address of
// the puzzle's file, so these tests spell out both that address and each format that saves have
// had: changing either one would lose solvers' progress.

import { expect } from "@playwright/test";
import { expectLetters, expectMarker, openPuzzle, quotationSquares, test } from "./test_site.js";

// Puts a save in the browser's storage, as an earlier visit would have.
async function storeSave(context, save) {
    await context.addInitScript(
        (saveText) => localStorage.setItem("./puzzles/puzzle1.json", saveText),
        JSON.stringify(save),
    );
}

// Makes the list of squares in a save, from letters written as `expectLetters` takes them.
function makeSavedValues(letters) {
    const makeValue = (letter) =>
        letter === "_" ? { marker: "" } : { guess: letter, marker: "pen" };
    return [...letters].map((letter) => (letter === " " ? null : makeValue(letter)));
}

test("letters survive a reload", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less");
    await page.reload();

    await expectLetters(quotationSquares(page), "LESS __ ____");
});

test("penciled letters are still in pencil after a reload", async ({ page }) => {
    await openPuzzle(page);
    // The backquote key switches from pen to pencil.
    await page.keyboard.type("l`e");
    await page.reload();

    await expectMarker(quotationSquares(page).nth(0), "pen");
    await expectMarker(quotationSquares(page).nth(1), "pencil");
});

test("a letter erased with Backspace is still gone after a reload", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less");
    await page.keyboard.press("Backspace");
    await page.reload();

    await expectLetters(quotationSquares(page), "LES_ __ ____");
});

test("a letter erased with Space is still gone after a reload", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less");
    await quotationSquares(page).first().click();
    await page.keyboard.press("Space");
    await page.reload();

    await expectLetters(quotationSquares(page), "_ESS __ ____");
});

test("a solved puzzle still shows its solution after a reload", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less is more");
    await page.reload();

    await expect(page.getByText("Less is more.")).toBeVisible();
});

test("a save in today's format loads", async ({ context, page }) => {
    await storeSave(context, { values: makeSavedValues("LE__ IS ____"), isSolved: false });
    await openPuzzle(page);

    await expectLetters(quotationSquares(page), "LE__ IS ____");
});

test("an older save, which doesn't say whether the puzzle is solved, loads", async ({
    context,
    page,
}) => {
    await storeSave(context, { values: makeSavedValues("LE__ IS ____") });
    await openPuzzle(page);

    await expectLetters(quotationSquares(page), "LE__ IS ____");
});

test("a save from before solvers could use a pencil loads", async ({ context, page }) => {
    await storeSave(context, {
        guesses: ["L", "E", null, null, null, "I", "S", null, null, null, null, null],
    });
    await openPuzzle(page);

    await expectLetters(quotationSquares(page), "LE__ IS ____");
});
