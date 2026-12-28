// @vitest-environment happy-dom
import { globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";

const frontend = join(import.meta.dirname, "..");
const styles = globSync("**/*.css", { cwd: frontend }).map(file => ({
  file, css: readFileSync(join(frontend, file), "utf8"),
}));

it("uses theme tokens without local fallbacks", () => {
  for (const { file, css } of styles) {
    expect(css.match(/var\(\s*--theme-[\w-]+\s*,/g), file).toBeNull();
  }
});

it("provides every theme token in Classic, also before a theme is selected", () => {
  const tokens = new Set(["--theme-wave"]);
  for (const { css } of styles) {
    for (const [, token] of css.matchAll(/var\(\s*(--theme-[\w-]+)/g)) tokens.add(token);
  }

  const sheet = document.createElement("style");
  sheet.textContent = readFileSync(join(import.meta.dirname, "themes.css"), "utf8").replace(/@import [^;]+;/g, "");
  document.head.append(sheet);
  const root = document.documentElement;
  try {
    for (const theme of [undefined, "classic"]) {
      if (theme) root.dataset.theme = theme;
      const style = getComputedStyle(root);
      expect([...tokens].filter(token => !style.getPropertyValue(token).trim()), theme).toEqual([]);
    }
  } finally {
    delete root.dataset.theme;
    sheet.remove();
  }
});
