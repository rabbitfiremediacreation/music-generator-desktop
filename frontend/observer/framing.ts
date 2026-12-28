/** Find the actual divider without changing the app grid or querying layout every frame. */
export function framing(canvas: HTMLCanvasElement) {
  const studio = canvas.closest(".workspace");
  let center = .5, portrait = .5;
  function align() {
    const card = studio?.querySelector("#studio .wrap:not([hidden]) > :is(.generation-card,.easy-create):not([hidden])");
    if (!card) return;
    const edge = card.getBoundingClientRect().right;
    if (edge <= 0) return;
    const split = edge < innerWidth * .7;
    center = split ? (edge + 8) / innerWidth : .7;
    portrait = split ? center + Math.min(.21, .29 * innerHeight / innerWidth) : .59;
  }
  const resize = new ResizeObserver(align);
  if (studio) {
    resize.observe(studio);
    studio.querySelectorAll("#studio .wrap").forEach(wrap => resize.observe(wrap));
  }
  const mode = new MutationObserver(align);
  if (studio) mode.observe(studio, { attributes: true, attributeFilter: ["class"] });
  const layout = studio?.querySelector("#studio");
  if (layout) mode.observe(layout, { subtree: true, attributes: true, attributeFilter: ["hidden"] });
  align();
  return {
    studio: Boolean(studio),
    get center() { return center; },
    get portrait() { return portrait; },
    dispose() { resize.disconnect(); mode.disconnect(); },
  };
}
