// Sticky nav border
const nav = document.getElementById("nav");
const onScroll = () => nav.classList.toggle("scrolled", scrollY > 8);
addEventListener("scroll", onScroll, { passive: true });
onScroll();

// Windows with buttons that swap the picture (tabs, Edit/Play)
const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
document.querySelectorAll("[data-tabs], [data-flip]").forEach((win) => {
  const buttons = [...win.querySelectorAll("[data-show]")];
  const images = [...win.querySelectorAll(".stage img")];
  const label = win.querySelector("[data-file-label]");
  let current = 0;
  let timer = null;

  const show = (i) => {
    current = i;
    buttons.forEach((b, j) => b.classList.toggle("on", j === i));
    images.forEach((img, j) => img.classList.toggle("on", j === i));
    if (label && buttons[i].dataset.file) label.textContent = buttons[i].dataset.file;
  };
  buttons.forEach((b, i) => b.addEventListener("click", () => { stop(); show(i); }));

  // Gently cycle while on screen until someone clicks
  const stop = () => { clearInterval(timer); timer = null; win.dataset.touched = "1"; };
  if (reduced) return;
  new IntersectionObserver(([e]) => {
    if (win.dataset.touched) return;
    if (e.isIntersecting && !timer) {
      timer = setInterval(() => show((current + 1) % images.length), win.matches("[data-tabs]") ? 4200 : 2600);
    } else if (!e.isIntersecting) {
      clearInterval(timer); timer = null;
    }
  }, { threshold: 0.5 }).observe(win);
});

// Day / night slider
document.querySelectorAll("[data-compare]").forEach((win) => {
  const input = win.querySelector("input");
  const set = (v) => { win.style.setProperty("--pos", v + "%"); input.value = v; };
  input.addEventListener("input", () => { win.dataset.touched = "1"; set(input.value); });
  if (reduced) return;
  // A little hint sweep the first time it scrolls into view
  const io = new IntersectionObserver(([e]) => {
    if (!e.isIntersecting) return;
    io.disconnect();
    const start = performance.now();
    const tick = (t) => {
      if (win.dataset.touched) return;
      const p = Math.min((t - start) / 1800, 1);
      set(50 + Math.sin(p * Math.PI * 2) * 22 * (1 - p));
      if (p < 1) requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }, { threshold: 0.6 });
  io.observe(win);
});

// Sky picker: swap the right-hand sky, cycle gently until someone touches it
document.querySelectorAll("[data-sky]").forEach((win) => {
  const buttons = [...win.querySelectorAll("[data-show]")];
  const skies = [...win.querySelectorAll(".stage img.after")];
  const tag = win.querySelector("[data-tag]");
  const setting = win.querySelector("[data-set-label]");
  const note = win.parentElement.querySelector("[data-sky-note]");
  let current = 0;
  let timer = null;

  const show = (i) => {
    current = i;
    buttons.forEach((b, j) => b.classList.toggle("on", j === i));
    skies.forEach((img, j) => img.classList.toggle("on", j === i));
    tag.textContent = buttons[i].textContent;
    setting.textContent = buttons[i].dataset.set;
    if (note) note.textContent = buttons[i].dataset.note;
  };
  const stop = () => { clearInterval(timer); timer = null; win.dataset.touched = "1"; };
  buttons.forEach((b, i) => b.addEventListener("click", () => { stop(); show(i); }));
  win.querySelector("input").addEventListener("input", stop);

  if (reduced) return;
  new IntersectionObserver(([e]) => {
    if (win.dataset.touched) return;
    if (e.isIntersecting && !timer) {
      timer = setInterval(() => show((current + 1) % skies.length), 3600);
    } else if (!e.isIntersecting) {
      clearInterval(timer); timer = null;
    }
  }, { threshold: 0.5 }).observe(win);
});

// Traveler: turn around on hover, slowly on its own otherwise
document.querySelectorAll("[data-cycle]").forEach((frame) => {
  const imgs = [...frame.querySelectorAll("img")];
  let i = 0;
  const next = () => { imgs[i].classList.remove("on"); i = (i + 1) % imgs.length; imgs[i].classList.add("on"); };
  let slow = reduced ? null : setInterval(next, 2400);
  let fast = null;
  frame.closest(".card").addEventListener("mouseenter", () => { clearInterval(slow); fast = setInterval(next, 650); next(); });
  frame.closest(".card").addEventListener("mouseleave", () => { clearInterval(fast); if (!reduced) slow = setInterval(next, 2400); });
});

// Share card: click to "copy" a level code
document.querySelectorAll(".share").forEach((card) => {
  card.closest(".card").addEventListener("click", () => {
    card.classList.add("copied");
    setTimeout(() => card.classList.remove("copied"), 1400);
  });
  card.closest(".card").style.cursor = "pointer";
});

// Fade sections in as they arrive
if (!reduced) {
  const targets = document.querySelectorAll(".split, .window, .card, .solo, .specs li, .cta .wrap > *");
  const io = new IntersectionObserver((entries) => {
    entries.forEach((e) => { if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); } });
  }, { threshold: 0.12 });
  targets.forEach((t) => {
    if (t.closest(".hero")) return;
    t.classList.add("reveal");
    io.observe(t);
  });
}
