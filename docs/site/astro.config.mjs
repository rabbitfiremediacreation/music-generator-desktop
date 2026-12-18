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

export default defineConfig({
  site: "https://rabbitfiremediacreation.github.io",
  base,
  output: "static",
  trailingSlash: "always",
  redirects: movedReleaseNotes,
  integrations: [
    starlight({
      title: "Music Generator",
      logo: { src: "../../src-tauri/icons/128x128.png" },
      customCss: ["./src/styles/docs.css"],
      components: {
        PageFrame: "./src/components/PageFrame.astro",
        SocialIcons: "./src/components/SocialIcons.astro",
      },
      defaultLocale: "de",
      locales: {
        de: { label: "Deutsch", lang: "de" },
        en: { label: "English", lang: "en" },
      },
      sidebar: [
        { slug: "" },
        {
          label: "Release notes",
          translations: { de: "Release Notes" },
          items: [{ autogenerate: { directory: "releases" } }],
        },
        {
          label: "Guides",
          translations: { de: "Anleitungen" },
          items: [{ autogenerate: { directory: "guides" } }],
        },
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
