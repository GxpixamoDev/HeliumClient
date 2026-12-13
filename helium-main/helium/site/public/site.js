const root = document.documentElement;
root.classList.add("js");

const navLinks = document.querySelector(".nav-links");
const menu = document.querySelector(".menu-toggle");
const header = document.querySelector(".site-head");
const sections = [...navLinks.querySelectorAll("a")].map((link) => ({
  link,
  target: document.querySelector(link.hash),
}));

function setMenu(open) {
  navLinks.classList.toggle("open", open);
  menu.setAttribute("aria-expanded", String(open));
  menu.setAttribute(
    "aria-label",
    open ? "Close navigation" : "Open navigation",
  );
  menu.querySelector("use").setAttribute("href", open ? "#close" : "#menu");
}
menu.addEventListener("click", () =>
  setMenu(!navLinks.classList.contains("open")),
);
navLinks.addEventListener("click", (event) => {
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  const link = event.target.closest("a");
  if (link && navLinks.classList.contains("open")) {
    const target = document.querySelector(link.hash);
    target.tabIndex = -1;
    target.focus({ preventScroll: true });
    setMenu(false);
  }
});
header.addEventListener("focusout", (event) => {
  if (!navLinks.contains(event.relatedTarget) && event.relatedTarget !== menu)
    setMenu(false);
});
document.addEventListener("click", (event) => {
  if (!event.target.closest(".nav")) setMenu(false);
});
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && navLinks.classList.contains("open")) {
    setMenu(false);
    menu.focus();
  }
});
matchMedia("(max-width:650px)").addEventListener("change", () =>
  setMenu(false),
);

let navFrame = 0;
let markerOffset = 0;
let endOfPage = 0;
let currentSection;
function updateLocation() {
  navFrame = 0;
  const position = window.scrollY;
  const active =
    position >= endOfPage
      ? sections.at(-1)
      : (sections.findLast(
          (section) => section.top <= position + markerOffset,
        ) ?? sections[0]);
  if (active === currentSection) return;
  for (const section of sections) {
    if (section === active)
      section.link.setAttribute("aria-current", "location");
    else section.link.removeAttribute("aria-current");
  }
  currentSection = active;
}
function measureSections() {
  markerOffset = header.offsetHeight + 48;
  endOfPage = root.scrollHeight - window.innerHeight - 2;
  for (const section of sections) {
    section.top = section.target.getBoundingClientRect().top + window.scrollY;
  }
  updateLocation();
}
const pageSize = new ResizeObserver(measureSections);
pageSize.observe(header);
pageSize.observe(document.body);
for (const section of sections) pageSize.observe(section.target);
window.addEventListener("resize", measureSections);
window.addEventListener(
  "scroll",
  () => {
    if (!navFrame) navFrame = requestAnimationFrame(updateLocation);
  },
  { passive: true },
);

const dialog = document.querySelector("#download-dialog");
for (const trigger of document.querySelectorAll("[data-download]")) {
  trigger.addEventListener("click", (event) => {
    if (
      event.ctrlKey ||
      event.metaKey ||
      event.shiftKey ||
      event.altKey ||
      !dialog.showModal
    )
      return;
    event.preventDefault();
    setMenu(false);
    dialog.showModal();
  });
}
dialog
  .querySelector(".dialog-close")
  .addEventListener("click", () => dialog.close());
const installHelp = dialog.querySelector(".requirements");
const helpTitle = installHelp.querySelector("strong");
const helpBody = installHelp.querySelector("span");
const firstTitle = helpTitle.textContent;
const firstBody = helpBody.textContent;
dialog.addEventListener("click", (event) => {
  if (event.target === dialog) dialog.close();
  const installer = event.target.closest("[data-instruction]");
  if (
    !installer ||
    event.metaKey ||
    event.ctrlKey ||
    event.shiftKey ||
    event.altKey
  )
    return;
  helpTitle.textContent =
    installer.querySelector("strong").textContent + " setup";
  helpBody.textContent = installer.dataset.instruction;
});
dialog.addEventListener("close", () => {
  helpTitle.textContent = firstTitle;
  helpBody.textContent = firstBody;
});

const motion = document.querySelector(".motion-toggle");
const systemMotion = matchMedia("(prefers-reduced-motion: reduce)");
let preference;
try {
  preference = localStorage.getItem("helium-motion");
} catch {
  /* Storage can be disabled. */
}
let animationsEnabled;
function applyMotion() {
  animationsEnabled = preference ? preference === "on" : !systemMotion.matches;
  root.classList.toggle("motion-off", !animationsEnabled);
  root.classList.toggle("motion-on", animationsEnabled);
  const label = animationsEnabled
    ? "Pause site animations"
    : "Play site animations";
  motion.setAttribute("aria-label", label);
  motion.title = label;
  motion
    .querySelector("use")
    .setAttribute("href", animationsEnabled ? "#pause" : "#play");
}
applyMotion();
systemMotion.addEventListener("change", applyMotion);
motion.addEventListener("click", () => {
  preference = animationsEnabled ? "off" : "on";
  try {
    localStorage.setItem("helium-motion", preference);
  } catch {
    /* Apply for this visit. */
  }
  applyMotion();
});

const hero = document.querySelector(".hero");
const mark = hero.querySelector(".hero-mark");
const finePointer = matchMedia("(hover:hover) and (pointer:fine)");
hero.addEventListener("pointermove", (event) => {
  if (!animationsEnabled || !finePointer.matches) return;
  const bounds = hero.getBoundingClientRect();
  mark.style.setProperty(
    "--mx",
    ((event.clientX - bounds.left) / bounds.width - 0.5) * -7 + "px",
  );
  mark.style.setProperty(
    "--my",
    ((event.clientY - bounds.top) / bounds.height - 0.5) * -5 + "px",
  );
});
hero.addEventListener("pointerleave", () => {
  mark.style.removeProperty("--mx");
  mark.style.removeProperty("--my");
});
function fillBars(container, heights) {
  heights.forEach((height, index) => {
    const bar = document.createElement("i");
    bar.style.height = height + "%";
    bar.style.animationDelay = -(index * 0.31) + "s";
    container.append(bar);
  });
}
fillBars(
  document.querySelector(".bars"),
  [
    16, 21, 20, 29, 28, 37, 35, 44, 49, 43, 56, 53, 65, 62, 70, 78, 75, 86, 92,
    100,
  ],
);
fillBars(
  document.querySelector(".wave"),
  [13, 24, 42, 30, 45, 70, 50, 29, 57, 91, 72, 42, 28, 49, 66, 42, 25, 18, 12],
);
const track = document.querySelector(".feature-track");
const prev = document.querySelector("#features-prev");
const next = document.querySelector("#features-next");
const featurePosition = document.querySelector("#feature-position");
function syncFeatureControls() {
  const cards = track.querySelectorAll(".feature-card");
  const stride = cards[1].offsetLeft - cards[0].offsetLeft;
  const end = track.scrollWidth - track.clientWidth;
  prev.setAttribute("aria-disabled", String(track.scrollLeft < 2));
  next.setAttribute("aria-disabled", String(track.scrollLeft >= end - 2));
  const first = Math.min(
    cards.length,
    1 + Math.round(track.scrollLeft / stride),
  );
  const last = Math.min(
    cards.length,
    first + Math.max(1, Math.round(track.clientWidth / stride)) - 1,
  );
  const position =
    (first === last ? first : first + "–" + last) + " of " + cards.length;
  if (featurePosition.textContent !== position)
    featurePosition.textContent = position;
}
function moveFeatures(direction) {
  if ((direction < 0 ? prev : next).getAttribute("aria-disabled") === "true")
    return;
  const cards = track.querySelectorAll(".feature-card");
  const distance = cards[1].offsetLeft - cards[0].offsetLeft;
  track.scrollBy({
    left: direction * distance,
    behavior: animationsEnabled ? "smooth" : "instant",
  });
  if (!animationsEnabled) syncFeatureControls();
}
prev.addEventListener("click", () => moveFeatures(-1));
next.addEventListener("click", () => moveFeatures(1));
track.addEventListener("keydown", (event) => {
  if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
    event.preventDefault();
    moveFeatures(event.key === "ArrowRight" ? 1 : -1);
  }
});
track.addEventListener("scroll", syncFeatureControls, { passive: true });
new ResizeObserver(syncFeatureControls).observe(track);
syncFeatureControls();

const thumbnails = [...document.querySelectorAll(".thumbnails a")];
const galleryImage = document.querySelector("#gallery-image");
const galleryStage = document.querySelector(".gallery-stage");
const sceneName = document.querySelector("#scene-name");
const originalScreenshot = document.querySelector(".full-image");
const galleryStatus = document.querySelector("#gallery-status");
let sceneIndex = 0;
function showScene(index) {
  sceneIndex = (index + thumbnails.length) % thumbnails.length;
  const selected = thumbnails[sceneIndex];
  galleryImage.srcset =
    selected.dataset.preview + " 800w, " + selected.href + " 1600w";
  galleryImage.src = selected.href;
  originalScreenshot.href = selected.href;
  galleryImage.alt = selected.dataset.description;
  sceneName.textContent = selected.textContent.trim();
  document.querySelector(".gallery-count").textContent =
    String(sceneIndex + 1).padStart(2, "0") +
    " / " +
    String(thumbnails.length).padStart(2, "0");
  galleryStatus.textContent =
    sceneName.textContent +
    ", screenshot " +
    (sceneIndex + 1) +
    " of " +
    thumbnails.length;
  for (const thumb of thumbnails) {
    if (thumb === selected) thumb.setAttribute("aria-current", "true");
    else thumb.removeAttribute("aria-current");
  }
  galleryStage.classList.remove("is-changing");
  requestAnimationFrame(() =>
    requestAnimationFrame(() => galleryStage.classList.add("is-changing")),
  );
}
for (const [index, thumb] of thumbnails.entries()) {
  thumb.addEventListener("click", (event) => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey)
      return;
    event.preventDefault();
    showScene(index);
  });
}
document
  .querySelector("#gallery-prev")
  .addEventListener("click", () => showScene(sceneIndex - 1));
document
  .querySelector("#gallery-next")
  .addEventListener("click", () => showScene(sceneIndex + 1));
document
  .querySelector(".gallery-preview")
  .addEventListener("keydown", (event) => {
    if (event.key !== "ArrowRight" && event.key !== "ArrowLeft") return;
    event.preventDefault();
    showScene(sceneIndex + (event.key === "ArrowRight" ? 1 : -1));
    if (event.target.closest(".thumbnails")) thumbnails[sceneIndex].focus();
  });

const reveal = new IntersectionObserver(
  (entries) => {
    for (const entry of entries) {
      if (!entry.isIntersecting) continue;
      entry.target.classList.add("revealed");
      reveal.unobserve(entry.target);
    }
  },
  { threshold: 0.1 },
);
document
  .querySelectorAll(
    ".section-head, .gallery, .faq > div, .download-strip .wrap",
  )
  .forEach((element) => reveal.observe(element));
