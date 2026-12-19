import { getCollection, type CollectionEntry } from "astro:content";
import { desktopRelease, type Locale } from "./releases";

type DocsEntry = CollectionEntry<"docs">;
type Release = NonNullable<DocsEntry["data"]["release"]>;
export type ReleaseEntry = DocsEntry & { data: { release: Release } };

export const releaseCopy = {
  de: {
    title: "Release Notes",
    intro: "Was in jeder Version dazugekommen ist, mit Bildern, Einzelheiten und bekannten Grenzen.",
    draft: "Entwurf", read: "Was ist neu?",
    highlights: "Highlights", download: "Herunterladen", video: "Video ansehen", compare: "Alle Commits",
    versions: "Versionen", contents: "Auf dieser Seite", edit: "Seite bearbeiten", previous: "Davor",
  },
  en: {
    title: "Release notes",
    intro: "What each version added, with screenshots, details and known limitations.",
    draft: "Draft", read: "What’s new?",
    highlights: "Highlights", download: "Download", video: "Watch the video (in German)", compare: "All commits",
    versions: "Versions", contents: "On this page", edit: "Edit page", previous: "Previously",
  },
} as const;

/** Recognizes docs pages that carry release data. */
export function isReleaseEntry(entry: DocsEntry): entry is ReleaseEntry {
  return entry.data.release !== undefined;
}

/** Lists a language's releases, newest first. Drafts only appear in the dev server. */
export async function listReleases(locale: Locale): Promise<ReleaseEntry[]> {
  const entries = await getCollection("docs", ({ id, data }) =>
    id.startsWith(`${locale}/releases/`) && (import.meta.env.DEV || !data.draft));
  return entries.filter(isReleaseEntry)
    .sort((a, b) => b.data.release.version.localeCompare(a.data.release.version, "en", { numeric: true }));
}

export function releaseHref(entry: ReleaseEntry): string {
  return `${import.meta.env.BASE_URL}${entry.id}/`;
}

export function releasesHref(locale: Locale): string {
  return `${import.meta.env.BASE_URL}${locale}/releases/`;
}

/** The notes of the version offered for download. */
export async function currentRelease(locale: Locale): Promise<ReleaseEntry | undefined> {
  return (await listReleases(locale)).find(({ data }) => data.release.version === desktopRelease.notesVersion);
}

/** The highlights of the version offered for download, each with a link to its section. */
export async function currentHighlights(locale: Locale): Promise<{ title: string; href: string }[]> {
  const current = await currentRelease(locale);
  return current?.data.release.highlights.map(({ title, section }) => ({ title, href: `${releaseHref(current)}#${section}` })) ?? [];
}

/** Links to the notes of the version offered for download. */
export function currentReleaseHref(locale: Locale): string {
  return `${releasesHref(locale)}${desktopRelease.notesVersion.replaceAll(".", "-")}/`;
}

export function formatReleaseDate(date: Date, locale: Locale): string {
  return date.toLocaleDateString(locale === "de" ? "de-DE" : "en-GB", { dateStyle: "long", timeZone: "UTC" });
}
