// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { openUrl } from "@tauri-apps/plugin-opener";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { I18nProvider } from "../i18n";
import { ReportSettings } from "./ReportSettings";
import { LANGS } from "../../locales";
import { I18N, setLang, t } from "../../i18n.js";
import { problemReportKeys, problemReportTranslations } from "../../problem-report-i18n";

const mocks = vi.hoisted(() => ({ problemReport: vi.fn(), saveProblemLogs: vi.fn() }));
vi.mock("../../backend", () => ({ backend: mocks }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

const project = "https://github.com/rabbitfiremediacreation/music-generator-desktop";
const onError = vi.fn();
const writeText = vi.fn();
const client = () => new QueryClient();
const view = (active = true, queries = client()) => <QueryClientProvider client={queries}><I18nProvider><ReportSettings active={active} onError={onError} /></I18nProvider></QueryClientProvider>;
const button = (key: string) => screen.getByRole<HTMLButtonElement>("button", { name: new RegExp(`^${t(key)}`) });

beforeEach(() => {
  vi.resetAllMocks(); setLang("en");
  mocks.problemReport.mockResolvedValue("- **App:** 0.5.1");
  vi.mocked(openUrl).mockResolvedValue();
  vi.stubGlobal("navigator", { ...navigator, clipboard: { writeText } });
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

it("copies exactly the template it shows and only when asked", async () => {
  writeText.mockResolvedValue(undefined);
  render(view());
  const preview = await screen.findByRole("region", { name: t("report_preview") });
  fireEvent.change(screen.getByRole("textbox", { name: t("report_problem") }), { target: { value: " It crashed. " } });
  const template = `### What happened?\n\nIt crashed.\n\n### How can the problem be reproduced?\n\nNot specified\n\n### App and computer\n\n- **App:** 0.5.1`;
  expect(preview.textContent).toBe(template);
  expect(writeText).not.toHaveBeenCalled();
  expect(openUrl).not.toHaveBeenCalled();
  fireEvent.click(button("report_copy"));
  await screen.findByText(t("report_copied"));
  expect(writeText).toHaveBeenCalledExactlyOnceWith(template);
  expect(openUrl).not.toHaveBeenCalled();
  fireEvent.change(screen.getByRole("textbox", { name: t("report_steps") }), { target: { value: "Click" } });
  expect(screen.queryByText(t("report_copied"))).toBeNull();
});

it("opens the issue pages without putting the report into the address", async () => {
  render(view());
  await screen.findByRole("region", { name: t("report_preview") });
  for (const [key, url] of [["report_issues", `${project}/issues`], ["report_new_issue", `${project}/issues/new`], ["report_project", project]]) {
    fireEvent.click(button(key));
    expect(openUrl).toHaveBeenLastCalledWith(url);
  }
  vi.mocked(openUrl).mockRejectedValue(new Error("no browser"));
  fireEvent.click(button("report_new_issue"));
  await waitFor(() => expect(onError).toHaveBeenCalledWith(new Error("no browser")));
});

it("keeps the template usable when copying or the report fails", async () => {
  mocks.problemReport.mockRejectedValueOnce(new Error("broken"));
  writeText.mockRejectedValue(new Error("denied"));
  render(view());
  const preview = await screen.findByRole("region", { name: t("report_preview") });
  expect(preview.textContent).toContain(t("report_failed"));
  fireEvent.click(button("report_copy"));
  expect((await screen.findByText(t("report_copy_failed"))).getAttribute("role")).toBe("alert");
  fireEvent.click(button("settings_retry"));
  await waitFor(() => expect(preview.textContent).toContain("0.5.1"));
});

it("reads the report only while the page is open, and again on the next visit", async () => {
  const queries = client();
  const { rerender } = render(view(false, queries));
  expect(mocks.problemReport).not.toHaveBeenCalled();
  rerender(view(true, queries));
  await screen.findByText(/0\.5\.1/);
  rerender(view(false, queries));
  mocks.problemReport.mockResolvedValue("- **App:** 0.6.0");
  rerender(view(true, queries));
  await screen.findByText(/0\.6\.0/);
});

it("warns before it saves the logs and confirms only a saved file", async () => {
  render(view());
  const save = button("report_logs_save");
  expect(document.getElementById(save.getAttribute("aria-describedby")!)?.textContent).toBe(t("report_logs_warning"));
  let finish = (_saved: boolean) => {};
  mocks.saveProblemLogs.mockImplementation(() => new Promise<boolean>(resolve => { finish = resolve; }));
  fireEvent.click(save);
  await waitFor(() => expect(save.disabled).toBe(true));
  finish(true);
  await screen.findByText(t("report_logs_saved"));
  expect(mocks.saveProblemLogs).toHaveBeenCalledExactlyOnceWith(t("report_logs_save"));
  fireEvent.click(save);
  await waitFor(() => expect(save.disabled).toBe(true));
  finish(false);
  await waitFor(() => expect(save.disabled).toBe(false));
  expect(screen.queryByText(t("report_logs_saved"))).toBeNull();
  expect(onError).not.toHaveBeenCalled();
});

it("reports logs that could not be saved", async () => {
  mocks.saveProblemLogs.mockRejectedValue(new Error("disk full"));
  render(view());
  fireEvent.click(button("report_logs_save"));
  await waitFor(() => expect(onError.mock.calls[0]?.[0]).toEqual(new Error("disk full")));
  expect(screen.queryByText(t("report_logs_saved"))).toBeNull();
});

it("is translated into every language", () => {
  expect(Object.keys(problemReportTranslations).sort()).toEqual(Object.keys(LANGS).sort());
  for (const language of Object.keys(LANGS)) {
    const messages = (I18N as Record<string, Record<string, unknown>>)[language];
    for (const key of problemReportKeys) expect(messages[key], `${language}:${key}`).toBeTruthy();
  }
});
