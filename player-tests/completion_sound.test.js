// The sound that marks a puzzle's completion.

import { expect } from "@playwright/test";
import { openPuzzle, test } from "./test_site.js";

// Puts a meter in front of the speakers, for `readVolume` to read. A page plays sound through the
// `destination` of an audio context, which is normally the speakers. Here, `destination` is a meter
// that passes the sound on to the speakers, which Playwright mutes.
test.beforeEach(({ page }) =>
    page.addInitScript(() => {
        window.AudioContext = class extends AudioContext {
            constructor(options) {
                super(options);
                window.soundMeter = new AnalyserNode(this);
                window.soundMeter.connect(super.destination);
            }
            get destination() {
                return window.soundMeter;
            }
        };
    }),
);

// Returns how loud the page is at the moment, with 0 for silence.
function readVolume(page) {
    return page.evaluate(() => {
        // The page sets up its audio only once the solver presses a key, clicks, or taps.
        if (!window.soundMeter) {
            return 0;
        }
        const samples = new Float32Array(window.soundMeter.fftSize);
        window.soundMeter.getFloatTimeDomainData(samples);
        return Math.max(...samples.map(Math.abs));
    });
}

// Expects the page to be silent even after a second, which gives a sound that it just asked for
// time to start. The completion sound starts after a tenth of a second and lasts almost four.
async function expectSilence(page) {
    await page.waitForTimeout(1000);
    expect(await readVolume(page)).toBe(0);
}

test("the last letter plays the sound, and the letters before it don't", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less is mor");
    await expectSilence(page);

    await page.keyboard.type("e");
    await expect.poll(() => readVolume(page)).toBeGreaterThan(0);
});

test("opening a finished puzzle plays no sound", async ({ page }) => {
    await openPuzzle(page);
    await page.keyboard.type("less is more");
    await page.reload();
    await expect(page.getByText("Less is more.")).toBeVisible();

    // The page sets up its audio at the first key press, so a sound held back until then would
    // start here.
    await page.keyboard.press("ArrowRight");
    await expectSilence(page);
});
