// @vitest-environment happy-dom
import { cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, expect, it } from "vitest";
import { I18N, LANGS, setLang } from "../../i18n.js";
import { PROMPT_EXAMPLES } from "../../prompt-examples";
import { PromptExamples } from "./PromptExamples";

beforeEach(() => { setLang("en"); });
afterEach(cleanup);

function PromptDraft({ initial = "" }: { initial?: string }) {
  const [prompt, setPrompt] = useState(initial);
  return <>
    <textarea id="prompt" aria-label="Prompt" value={prompt} onChange={event => setPrompt(event.target.value)} />
    <PromptExamples promptId="prompt" value={prompt} generated={false} onChange={setPrompt} />
  </>;
}
const promptField = () => screen.getByRole<HTMLTextAreaElement>("textbox", { name: "Prompt" });
const restoreButton = () => screen.queryByRole("button", { name: "Restore your prompt" });
const example = (name: string) => PROMPT_EXAMPLES.find(item => item.name === name)!.prompt;

it("offers three examples that can be reached and inserted with the keyboard", async () => {
  const user = userEvent.setup();
  render(<PromptDraft />);
  const buttons = within(screen.getByRole("group", { name: "Examples" })).getAllByRole("button");
  expect(buttons.map(button => button.textContent)).toEqual(["Indie Rock", "Lo-Fi", "Acoustic Folk"]);
  promptField().focus();
  await user.tab();
  await user.keyboard("{Enter}");
  expect(promptField().value).toBe(example("Indie Rock"));
  await user.tab();
  await user.keyboard(" ");
  expect(promptField().value).toBe(example("Lo-Fi"));
  expect(restoreButton()).toBeNull();
  expect(screen.getByRole("status").textContent).toBe("");
});

it("announces replaced text and restores it after switching between examples", async () => {
  const user = userEvent.setup();
  render(<PromptDraft initial="My song about rain" />);
  await user.click(screen.getByRole("button", { name: "Indie Rock" }));
  expect(screen.getByRole("status").textContent).toBe("Your own prompt was replaced.");
  await user.click(screen.getByRole("button", { name: "Acoustic Folk" }));
  restoreButton()!.focus();
  await user.keyboard("{Enter}");
  expect(promptField().value).toBe("My song about rain");
  expect(document.activeElement).toBe(promptField());
  expect(restoreButton()).toBeNull();
});

it("keeps an edited example restorable as well", async () => {
  const user = userEvent.setup();
  render(<PromptDraft initial="First draft" />);
  await user.click(screen.getByRole("button", { name: "Lo-Fi" }));
  await user.type(promptField(), " Add rain.");
  await user.click(restoreButton()!);
  expect(promptField().value).toBe("First draft");
  await user.click(restoreButton()!);
  expect(promptField().value).toBe(`${example("Lo-Fi")} Add rain.`);
});

it("leaves vocals open in every example", () => {
  for (const { prompt } of PROMPT_EXAMPLES) expect(prompt).not.toMatch(/\b(vocals?|voice|sing\w*|lyrics?|choir)\b/i);
});

it("translates the example controls into all twelve languages", () => {
  for (const language of Object.keys(LANGS)) for (const key of ["prompt_examples", "prompt_replaced", "prompt_restore"]) {
    expect((I18N as Record<string, Record<string, unknown>>)[language][key], `${language}:${key}`).toBeTruthy();
  }
});
