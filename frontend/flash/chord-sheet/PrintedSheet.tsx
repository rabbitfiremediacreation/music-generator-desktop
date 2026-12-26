/** The pages for the printer. They look like those of the PDF, with the app and the model named on top. */
export function PrintedSheet({ pages, notice }: { pages: string[]; notice: string }) {
  return <div className="chord-sheet-print" aria-hidden="true">
    {pages.map((page, index) => <section key={index}>
      <header>
        <img src="/favicon.svg" alt="" />
        <p><strong>Music Generator</strong><span>{notice}</span></p>
        <span>{index + 1}/{pages.length}</span>
      </header>
      <pre>{page}</pre>
    </section>)}
  </div>;
}
