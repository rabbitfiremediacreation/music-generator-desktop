// @vitest-environment happy-dom
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, expect, it } from "vitest";
import { I18N, LANGS, setLang } from "../../i18n.js";
import { PROMPT_EXAMPLES } from "../../prompt-examples";
import { STYLE_TAGS } from "../../prompts";
import { PromptExamplesMenu, ReplacedDraftNotice } from "./PromptExamples";
import { usePromptExamples } from "./usePromptExamples";

beforeEach(() => { setLang("en"); });
afterEach(cleanup);

function DraftForm({ prompt = "", style = "", generated = false }) {
  const [draft, setDraft] = useState({ prompt, style, generated });
  const examples = usePromptExamples(draft, setDraft);
  return <>
    <PromptExamplesMenu onChoose={examples.insert} />
    <textarea id="prompt" aria-label="Prompt" value={draft.prompt} onChange={event => setDraft({ ...draft, prompt: event.target.value, generated: false })} />
    <input aria-label="Style" value={draft.style} onChange={event => setDraft({ ...draft, style: event.target.value })} />
    <span data-testid="generated">{String(draft.generated)}</span>
    <ReplacedDraftNotice promptId="prompt" visible={examples.canRestore} onRestore={examples.restore} />
  </>;
}
const field = (name: string) => screen.getByRole<HTMLTextAreaElement>("textbox", { name });
const draft = () => [field("Prompt").value, field("Style").value];
const restoreButton = () => screen.queryByRole("button", { name: "Restore your input" });
const example = (name: string) => { const { prompt, style } = PROMPT_EXAMPLES.find(item => item.name === name)!; return [prompt, style]; };
async function choose(name: string) {
  await userEvent.click(screen.getByRole("button", { name: "Examples" }));
  await userEvent.click(screen.getByRole("menuitem", { name }));
}

it("offers three examples in a menu that works with the keyboard", async () => {
  const user = userEvent.setup();
  render(<DraftForm />);
  await user.tab();
  await user.keyboard("{Enter}");
  expect(screen.getAllByRole("menuitem").map(item => item.textContent)).toEqual(["Indie Rock", "Lo-Fi", "Acoustic Folk"]);
  await user.keyboard("{ArrowDown}{Enter}");
  expect(draft()).toEqual(example("Lo-Fi"));
  expect(screen.queryByRole("menu")).toBeNull();
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Examples" }));
  expect(restoreButton()).toBeNull();
  expect(screen.getByRole("status").textContent).toBe("");
});

it("announces a replaced draft and restores its prompt and style after switching examples", async () => {
  render(<DraftForm prompt="My song about rain" style="techno" />);
  await choose("Indie Rock");
  expect(draft()).toEqual(example("Indie Rock"));
  expect(screen.getByRole("status").textContent).toBe("Your input was replaced.");
  await choose("Acoustic Folk");
  restoreButton()!.focus();
  await userEvent.keyboard("{Enter}");
  expect(draft()).toEqual(["My song about rain", "techno"]);
  expect(document.activeElement).toBe(field("Prompt"));
  expect(restoreButton()).toBeNull();
});

it("keeps the first draft and an edited example restorable", async () => {
  render(<DraftForm prompt="First draft" />);
  await choose("Lo-Fi");
  await userEvent.type(field("Style"), ", piano");
  await choose("Acoustic Folk");
  await userEvent.click(restoreButton()!);
  expect(draft()).toEqual([example("Lo-Fi")[0], `${example("Lo-Fi")[1]}, piano`]);
  await userEvent.click(restoreButton()!);
  expect(draft()).toEqual(["First draft", ""]);
  await userEvent.click(restoreButton()!);
  expect(draft()).toEqual([example("Lo-Fi")[0], `${example("Lo-Fi")[1]}, piano`]);
});

it("replaces a generated prompt silently unless the style is the user's own", async () => {
  const view = render(<DraftForm prompt="Rolled" generated />);
  await choose("Lo-Fi");
  expect(restoreButton()).toBeNull();
  view.unmount();
  render(<DraftForm prompt="Rolled" style="techno" generated />);
  await choose("Lo-Fi");
  await userEvent.click(restoreButton()!);
  expect(draft()).toEqual(["Rolled", "techno"]);
  expect(screen.getByTestId("generated").textContent).toBe("true");
});

it("leaves vocals open and selects only offered style tags", () => {
  for (const { prompt, style } of PROMPT_EXAMPLES) {
    expect(`${prompt} ${style}`).not.toMatch(/\b(vocals?|voice|sing\w*|lyrics?|choir)\b/i);
    expect(style.split(", ").filter(tag => !STYLE_TAGS.includes(tag))).toEqual([]);
  }
});

it("translates the example controls into all twelve languages", () => {
  for (const language of Object.keys(LANGS)) for (const key of ["prompt_examples", "prompt_replaced", "prompt_restore"]) {
    expect((I18N as Record<string, Record<string, unknown>>)[language][key], `${language}:${key}`).toBeTruthy();
  }
});
