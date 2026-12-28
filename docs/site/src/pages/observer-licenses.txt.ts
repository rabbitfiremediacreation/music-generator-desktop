import observer from "../../../../licenses/Observer.txt?raw";
import renderer from "../../../../static/vendor/observer.LICENSE.txt?raw";
import serif from "../../../../licenses/Instrument-Serif-OFL.txt?raw";
import mono from "../../../../licenses/IBM-Plex-Mono-OFL.txt?raw";

/** Keep the artwork and dependency notices available alongside the published files. */
export function GET() {
  return new Response([observer, renderer, serif, mono].join("\n\n"), {
    headers: { "Content-Type": "text/plain; charset=utf-8" },
  });
}
