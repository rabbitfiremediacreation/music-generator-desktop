// @vitest-environment happy-dom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { GenerationProgress } from "./GenerationActivity";
import type { JobProgress } from "./types";

afterEach(cleanup);

const running: JobProgress = { job_id: "a", sequence: 1, phase: "generation", step: null, total_steps: null, elapsed_seconds: 65, overall_percent: 3 };

it("shows no percentage for an engine that only reports that it is running", () => {
  render(<GenerationProgress label="Musik" details="Musik · 1:05" progress={running} />);
  expect(screen.getByText("Musik · 1:05")).toBeTruthy();
  expect(screen.queryByText(/%/)).toBeNull();
  expect(screen.getByRole("progressbar").hasAttribute("value")).toBe(false);
});

it("keeps the percentage of an engine that counts its audio", () => {
  render(<GenerationProgress label="Musik" details="Musik" progress={{ ...running, step: 20, total_steps: 40, overall_percent: 48 }} />);
  expect(screen.getByText("≈ 48%")).toBeTruthy();
});
