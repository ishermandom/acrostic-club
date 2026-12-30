// Filling in a puzzle on a computer, with the keyboard and the mouse.

import { expect } from "@playwright/test";
import {
    answerSquares,
    expectLetters,
    expectMarker,
    openPuzzle,
    quotationSquares,
    test,
} from "./test_site.js";

test.beforeEach(({ page }) => openPuzzle(page));

test("a letter typed in the quotation also fills its answer's square", async ({ page }) => {
    await page.keyboard.type("l");

    await expectLetters(quotationSquares(page), "L___ __ ____");
    await expectLetters(answerSquares(page, "Sheltered side"), "L__");
});

test("a word typed in an answer also fills the quotation", async ({ page }) => {
    await answerSquares(page, "Paste in a Japanese soup").first().click();
    await page.keyboard.type("miso");

    await expectLetters(answerSquares(page, "Paste in a Japanese soup"), "MISO");
    await expectLetters(quotationSquares(page), "____ IS MO__");
});

test("Space steps past the gap between two words", async ({ page }) => {
    await page.keyboard.type("less is");

    await expectLetters(quotationSquares(page), "LESS IS ____");
});

test("Space erases the letter after the cursor", async ({ page }) => {
    await page.keyboard.type("less");
    await quotationSquares(page).nth(1).click();
    await page.keyboard.press("Space");

    await expectLetters(quotationSquares(page), "L_SS __ ____");
});

test("Backspace erases the letter before the cursor", async ({ page }) => {
    await page.keyboard.type("less");
    await page.keyboard.press("Backspace");

    await expectLetters(quotationSquares(page), "LES_ __ ____");
});

test("a clicked square takes the next letter", async ({ page }) => {
    await quotationSquares(page).nth(2).click();
    await page.keyboard.type("s");

    await expectLetters(quotationSquares(page), "__S_ __ ____");
});

test("Right moves to the next square", async ({ page }) => {
    await page.keyboard.press("ArrowRight");
    await page.keyboard.type("e");

    await expectLetters(quotationSquares(page), "_E__ __ ____");
});

test("Left moves to the previous square", async ({ page }) => {
    await page.keyboard.type("less");
    await page.keyboard.press("ArrowLeft");
    await page.keyboard.type("x");

    await expectLetters(quotationSquares(page), "LESX __ ____");
});

test("Left wraps around from the first square to the last", async ({ page }) => {
    await page.keyboard.press("ArrowLeft");
    await page.keyboard.type("e");

    await expectLetters(quotationSquares(page), "____ __ ___E");
});

test("typing wraps around from an answer's last square to its first", async ({ page }) => {
    await answerSquares(page, "Paste in a Japanese soup").last().click();
    await page.keyboard.type("om");

    await expectLetters(answerSquares(page, "Paste in a Japanese soup"), "M__O");
});

// The next letter still goes in the first square, as the test above checks.
test("the cursor shows after an answer's last letter once it's typed", async ({ page }) => {
    const lastSquare = answerSquares(page, "Paste in a Japanese soup").last();
    await lastSquare.click();
    await page.keyboard.type("o");

    const cursor = lastSquare.locator(".cursor");
    await expect(cursor).toBeVisible();
    // The cursor's middle is on the square's right edge, to within half a pixel.
    const squareBox = await lastSquare.boundingBox();
    const cursorBox = await cursor.boundingBox();
    expect(cursorBox.x + cursorBox.width / 2).toBeCloseTo(squareBox.x + squareBox.width, 0);
});

test.describe("in a window that fits four squares across", () => {
    // The quotation's rows are then LESS, IS with a gap on each side, and MORE. Four squares take
    // 85 pixels with the lines around them, and the page's margins about 20, so any window from 106
    // to 127 pixels wide fits four.
    test.use({ viewport: { width: 115, height: 600 } });

    test("Down moves to the square below", async ({ page }) => {
        await quotationSquares(page).nth(1).click();
        await page.keyboard.press("ArrowDown");
        await page.keyboard.type("i");

        await expectLetters(quotationSquares(page), "____ I_ ____");
    });

    test("Up wraps around from the first row to the last", async ({ page }) => {
        await quotationSquares(page).nth(1).click();
        await page.keyboard.press("ArrowUp");
        await page.keyboard.type("o");

        await expectLetters(quotationSquares(page), "____ __ _O__");
    });
});

test("Tab moves from the quotation to its source, then to the first answer", async ({ page }) => {
    // The source's squares hold the answers' first letters.
    await page.keyboard.press("Tab");
    await page.keyboard.type("lmr");
    await expectLetters(quotationSquares(page), "L___ __ M_R_");

    await page.keyboard.press("Tab");
    await page.keyboard.type("lee");
    await expectLetters(quotationSquares(page), "LE__ __ M_RE");
});

test("Shift+Tab moves from the quotation to the last answer", async ({ page }) => {
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.type("rss");

    await expectLetters(quotationSquares(page), "__SS __ __R_");
});

test("the backquote key switches between pencil and pen", async ({ page }) => {
    await page.keyboard.type("`l`e");

    await expectMarker(quotationSquares(page).nth(0), "pencil");
    await expectMarker(quotationSquares(page).nth(1), "pen");
});

test("a letter pressed along with Control isn't typed", async ({ page }) => {
    await page.keyboard.press("Control+b");
    await page.keyboard.type("l");

    await expectLetters(quotationSquares(page), "L___ __ ____");
});

test("a letter pressed along with Command isn't typed", async ({ page }) => {
    await page.keyboard.press("Meta+b");
    await page.keyboard.type("l");

    await expectLetters(quotationSquares(page), "L___ __ ____");
});
