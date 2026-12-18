/** Marks the section that is currently on screen and keeps it visible on narrow screens. */
class SectionNav extends HTMLElement {
  #observer?: IntersectionObserver;

  connectedCallback() {
    const line = this.querySelector("ol")!;
    const links = new Map([...this.querySelectorAll("a")].map(link => [link.hash.slice(1), link]));
    this.#observer = new IntersectionObserver(entries => {
      for (const { target, isIntersecting } of entries) {
        const link = links.get(target.id);
        if (!link) continue;
        if (!isIntersecting) { link.removeAttribute("aria-current"); continue; }
        link.setAttribute("aria-current", "true");
        line.scrollTo({ left: line.scrollLeft + link.getBoundingClientRect().left - line.clientWidth / 2 });
      }
    }, { rootMargin: "-50% 0px -49% 0px" });
    for (const section of document.querySelectorAll("[data-feature]")) this.#observer.observe(section);
  }

  disconnectedCallback() {
    this.#observer?.disconnect();
  }
}

customElements.define("section-nav", SectionNav);
