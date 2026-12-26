import type { ImageMetadata } from "astro";
import cybertek from "../assets/videos/cybertek.webp";
import davinciResolve from "../assets/videos/davinci-resolve.webp";
import desktopApp from "../assets/videos/desktop-app.webp";
import fairydust from "../assets/videos/fairydust.webp";
import firstVideo from "../assets/videos/first-video.webp";
import phone from "../assets/videos/phone.webp";
import tenDaysLater from "../assets/videos/ten-days-later.webp";
import type { Locale, LocalizedText } from "./releases";

interface Video {
  youtubeId: string;
  published: string;
  seconds: number;
  /** The version on screen, because most videos are older than the current release. */
  shows: LocalizedText;
  title: LocalizedText;
  text: LocalizedText;
}

export interface TopicVideo extends Video { cover: ImageMetadata; }
export interface TutorialVideo extends Video { platform: "macos" | "windows"; }

export const playlistUrl = "https://www.youtube.com/playlist?list=PLem3ve4UEZfg";

export const videoCopy = {
  de: {
    title: "Videos",
    intro: "ALPHATESTER zeigt den Music Generator auf YouTube: was er kann und wie du ihn installierst.",
    playlist: "Playlist auf YouTube",
    topics: "Themen",
    tutorials: "Tutorials",
    outdated: "Diese Videos zeigen ältere Versionen, einzelne Schritte sehen heute anders aus. Aktuell ist die",
    installation: "Installationsanleitung",
  },
  en: {
    title: "Videos",
    intro: "ALPHATESTER shows Music Generator on YouTube: what it can do and how to install it. The videos are in German.",
    playlist: "Playlist on YouTube",
    topics: "Topics",
    tutorials: "Tutorials",
    outdated: "These videos show older versions, and some steps look different today. For the current steps, see the",
    installation: "installation guide",
  },
} as const;

const version = (number: string): LocalizedText => ({ de: `Version ${number}`, en: `Version ${number}` });
const webApp: LocalizedText = { de: "Alte Web-App", en: "Old web app" };
const firstApp: LocalizedText = { de: "Frühe Desktop-App", en: "Early desktop app" };

/** Newest first. */
export const topicVideos: readonly TopicVideo[] = [
  {
    youtubeId: "zwSyAwAH4ik", published: "2026-12-24", seconds: 608, shows: version("0.5.0"), cover: cybertek,
    title: { de: "0.5.0 CyberTek: Songs mastern", en: "0.5.0 CyberTek: master your songs" },
    text: {
      de: "Mastern mit Hörprobe, Musik aus Bildern, bis zu 53 Spuren, ACE Music v1 Flash und die CyberTek-Stadt.",
      en: "Mastering with a listening example, music from images, up to 53 stems, ACE Music v1 Flash and the CyberTek city.",
    },
  },
  {
    youtubeId: "ujGI78EdHBQ", published: "2026-12-17", seconds: 79, shows: version("0.3.0"), cover: davinciResolve,
    title: { de: "Plugin für DaVinci Resolve", en: "Plugin for DaVinci Resolve" },
    text: {
      de: "Prompt eintippen, und die Musik landet in der Timeline. Dafür brauchst du DaVinci Resolve Studio und die App mit eingeschaltetem MCP.",
      en: "Type a prompt and the music lands in your timeline. You need DaVinci Resolve Studio and the app with MCP turned on.",
    },
  },
  {
    youtubeId: "31z7_N-XWLc", published: "2026-12-08", seconds: 433, shows: version("0.3.0"), cover: fairydust,
    title: { de: "0.3.0 Fairydust: zerlegen, remixen, mischen", en: "0.3.0 Fairydust: separate, remix, mix" },
    text: {
      de: "Remix, Spurtrennung in bis zu sechs Spuren, der Mixer und alle zehn Themes.",
      en: "Remix, separation into up to six stems, the mixer and all ten themes.",
    },
  },
  {
    youtubeId: "AZVVk2wDhV0", published: "2026-11-18", seconds: 487, shows: version("0.2.0"), cover: phone,
    title: { de: "Der Music Generator auf dem Handy", en: "Music Generator on your phone" },
    text: {
      de: "Handy per QR-Code verbinden, Songs hören und erstellen. Dazu die MCP-Schnittstelle für KI-Assistenten.",
      en: "Connect your phone with a QR code, listen to songs and create new ones. Plus the MCP interface for AI assistants.",
    },
  },
  {
    youtubeId: "utlWx3HEIAg", published: "2026-10-27", seconds: 719, shows: version("0.1.3"), cover: desktopApp,
    title: { de: "Der Music Generator wird eine App", en: "Music Generator becomes an app" },
    text: {
      de: "Installation ohne Terminal, der Startassistent und Songs bis zehn Minuten.",
      en: "Installation without a terminal, the setup assistant and songs of up to ten minutes.",
    },
  },
  {
    youtubeId: "LRjSwjwvsHI", published: "2026-10-20", seconds: 636, shows: webApp, cover: tenDaysLater,
    title: { de: "Eure Wünsche nach zehn Tagen", en: "Your wishes after ten days" },
    text: {
      de: "Zwölf Sprachen, das XL-Modell und der Knopf, mit dem du eine Idee aufnimmst.",
      en: "Twelve languages, the XL model and the button that records an idea.",
    },
  },
  {
    youtubeId: "zeEpZhNSnqw", published: "2026-10-09", seconds: 373, shows: webApp, cover: firstVideo,
    title: { de: "Wie alles anfing", en: "How it all began" },
    text: {
      de: "Warum es den Music Generator gibt und was die erste Fassung konnte.",
      en: "Why Music Generator exists and what the first version could do.",
    },
  },
];

/** Newest first. */
export const tutorialVideos: readonly TutorialVideo[] = [
  {
    youtubeId: "CmuYYZ2FmKg", published: "2026-11-16", seconds: 98, shows: version("0.2.0"), platform: "macos",
    title: { de: "Auf dem Mac installieren", en: "Install on a Mac" },
    text: { de: "DMG laden, einrichten, ersten Song erzeugen.", en: "Download the DMG, set up the app, create your first song." },
  },
  {
    youtubeId: "6hWMa5771I8", published: "2026-11-16", seconds: 103, shows: version("0.2.0"), platform: "windows",
    title: { de: "Unter Windows installieren", en: "Install on Windows" },
    text: { de: "Mit dem MSI-Installer oder als ZIP, bis zum ersten Song.", en: "With the MSI installer or as a ZIP, up to your first song." },
  },
  {
    youtubeId: "A77GJhlc7mI", published: "2026-10-27", seconds: 80, shows: firstApp, platform: "macos",
    title: { de: "Auf dem Mac installieren", en: "Install on a Mac" },
    text: { de: "DMG öffnen und in den Programme-Ordner ziehen.", en: "Open the DMG and drag the app to the Applications folder." },
  },
  {
    youtubeId: "-vWQ22-32SA", published: "2026-10-27", seconds: 72, shows: firstApp, platform: "windows",
    title: { de: "Unter Windows installieren", en: "Install on Windows" },
    text: { de: "ZIP entpacken und starten.", en: "Extract the ZIP and start the app." },
  },
  {
    youtubeId: "FxNSXj_wMBQ", published: "2026-10-20", seconds: 91, shows: webApp, platform: "macos",
    title: { de: "Web-App auf dem Mac", en: "Web app on a Mac" },
    text: { de: "Schritt für Schritt mit dem Installer von GitHub.", en: "Step by step with the installer from GitHub." },
  },
  {
    youtubeId: "se2g3tRFzrg", published: "2026-10-20", seconds: 85, shows: webApp, platform: "windows",
    title: { de: "Web-App unter Windows", en: "Web app on Windows" },
    text: { de: "Schritt für Schritt mit NVIDIA-Grafikkarte.", en: "Step by step with an NVIDIA graphics card." },
  },
];

export function videosHref(locale: Locale): string {
  return `${import.meta.env.BASE_URL}${locale}/videos/`;
}

export function watchUrl(video: Video): string {
  return `https://youtu.be/${video.youtubeId}`;
}

/** Formats a length as minutes and seconds, such as 7:13. */
export function formatLength(seconds: number): string {
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}
