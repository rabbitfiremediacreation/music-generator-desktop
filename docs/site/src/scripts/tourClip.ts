/** Plays a clip while it is on screen. The button and reduced motion keep it paused; without JavaScript the native controls remain. */
class TourClip extends HTMLElement {
  connectedCallback() {
    const video = this.querySelector("video")!;
    const button = this.querySelector("button")!;
    let wanted = !matchMedia("(prefers-reduced-motion: reduce)").matches;
    let visible = false;

    const update = () => {
      if (wanted && visible) void video.play().catch(() => {});
      else video.pause();
    };
    const label = () => {
      this.toggleAttribute("data-playing", !video.paused);
      button.setAttribute("aria-label", (video.paused ? this.dataset.play : this.dataset.pause) ?? "");
    };

    video.controls = false;
    button.hidden = false;
    button.addEventListener("click", () => { wanted = video.paused; update(); });
    video.addEventListener("play", label);
    video.addEventListener("pause", label);
    new IntersectionObserver(([entry]) => { visible = entry!.isIntersecting; update(); }, { threshold: 0.35 }).observe(this);
    label();
  }
}

customElements.define("tour-clip", TourClip);
