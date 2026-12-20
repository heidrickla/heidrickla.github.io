"use strict";

// All navigation and project links remain available when scripting is disabled.
const theme = document.querySelector("#theme-toggle");
function themeName() {
  const dark = document.documentElement.dataset.theme === "dark";
  theme.setAttribute("aria-label", dark ? "Switch to light theme" : "Switch to dark theme");
  theme.title = theme.getAttribute("aria-label");
}
themeName();
theme.hidden = false;
theme.addEventListener("click", () => {
  const root = document.documentElement;
  root.dataset.theme = root.dataset.theme === "dark" ? "light" : "dark";
  try { localStorage.setItem("theme", root.dataset.theme); } catch { /* Private browsing. */ }
  themeName();
});

const menu = document.querySelector(".menu");
const header = document.querySelector(".mast");
const nav = document.querySelector("#sections");
const links = [...nav.querySelectorAll("a")];
const sections = links.map(link => document.querySelector(link.hash));
function closeMenu() {
  menu.setAttribute("aria-expanded", "false");
}
menu.hidden = links.length === 0;
menu.addEventListener("click", () => {
  menu.setAttribute("aria-expanded", menu.getAttribute("aria-expanded") !== "true");
});
document.addEventListener("keydown", event => {
  if (event.key === "Escape" && menu.getAttribute("aria-expanded") === "true") {
    closeMenu();
    menu.focus();
  }
});
document.addEventListener("click", event => {
  if (!menu.contains(event.target)) closeMenu();
});
header.addEventListener("focusout", event => {
  if (!header.contains(event.relatedTarget)) closeMenu();
});
matchMedia("(max-width: 60rem)").addEventListener("change", closeMenu);

function highlightSection() {
  const top = header.offsetHeight + 100;
  const active = sections.find(section => !section.hidden && section.getBoundingClientRect().bottom > top);
  for (const [i, link] of links.entries()) {
    const on = active === sections[i];
    if (link.hasAttribute("aria-current") !== on) {
      if (on) link.setAttribute("aria-current", "location");
      else link.removeAttribute("aria-current");
    }
  }
}
window.addEventListener("scroll", highlightSection, { passive: true });
window.addEventListener("resize", highlightSection);
highlightSection();

function enableSearch(search) {
  const input = search.querySelector("input");
  const clear = search.querySelector("button");
  const results = document.querySelector(".results");
  const groups = [...document.querySelectorAll(".directory section")];
  const normalize = text => text.toLowerCase().replace(/[-_]/g, " ").trim();
  const projects = [...document.querySelectorAll(".project")].map(link => ({
    row: link.parentElement,
    words: normalize([link.dataset.repo, ...Array.from(link.querySelectorAll("h3,p,.tags span"), x => x.textContent),
      link.closest("section").querySelector("h2").textContent].join(" "))
  }));
  function filter() {
    const query = normalize(input.value);
    const terms = query.split(/\s+/);
    let count = 0;
    for (const {row, words} of projects) {
      row.hidden = !terms.every(term => words.includes(term));
      if (!row.hidden) count++;
    }
    for (const section of groups) {
      section.hidden = !section.querySelector("li:not([hidden])");
    }
    clear.hidden = !input.value;
    results.textContent = !query ? "" : count
      ? count + (count === 1 ? " project found" : " projects found")
      : "No matching projects. Try a different name or clear the search.";
    highlightSection();
  }
  function reset() {
    input.value = "";
    filter();
  }
  search.hidden = false;
  input.addEventListener("input", () => {
    filter();
    const height = window.visualViewport?.height ?? window.innerHeight;
    if (input.value && search.getBoundingClientRect().bottom > height * .5) {
      search.scrollIntoView({ block: "start" });
    }
  });
  input.addEventListener("keydown", event => {
    if (event.key === "Escape" && !event.isComposing) reset();
  });
  clear.addEventListener("click", () => { reset(); input.focus(); });
  document.addEventListener("keydown", event => {
    if (event.key !== "/" || event.altKey || event.ctrlKey || event.metaKey ||
        event.target.matches("input, textarea, select, [contenteditable]")) return;
    event.preventDefault();
    closeMenu();
    input.focus({ preventScroll: true });
    input.scrollIntoView({ block: "start" });
  });
  nav.addEventListener("click", () => {
    if (input.value) reset();
  });
  window.addEventListener("pageshow", filter);
}

const search = document.querySelector("search");
if (search) enableSearch(search);

function enableCarousel(root) {
  const track = root.querySelector(".track");
  const slides = [...track.children];
  const controls = root.querySelector(".controls");
  const markers = [...controls.querySelectorAll("[data-dot]")];
  const pause = controls.querySelector("[data-pause]");
  const picker = controls.querySelector("select");
  const reduce = matchMedia("(prefers-reduced-motion: reduce)");
  let current = 0;
  let paused = reduce.matches;
  let requested = false;
  let timer;
  let settle;
  function mark(index, announce) {
    current = index;
    const focused = track.contains(document.activeElement);
    slides.forEach((slide, i) => {
      slide.inert = i !== current;
      markers[i].tabIndex = i === current ? 0 : -1;
      if (i === current) markers[i].setAttribute("aria-current", "true");
      else markers[i].removeAttribute("aria-current");
    });
    picker.selectedIndex = index;
    controls.style.setProperty("--progress", ((current + 1) / slides.length * 100) + "%");
    controls.querySelector(".current").textContent = String(current + 1).padStart(2, "0");
    if (focused) slides[current].querySelector("a").focus({ preventScroll: true });
    if (announce && !focused) {
      controls.querySelector("[role=status]").textContent =
        slides[current].getAttribute("aria-label") + ". " + slides[current].querySelector("h2").textContent;
    }
  }
  function schedule() {
    clearTimeout(timer);
    const held = root.matches(":focus-within") ||
      (matchMedia("(hover: hover)").matches && root.matches(":hover"));
    if (!paused && !document.hidden && (requested || !held)) {
      timer = setTimeout(() => go(current + 1, false), 6000);
    }
  }
  function go(index, announce = true) {
    const next = (index + slides.length) % slides.length;
    const adjacent = Math.abs(next - current) === 1;
    mark(next, announce);
    track.scrollTo({
      left: next * track.clientWidth,
      behavior: adjacent && !reduce.matches ? "smooth" : "instant"
    });
    schedule();
  }
  function syncScroll() {
    const index = Math.round(track.scrollLeft / track.clientWidth);
    if (slides[index] && index !== current) mark(index, true);
    schedule();
  }
  function playback() {
    pause.setAttribute("aria-label", paused ? "Play slideshow" : "Pause slideshow");
    pause.title = pause.getAttribute("aria-label");
    pause.classList.toggle("paused", paused);
    schedule();
  }
  // Explicit Play wins over hover and focus on the button that received it.
  pause.addEventListener("click", () => {
    paused = !paused;
    requested = !paused;
    playback();
  });
  picker.addEventListener("change", () => go(picker.selectedIndex));
  reduce.addEventListener("change", () => { if (reduce.matches) { paused = true; playback(); } });
  controls.querySelector("[data-prev]").addEventListener("click", () => go(current - 1));
  controls.querySelector("[data-next]").addEventListener("click", () => go(current + 1));
  markers.forEach((button, i) => button.addEventListener("click", () => go(i)));
  root.addEventListener("keydown", event => {
    if (event.target === picker) return;
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    go(current + (event.key === "ArrowLeft" ? -1 : 1));
    if (markers.includes(event.target)) markers[current].focus({ preventScroll: true });
  });
  track.addEventListener("scroll", () => {
    clearTimeout(timer);
    clearTimeout(settle);
    settle = setTimeout(syncScroll, 140);
  }, { passive: true });
  for (const type of ["pointerenter", "pointerleave", "focusin", "focusout"]) {
    root.addEventListener(type, event => {
      if (type === "pointerenter" || (type === "focusin" && event.target !== pause)) requested = false;
      requestAnimationFrame(schedule);
    });
  }
  root.addEventListener("pointerover", event => {
    if (requested && !pause.contains(event.target)) {
      requested = false;
      schedule();
    }
  });
  document.addEventListener("visibilitychange", schedule);
  controls.hidden = false;
  mark(0, false);
  playback();
}

const showcase = document.querySelector(".showcase");
if (showcase?.querySelector(".controls")) enableCarousel(showcase);
