// What the page says once every square is filled in.

import { expect } from "@playwright/test";
import { openPuzzle, test } from "./test_site.js";

test.beforeEach(({ page }) => openPuzzle(page));

test("the solution appears once the puzzle is solved", async ({ page }) => {
    const solution = page.getByText("Less is more.");
    await page.keyboard.type("less is mor");
    await expect(solution).toBeHidden();

    await page.keyboard.type("e");
    await expect(solution).toBeVisible();
    await expect(solution).toContainText("Ludwig Mies van der Rohe");
});

test("a note appears once the puzzle is full but has a mistake", async ({ page }) => {
    const note = page.getByText("All filled in, with a mistake somewhere");
    await page.keyboard.type("less is mor");
    await expect(note).toBeHidden();

    await page.keyboard.type("x");
    await expect(note).toBeVisible();
    await expect(page.getByText("Less is more.")).toBeHidden();
});
