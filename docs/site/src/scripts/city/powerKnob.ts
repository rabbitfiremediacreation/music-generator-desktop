/** The big knob of the hero. The whole page glows as strong as it is turned up. */
class PowerKnob extends HTMLElement {
  connectedCallback() {
    const input = this.querySelector("input")!, output = this.querySelector("output")!;
    const turn = () => {
      const power = String(input.valueAsNumber / Number(input.max));
      document.documentElement.style.setProperty("--power", power);
      output.value = input.value;
      input.setAttribute("aria-valuetext", input.value === "0" ? this.dataset.off! : input.value);
    };
    input.addEventListener("input", turn);
    turn();
  }
}

customElements.define("power-knob", PowerKnob);
