export const uiModes = ["easy", "advanced"] as const;
export type UiMode = typeof uiModes[number];
