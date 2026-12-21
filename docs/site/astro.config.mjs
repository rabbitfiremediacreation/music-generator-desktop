import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";

const base = "/music-generator-desktop";

/** Keeps the release note URLs from before the separate release area working. */
const movedReleaseNotes = Object.fromEntries(
  ["de", "en"].flatMap((locale) =>
    ["0-2-0", "0-3-0"].map((version) => [
      `/${locale}/guides/release-${version}/`,
      `${base}/${locale}/releases/${version}/`,
    ]),
  ),
);

/** Sidebar group that lists every page of one guide directory. */
const guideGroup = (directory, label, de) => ({
  label,
  translations: { de },
  collapsed: true,
  items: [{ autogenerate: { directory: `guides/${directory}` } }],
});

export default defineConfig({
  site: "https://rabbitfiremediacreation.github.io",
  base,
  output: "static",
  trailingSlash: "always",
  redirects: movedReleaseNotes,
  // The hero draws the city with code from the app, which must use the packages installed here.
  vite: { resolve: { dedupe: ["slop3.js"] }, server: { fs: { allow: ["../.."] } } },
  integrations: [
    starlight({
      title: "Music Generator",
      logo: { src: "../../src-tauri/icons/128x128.png" },
      customCss: ["./src/styles/docs.css"],
      components: {
        PageFrame: "./src/components/PageFrame.astro",
      },
      defaultLocale: "de",
      locales: {
        de: { label: "Deutsch", lang: "de" },
        en: { label: "English", lang: "en" },
      },
      sidebar: [
        { slug: "guides" },
        guideGroup("installation", "Installation", "Installation"),
        guideGroup("music", "Making music", "Musik machen"),
        guideGroup("library", "Library & export", "Bibliothek & Export"),
        guideGroup("stems", "Stems & mixer", "Spuren & Mixer"),
        guideGroup("settings", "Settings", "Einstellungen"),
        guideGroup("help", "Help", "Hilfe"),
      ],
      editLink: {
        baseUrl: "https://github.com/rabbitfiremediacreation/music-generator-desktop/edit/main/docs/site/",
      },
      social: [
        {
          icon: "github",
          label: "GitHub",
          href: "https://github.com/rabbitfiremediacreation/music-generator-desktop",
        },
      ],
    }),
  ],
});
