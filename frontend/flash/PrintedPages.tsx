import type { ReactNode } from "react";
import "./printed-pages.css";

/** The pages of a sheet for the printer. They look like those of the PDF, with the app and the model named below. */
export function PrintedPages({ pages, notice }: { pages: ReactNode[]; notice: string }) {
  return <div className="printed-pages" aria-hidden="true">
    {pages.map((page, index) => <section key={index}>
      {page}
      <footer>
        <img src="/favicon.svg" alt="" />
        <p><strong>Music Generator</strong><span>{notice}</span></p>
        <span>{index + 1}/{pages.length}</span>
      </footer>
    </section>)}
  </div>;
}
