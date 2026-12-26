import { useI18n } from "../../react/i18n";

/** Sizes as people know them from their computer: memory in powers of 1024, disks in powers of 1000. */
export function useSizes() {
  const { language } = useI18n();
  const number = new Intl.NumberFormat(language, { maximumFractionDigits: 1 });
  return {
    memory: (bytes: number) => `${number.format(bytes / 1024 ** 3)} GB`,
    disk: (bytes: number) => `${number.format(bytes / 1000 ** 3)} GB`,
  };
}

/** A time that can reach many hours, for example 2:05:09. */
export function workTime(seconds: number): string {
  const whole = Math.floor(seconds), hours = Math.floor(whole / 3600), minutes = Math.floor(whole / 60) % 60;
  const two = (value: number) => String(value).padStart(2, "0");
  return hours ? `${hours}:${two(minutes)}:${two(whole % 60)}` : `${minutes}:${two(whole % 60)}`;
}
