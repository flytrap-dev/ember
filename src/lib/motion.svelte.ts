import { tick } from "svelte";
import type { Attachment } from "svelte/attachments";
import { cubicIn, cubicOut } from "svelte/easing";
import type { TransitionConfig } from "svelte/transition";

export type MotionChoice = "full" | "system" | "reduced";

const STORAGE_KEY = "motion";
const systemQuery = window.matchMedia("(prefers-reduced-motion: reduce)");
const MORPH_NAME = "game-art";

function readChoice(): MotionChoice {
  const saved = localStorage.getItem(STORAGE_KEY);
  return saved === "system" || saved === "reduced" ? saved : "full";
}

export const motion = $state({ choice: readChoice(), systemReduced: systemQuery.matches });

systemQuery.addEventListener("change", (event) => {
  motion.systemReduced = event.matches;
  applyMotion();
});

export function isReduced(): boolean {
  return motion.choice === "reduced" || (motion.choice === "system" && motion.systemReduced);
}

export function applyMotion(): void {
  document.documentElement.dataset.motion = isReduced() ? "reduced" : "full";
}

export function setMotion(choice: MotionChoice): void {
  motion.choice = choice;
  localStorage.setItem(STORAGE_KEY, choice);
  applyMotion();
}

export function flipOptions(): { duration: number; easing: typeof cubicOut } {
  return { duration: isReduced() ? 0 : 280, easing: cubicOut };
}

interface Movement {
  x?: number;
  y?: number;
  scale?: number;
}

function move({ x = 0, y = 0, scale = 1 }: Movement, duration: number, easing: typeof cubicOut): TransitionConfig {
  const still = isReduced();
  return {
    duration,
    easing,
    css: (progress, remaining) =>
      still
        ? `opacity: ${progress}`
        : `opacity: ${progress}; translate: ${x * remaining}px ${y * remaining}px; scale: ${1 - (1 - scale) * remaining}`,
  };
}

export function arrive(_: Element, movement: Movement = {}): TransitionConfig {
  return move(movement, 260, cubicOut);
}

export function leave(_: Element, movement: Movement = {}): TransitionConfig {
  return move(movement, 150, cubicIn);
}

export const glide: Attachment<HTMLElement> = (container) => {
  const marker = document.createElement("span");
  marker.className = "glider";
  marker.setAttribute("aria-hidden", "true");
  container.prepend(marker);
  let placed = false;

  const place = () => {
    const active = container.querySelector<HTMLElement>("[data-active='true']");
    marker.style.opacity = active ? "1" : "0";
    if (!active) {
      placed = false;
      return;
    }
    const box = active.getBoundingClientRect();
    const origin = container.getBoundingClientRect();
    marker.style.transitionDuration = placed ? "" : "0s";
    marker.style.width = `${box.width}px`;
    marker.style.height = `${box.height}px`;
    marker.style.translate = `${box.left - origin.left}px ${box.top - origin.top}px`;
    placed = true;
  };

  const mutations = new MutationObserver(place);
  mutations.observe(container, { subtree: true, childList: true, attributeFilter: ["data-active"] });
  const sizes = new ResizeObserver(() => {
    placed = false;
    place();
  });
  sizes.observe(container);
  place();

  return () => {
    mutations.disconnect();
    sizes.disconnect();
    marker.remove();
  };
};

export async function morph(source: HTMLElement | null, change: () => void): Promise<void> {
  if (!source || isReduced() || document.hidden || !document.startViewTransition) {
    change();
    return;
  }
  source.style.viewTransitionName = MORPH_NAME;
  const transition = document.startViewTransition(async () => {
    source.style.viewTransitionName = "";
    change();
    await tick();
    const target = document.querySelector<HTMLElement>("[data-morph]");
    if (target) target.style.viewTransitionName = MORPH_NAME;
  });
  await transition.finished.catch(() => undefined);
  const target = document.querySelector<HTMLElement>("[data-morph]");
  if (target) target.style.viewTransitionName = "";
}
