// The landing page's lists of puzzles, and the progress that they show.

import { expect } from "@playwright/test";
import { openPuzzle, test } from "./test_site.js";

const PUZZLE_1 = {
    index: 1,
    url: "./puzzles/puzzle1.json",
    sample_clue: "Sheltered side",
    is_shorter: false,
};
const PUZZLE_2 = {
    index: 2,
    url: "./puzzles/puzzle2.json",
    sample_clue: "Tall tree",
    is_shorter: false,
};

// Opens the landing page, with a list of the given puzzles.
async function openLandingPage(page, puzzles) {
    await page.route("/puzzles.json", (route) => route.fulfill({ json: { links: puzzles } }));
    await page.goto("/");
}

// Finds a puzzle's link by its whole label, which is what a screen reader says for it.
function puzzleLink(page, label) {
    return page.getByRole("link", { name: label, exact: true });
}

test("a listed puzzle opens", async ({ page }) => {
    await openLandingPage(page, [PUZZLE_1, PUZZLE_2]);
    await puzzleLink(page, "Puzzle 1. Sample clue: Sheltered side").click();

    await expect(page.getByRole("heading")).toHaveText("Puzzle 1");
    await expect(page.getByText("Paste in a Japanese soup")).toBeVisible();
});

test("a new solver has no puzzles to continue", async ({ page }) => {
    await openLandingPage(page, [PUZZLE_1, PUZZLE_2]);

    await expect(page.getByRole("heading", { name: "Puzzles", exact: true })).toBeVisible();
    await expect(page.getByRole("heading", { name: "Continue" })).toBeHidden();
});

test("a started puzzle is listed to continue, with its progress", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less");
    await openLandingPage(page, [PUZZLE_1, PUZZLE_2]);

    await expect(page.getByRole("heading", { name: "Continue" })).toBeVisible();
    await expect(
        puzzleLink(page, "Puzzle 1, 4 of 10 letters. Sample clue: Sheltered side"),
    ).toBeVisible();
});

test("a puzzle filled in with a mistake is still listed to continue", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less is morx");
    await openLandingPage(page, [PUZZLE_1, PUZZLE_2]);

    await expect(
        puzzleLink(page, "Puzzle 1, Filled in, with a mistake. Sample clue: Sheltered side"),
    ).toBeVisible();
});

test("a solved puzzle counts as solved", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less is more");
    await openLandingPage(page, [PUZZLE_1, PUZZLE_2]);

    await expect(page.getByText("1 of 2 solved")).toBeVisible();
    await expect(puzzleLink(page, "Puzzle 1, solved. Sample clue: Sheltered side")).toBeVisible();
    await expect(page.getByRole("heading", { name: "Continue" })).toBeHidden();
});

// Saves used to leave out whether the puzzle is solved. For those, the page counts a puzzle as
// solved once every letter is filled in.
test("a full puzzle in an older save counts as solved", async ({ context, page }) => {
    await context.addInitScript(() => {
        const letters = [..."LESS IS MORE"].map((letter) =>
            letter === " " ? null : { guess: letter, marker: "pen" },
        );
        localStorage.setItem("./puzzles/puzzle1.json", JSON.stringify({ values: letters }));
    });
    await openLandingPage(page, [PUZZLE_1, PUZZLE_2]);

    await expect(page.getByText("1 of 2 solved")).toBeVisible();
});

test("Hide solved leaves out the solved puzzles", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less is more");
    await openLandingPage(page, [PUZZLE_1, PUZZLE_2]);
    await page.getByLabel("Hide solved").check();

    await expect(puzzleLink(page, "Puzzle 1, solved. Sample clue: Sheltered side")).toBeHidden();
    await expect(puzzleLink(page, "Puzzle 2. Sample clue: Tall tree")).toBeVisible();
});

test("shorter puzzles have a section of their own", async ({ page }) => {
    await openLandingPage(page, [PUZZLE_1, { ...PUZZLE_2, is_shorter: true }]);

    const shorterSection = page.locator("section", {
        has: page.getByRole("heading", { name: "Shorter puzzles" }),
    });
    await expect(shorterSection.getByRole("link")).toHaveAccessibleName(
        "Puzzle 2. Sample clue: Tall tree",
    );
});

test.describe("when the list of puzzles doesn't load", () => {
    // The page reports the failure as an error, for the browser's console.
    test.use({ allowsPageErrors: true });

    test("the page says so", async ({ page }) => {
        await page.route("/puzzles.json", (route) => route.fulfill({ status: 500 }));
        await page.goto("/");

        await expect(page.getByText("The list of puzzles didn’t load.")).toBeVisible();
    });
});
