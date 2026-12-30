import { defineConfig } from "@playwright/test";

export default defineConfig({
    fullyParallel: true,
    // A passing test takes well under a second. These limits leave room for a busy computer.
    timeout: 15_000,
    expect: { timeout: 3_000 },
    use: { baseURL: "https://player.test" },
});
