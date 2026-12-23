const find = <T extends Element = HTMLElement>(selector: string) => document.querySelector<T>(selector)!;

const swap = find("#swap");
const swapButton = find("[data-swap]");
const when = find("[data-when]");

for (const line of document.querySelectorAll<HTMLElement>(".version [data-text]")) {
  [...(line.dataset.text ?? "")].forEach((character, index) => {
    const cell = document.createElement("b");
    cell.textContent = character;
    cell.style.setProperty("--i", String(index));
    line.append(cell);
  });
}

swapButton.addEventListener("click", () => {
  const swapped = swap.dataset.swapped !== "true";
  swap.dataset.swapped = String(swapped);
  swapButton.textContent = swapped ? "Restore original" : "Swap";
  when.textContent = swapped
    ? "Version 310.9.16, released October 2026"
    : "Version 3.7.20, released September 2024";
});

const tabs = [...document.querySelectorAll<HTMLButtonElement>("[role=tab]")];
const panel = find("#view");
const view = find<HTMLImageElement>("[data-view]");
const caption = find("[data-caption]");
let request = 0;

async function show(tab: HTMLButtonElement) {
  const { shot, alt, text } = tab.dataset;
  const current = ++request;
  for (const other of tabs) {
    other.setAttribute("aria-selected", String(other === tab));
    other.tabIndex = other === tab ? 0 : -1;
  }
  panel.setAttribute("aria-labelledby", tab.id);
  caption.textContent = text ?? "";
  const next = new Image();
  next.sizes = view.sizes;
  next.srcset = `./shots/${shot}-small.webp 1200w, ./shots/${shot}.webp 2560w`;
  await next.decode().catch(() => undefined);
  if (current !== request) return;
  view.srcset = next.srcset;
  view.src = `./shots/${shot}.webp`;
  view.alt = alt ?? "";
  view.animate([{ opacity: 0.25 }, { opacity: 1 }], { duration: 260, easing: "ease-out" });
}

tabs.forEach((tab, index) => {
  tab.addEventListener("click", () => void show(tab));
  tab.addEventListener("keydown", (event) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (!step) return;
    const next = tabs[(index + step + tabs.length) % tabs.length];
    next?.focus();
    if (next) void show(next);
  });
});

if (!navigator.userAgent.includes("Windows")) {
  find("[data-platform]").textContent = "Ember runs on Windows. Open this page on your PC to install it.";
}
