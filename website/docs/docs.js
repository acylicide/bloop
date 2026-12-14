(() => {
  const $ = (s, el = document) => el.querySelector(s);
  const $$ = (s, el = document) => [...el.querySelectorAll(s)];
  const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const pages = $$(".page");
  const byId = Object.fromEntries(pages.map(p => [p.id, p]));
  const side = $(".side-inner");
  const tocList = $(".toc-list");
  const tocMark = $(".toc-mark");
  const slug = s => s.toLowerCase().replace(/[’']/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
  const esc = s => s.replace(/[&<>]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[c]));
  const icon = {
    chev: '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m6 9 6 6 6-6"/></svg>',
    clip: '<svg class="clip" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6"><rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15V5a2 2 0 0 1 2-2h10"/></svg>',
    ok: '<svg class="ok" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m5 12 5 5L20 7"/></svg>',
  };

  /* ── Syntax highlighting (monochrome, like the main site) ── */
  const LUA_KW = new Set("and break do else elseif end false for function if in local nil not or repeat return then true until while".split(" "));
  function highlight(code, lang) {
    const out = [];
    if (lang === "lua") {
      const re = /(--[^\n]*)|("(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')|(\b\d+(?:\.\d+)?\b)|([A-Za-z_][\w]*)|([\s\S])/g;
      let m;
      while ((m = re.exec(code))) {
        if (m[1]) out.push(`<span class="c">${esc(m[1])}</span>`);
        else if (m[2]) out.push(`<span class="s">${esc(m[2])}</span>`);
        else if (m[3]) out.push(`<span class="n">${m[3]}</span>`);
        else if (m[4]) {
          const w = m[4], next = code.slice(re.lastIndex).match(/^\s*\(/);
          out.push(LUA_KW.has(w) ? `<span class="k">${w}</span>` : next ? `<span class="f">${w}</span>` : w);
        } else out.push(esc(m[5]));
      }
      return out.join("");
    }
    if (lang === "sh") {
      return code.split("\n").map(line => {
        if (/^\s*#/.test(line)) return `<span class="c">${esc(line)}</span>`;
        return esc(line).replace(/^(\s*)(\S+)/, '$1<span class="f">$2</span>')
          .replace(/(\s)(--?[\w-]+)/g, '$1<span class="k">$2</span>');
      }).join("\n");
    }
    return esc(code);
  }

  /* ── Code windows ── */
  function codeWindow(pres, label) {
    const win = document.createElement("div");
    win.className = "code-window";
    const tabs = pres.length > 1;
    win.innerHTML = `<div class="bar"><span class="dots"><i></i><i></i><i></i></span>${
      tabs ? `<div class="tabs" role="tablist"><span class="tab-pill"></span>${pres.map((p, i) => `<button class="tab${i ? "" : " on"}" role="tab">${p.dataset.tab}</button>`).join("")}</div>`
           : `<span class="label">${label || pres[0].dataset.title || pres[0].dataset.lang || ""}</span>`
    }<button class="copy" aria-label="Copy code">${icon.clip}${icon.ok}</button></div><div class="panes"></div>`;
    const panes = $(".panes", win);
    pres.forEach((p, i) => {
      p.innerHTML = highlight(p.textContent.replace(/^\n|\n\s*$/g, ""), p.dataset.lang);
      if (!i) p.classList.add("on");
      panes.append(p);
    });
    if (tabs) {
      const tabEls = $$(".tab", win), tp = $(".tab-pill", win);
      const place = t => { tp.style.width = t.offsetWidth + "px"; tp.style.transform = `translateX(${t.offsetLeft}px)`; };
      tabEls.forEach((t, i) => t.addEventListener("click", () => {
        tabEls.forEach(x => x.classList.toggle("on", x === t));
        pres.forEach((p, j) => p.classList.toggle("on", i === j));
        place(t);
      }));
      win._place = () => place($(".tab.on", win));
    }
    $(".copy", win).addEventListener("click", e => {
      const btn = e.currentTarget, pre = $("pre.on", win);
      navigator.clipboard?.writeText(pre.textContent).then(() => {
        btn.classList.add("done");
        setTimeout(() => btn.classList.remove("done"), 1400);
      });
    });
    return win;
  }
  $$(".code-tabs").forEach(g => g.replaceWith(codeWindow($$("pre", g), g.dataset.title)));
  $$(".page pre").forEach(p => { if (!p.closest(".code-window")) { const ph = document.createComment(""); p.replaceWith(ph); ph.replaceWith(codeWindow([p])); } });

  /* ── Headings: ids + copyable anchors ── */
  pages.forEach(page => {
    $$("h2, h3", page).forEach(h => {
      if (!h.id) h.id = page.id + "--" + slug(h.textContent);
      const a = document.createElement("a");
      a.className = "anchor"; a.href = `#/${page.id}/${h.id.split("--")[1]}`; a.textContent = "#";
      a.setAttribute("aria-label", "Link to this section");
      a.addEventListener("click", () => {
        navigator.clipboard?.writeText(location.href.split("#")[0] + a.getAttribute("href"));
        toast("Link copied");
      });
      h.append(a);
    });
  });

  /* ── Sidebar ── */
  const groups = [];
  pages.forEach(p => {
    let g = groups.find(g => g.name === p.dataset.group);
    if (!g) groups.push(g = { name: p.dataset.group, pages: [] });
    g.pages.push(p);
  });
  side.insertAdjacentHTML("beforeend", groups.map(g => `
    <div class="group">
      <button class="group-head">${g.name}${icon.chev}</button>
      <div class="group-body"><div>${g.pages.map(p => `<a href="#/${p.id}" data-page="${p.id}"><span class="branch"></span>${p.dataset.title}</a>`).join("")}</div></div>
    </div>`).join(""));
  const sideLinks = $$("a[data-page]", side);
  $$(".group-head", side).forEach(b => b.addEventListener("click", () => b.parentElement.classList.toggle("closed")));

  /* ── Pager ── */
  pages.forEach((p, i) => {
    const prev = pages[i - 1], next = pages[i + 1];
    p.insertAdjacentHTML("beforeend", `<nav class="pager">${
      prev ? `<a class="prev" href="#/${prev.id}"><small>← Previous</small><span>${prev.dataset.title}</span></a>` : ""}${
      next ? `<a class="next" href="#/${next.id}"><small>Next →</small><span>${next.dataset.title}</span></a>` : ""}</nav>
      <div class="page-foot"><span>MiniEngine 0.4.0</span><a href="https://github.com/acylicide/miniengine/blob/main/docs/guide.md">Edit the guide on GitHub</a></div>`);
    p.insertAdjacentHTML("afterbegin", `<div class="crumbs">Docs<i></i>${p.dataset.group}</div>`);
  });

  /* ── Reveal for content below the entrance stagger ── */
  const revealer = new IntersectionObserver(entries => entries.forEach(e => {
    if (e.isIntersecting) { e.target.classList.add("in"); revealer.unobserve(e.target); }
  }), { rootMargin: "0px 0px -8% 0px" });

  /* ── TOC + scroll spy ── */
  let heads = [];
  function buildToc(page) {
    heads = $$("h2, h3", page);
    tocList.innerHTML = `<span class="toc-mark"></span>` + heads.map(h =>
      `<a href="#/${page.id}/${h.id.split("--")[1]}" data-target="${h.id}" class="${h.tagName === "H3" ? "sub" : ""}">${h.firstChild.textContent}</a>`).join("");
    $(".toc").style.visibility = heads.length ? "visible" : "hidden";
    tocList.classList.remove("swap"); void tocList.offsetWidth; tocList.classList.add("swap");
    spy();
  }
  function spy() {
    const y = innerHeight * 0.3;
    let cur = null;
    for (const h of heads) { if (h.getBoundingClientRect().top < y) cur = h; else break; }
    const links = $$("a", tocList), mark = $(".toc-mark", tocList);
    links.forEach(a => a.classList.toggle("on", cur && a.dataset.target === cur.id));
    const on = $("a.on", tocList);
    if (on && mark) { mark.style.opacity = 1; mark.style.height = on.offsetHeight + "px"; mark.style.transform = `translateY(${on.offsetTop}px)`; }
    else if (mark) mark.style.opacity = 0;
  }

  /* ── Router ── */
  let current = null;
  function parse() {
    const [, id, sec] = (location.hash.match(/^#\/([^/]+)(?:\/(.+))?/) || []);
    return { id: byId[id] ? id : pages[0].id, sec };
  }
  function scrollToSection(id, sec, smooth) {
    const el = sec && document.getElementById(`${id}--${sec}`);
    if (el) el.scrollIntoView({ behavior: smooth && !reduced ? "smooth" : "auto" });
    else scrollTo({ top: 0, behavior: "auto" });
  }
  function show(id, sec) {
    const page = byId[id];
    document.body.classList.remove("drawer");
    if (current === page) { scrollToSection(id, sec, true); return; }
    const prev = current;
    current = page;
    sideLinks.forEach(a => a.classList.toggle("on", a.dataset.page === id));
    sideLinks.forEach(a => a.classList.remove("trail"));
    for (let a = $("a.on", side)?.previousElementSibling; a; a = a.previousElementSibling) a.classList.add("trail");
    const grp = $("a.on", side)?.closest(".group");
    if (grp?.classList.contains("closed")) grp.classList.remove("closed");
    const activeLink = $("a.on", side), sb = $(".side");
    if (activeLink) {
      const r = activeLink.getBoundingClientRect(), s = sb.getBoundingClientRect();
      if (r.top < s.top + 40 || r.bottom > s.bottom - 40) sb.scrollTo({ top: sb.scrollTop + r.top - s.top - s.height / 3, behavior: reduced ? "auto" : "smooth" });
    }
    document.title = `${page.dataset.title} · MiniEngine Docs`;
    const enter = () => {
      if (prev) prev.classList.remove("on", "leaving");
      page.classList.add("on");
      [...page.children].forEach((c, i) => {
        c.style.setProperty("--i", i);
        c.classList.remove("reveal", "in");
        if (i > 9 && !reduced) { c.classList.add("reveal"); revealer.observe(c); }
      });
      page.classList.remove("entering"); void page.offsetWidth; page.classList.add("entering");
      setTimeout(() => page.classList.remove("entering"), 1100);
      $$(".code-window", page).forEach(w => w._place?.());
      scrollToSection(id, sec, false);
      buildToc(page);
    };
    if (prev && !reduced) { prev.classList.add("leaving"); setTimeout(enter, 190); }
    else enter();
  }
  addEventListener("hashchange", () => { const r = parse(); show(r.id, r.sec); });

  /* ── Scroll effects ── */
  const nav = $(".nav"), bar = $(".progress");
  function onScroll() {
    nav.classList.toggle("scrolled", scrollY > 4);
    const max = document.documentElement.scrollHeight - innerHeight;
    bar.style.transform = `scaleX(${max > 0 ? Math.min(1, scrollY / max) : 0})`;
    spy();
  }
  addEventListener("scroll", onScroll, { passive: true });
  addEventListener("resize", () => { spy(); $$(".code-window").forEach(w => w._place?.()); });

  /* ── Card spotlight ── */
  document.addEventListener("pointermove", e => {
    const c = e.target.closest?.(".card");
    if (!c) return;
    const r = c.getBoundingClientRect();
    c.style.setProperty("--mx", e.clientX - r.left + "px");
    c.style.setProperty("--my", e.clientY - r.top + "px");
  });

  /* ── Drawer ── */
  $(".menu-btn").addEventListener("click", () => { document.body.classList.toggle("drawer"); });
  $(".scrim").addEventListener("click", () => document.body.classList.remove("drawer"));

  /* ── Toast ── */
  let tt;
  function toast(msg) {
    const t = $(".toast"); t.textContent = msg; t.classList.add("show");
    clearTimeout(tt); tt = setTimeout(() => t.classList.remove("show"), 1500);
  }

  /* ── Search ── */
  const index = [];
  pages.forEach(p => {
    index.push({ page: p, title: p.dataset.title, group: p.dataset.group, text: ($(".lede", p)?.textContent || ""), href: `#/${p.id}` });
    $$("h2, h3", p).forEach(h => {
      let text = "", n = h.nextElementSibling;
      while (n && !/^H[23]$/.test(n.tagName) && text.length < 600) { text += " " + n.textContent; n = n.nextElementSibling; }
      index.push({ page: p, title: h.firstChild.textContent, group: `${p.dataset.group} · ${p.dataset.title}`, text: text.replace(/\s+/g, " ").trim(), href: `#/${p.id}/${h.id.split("--")[1]}` });
    });
  });
  const search = $(".search"), input = $("input", search), results = $(".results", search);
  let sel = 0, hits = [];
  function mark(s, q) {
    if (!q) return esc(s);
    const i = s.toLowerCase().indexOf(q);
    return i < 0 ? esc(s) : esc(s.slice(0, i)) + "<mark>" + esc(s.slice(i, i + q.length)) + "</mark>" + esc(s.slice(i + q.length));
  }
  function snippet(t, q) {
    const i = t.toLowerCase().indexOf(q);
    if (i < 0) return t.slice(0, 110);
    const s = Math.max(0, i - 40);
    return (s ? "…" : "") + t.slice(s, s + 120);
  }
  function runSearch() {
    const q = input.value.trim().toLowerCase();
    hits = !q ? index.filter(r => r.href.split("/").length === 2)
      : index.map(r => {
          const t = r.title.toLowerCase(), b = r.text.toLowerCase();
          const score = (t.startsWith(q) ? 6 : t.includes(q) ? 4 : 0) + (b.includes(q) ? 1 : 0);
          return { r, score };
        }).filter(x => x.score).sort((a, b) => b.score - a.score).map(x => x.r);
    hits = hits.slice(0, 12);
    sel = 0;
    results.innerHTML = hits.length ? hits.map((r, i) =>
      `<a class="result${i ? "" : " on"}" href="${r.href}" style="--i:${i}"><small>${r.group}</small><span>${mark(r.title, q)}</span>${q && r.text ? `<p>${mark(snippet(r.text, q), q)}</p>` : ""}</a>`).join("")
      : `<div class="empty">No results for “${esc(input.value)}”</div>`;
  }
  function select(i) {
    const els = $$(".result", results);
    if (!els.length) return;
    sel = (i + els.length) % els.length;
    els.forEach((e, j) => e.classList.toggle("on", j === sel));
    els[sel].scrollIntoView({ block: "nearest" });
  }
  function openSearch() { search.classList.add("open"); input.value = ""; runSearch(); input.focus(); }
  function closeSearch() { search.classList.remove("open"); }
  $(".search-btn").addEventListener("click", openSearch);
  $(".search-veil").addEventListener("click", closeSearch);
  results.addEventListener("click", e => { if (e.target.closest(".result")) closeSearch(); });
  results.addEventListener("mousemove", e => { const r = e.target.closest(".result"); if (r) select($$(".result", results).indexOf(r)); });
  input.addEventListener("input", runSearch);
  input.addEventListener("keydown", e => {
    if (e.key === "ArrowDown") { e.preventDefault(); select(sel + 1); }
    else if (e.key === "ArrowUp") { e.preventDefault(); select(sel - 1); }
    else if (e.key === "Enter") { const r = $$(".result", results)[sel]; if (r) { location.hash = r.getAttribute("href"); closeSearch(); } }
  });
  addEventListener("keydown", e => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") { e.preventDefault(); search.classList.contains("open") ? closeSearch() : openSearch(); }
    else if (e.key === "/" && !/INPUT|TEXTAREA/.test(document.activeElement.tagName)) { e.preventDefault(); openSearch(); }
    else if (e.key === "Escape") { closeSearch(); document.body.classList.remove("drawer"); }
  });

  /* ── Boot ── */
  const r = parse();
  show(r.id, r.sec);
  onScroll();
  document.fonts?.ready.then(() => {$$(".code-window").forEach(w => w._place?.()); spy(); });
})();
