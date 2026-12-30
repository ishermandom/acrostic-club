// The panel of letter keys along the bottom of a touch screen.

import { expect } from "@playwright/test";
import {
    answerSquares,
    expectLetters,
    expectMarker,
    openPuzzle,
    quotationSquares,
    test,
} from "./test_site.js";

// Finds one of the panel's keys or arrows.
function panelKey(page, label) {
    return page.locator(".typing-panel").getByRole("button", { name: label, exact: true });
}

// Types letters by tapping their keys.
async function tapLetters(page, letters) {
    for (const letter of letters) {
        await panelKey(page, letter).tap();
    }
}

test("the panel stays hidden on a computer", async ({ page }) => {
    await openPuzzle(page);

    await expect(panelKey(page, "Q")).toBeHidden();
});

test.describe("on a phone", () => {
    test.use({ viewport: { width: 390, height: 664 }, isMobile: true, hasTouch: true });

    test.beforeEach(({ page }) => openPuzzle(page));

    test("tapped letters skip the gaps between words", async ({ page }) => {
        await tapLetters(page, "LESSIS");

        await expectLetters(quotationSquares(page), "LESS IS ____");
    });

    // With two thumbs typing quickly, the second often lands before the first lifts.
    test("a key types as soon as a finger lands on it", async ({ page }) => {
        await panelKey(page, "L").dispatchEvent("pointerdown");

        await expectLetters(quotationSquares(page), "L___ __ ____");
    });

    test("a letter typed with the cursor on a gap goes in the next word", async ({ page }) => {
        await quotationSquares(page).nth(4).tap();
        await tapLetters(page, "I");

        await expectLetters(quotationSquares(page), "____ I_ ____");
    });

    test("Delete erases the letter just typed, not the one after it", async ({ page }) => {
        await tapLetters(page, "LESS");
        await quotationSquares(page).first().tap();
        await tapLetters(page, "X");
        await panelKey(page, "Delete").tap();

        await expectLetters(quotationSquares(page), "_ESS __ ____");
    });

    test("Delete on an empty first square leaves the last letter alone", async ({ page }) => {
        const squares = answerSquares(page, "Paste in a Japanese soup");
        await squares.last().tap();
        await tapLetters(page, "O");
        await squares.first().tap();
        await panelKey(page, "Delete").tap();

        await expectLetters(squares, "___O");
    });

    test("Pencil switches to penciled letters", async ({ page }) => {
        await panelKey(page, "Pencil").tap();
        await tapLetters(page, "L");

        await expectMarker(quotationSquares(page).first(), "pencil");
    });

    test("the right arrow moves to the next clue's answer", async ({ page }) => {
        await panelKey(page, "Next clue").tap();
        await tapLetters(page, "MISO");

        await expectLetters(answerSquares(page, "Paste in a Japanese soup"), "MISO");
    });

    test("the left arrow moves to the previous clue's answer", async ({ page }) => {
        await page.getByText("Paste in a Japanese soup").tap();
        await panelKey(page, "Previous clue").tap();
        await tapLetters(page, "LEE");

        await expectLetters(answerSquares(page, "Sheltered side"), "LEE");
    });

    test("tapped letters survive a reload", async ({ page }) => {
        await tapLetters(page, "LESS");
        await page.reload();

        await expectLetters(quotationSquares(page), "LESS __ ____");
    });

    test("tapping a clue moves to its answer", async ({ page }) => {
        await page.getByText("Paste in a Japanese soup").tap();
        await tapLetters(page, "MISO");

        await expectLetters(answerSquares(page, "Paste in a Japanese soup"), "MISO");
    });
});
