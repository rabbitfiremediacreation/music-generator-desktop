import type { FlashComponent } from "./types";
import type { flashText } from "./messages";

export function formatBytes(bytes: number, language: string): string {
  const number = new Intl.NumberFormat(language, { maximumFractionDigits: 1 });
  return bytes >= 1024 ** 3 ? `${number.format(bytes / 1024 ** 3)} GiB` : `${number.format(bytes / 1024 ** 2)} MiB`;
}

export const knownBytes = (components: FlashComponent[]) => components.reduce((total, { bytes }) => total + (bytes ?? 0), 0);

/** State a total only when the publisher names every size. */
export function runtimeSize(components: FlashComponent[], language: string, text: ReturnType<typeof flashText>): string {
  const total = formatBytes(knownBytes(components), language);
  return components.some(({ bytes }) => bytes === null) ? text.size_at_least(total) : total;
}
