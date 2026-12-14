(() => {
  // Only the public project token belongs in browser code.
  const token = "phc_wcBucCNhoakvZFVE43HrJrVYWiXLmPNfXde2TkASUS8k";
  const host = "https://us.i.posthog.com";
  if (!token || !host || location.protocol === "file:" ||
      navigator.doNotTrack === "1" || navigator.globalPrivacyControl) return;

  // Queue early interactions using the PostHog browser snippet's queue format.
  const queue = window.posthog = [];
  queue.people = [];
  queue.capture = (...args) => queue.push(["capture", ...args]);
  queue._i = [[token, {
    api_host: host,
    defaults: "2026-08-30",
    capture_pageview: true,
    autocapture: false,
    disable_session_recording: true,
    disable_surveys: true,
    person_profiles: "never",
    persistence: "memory",
    mask_all_text: true,
    mask_all_element_attributes: true,
  }, "posthog"]];
  queue.__SV = 1;
  const sdk = document.createElement("script");
  sdk.async = true;
  sdk.src = host.replace(".i.posthog.com", "-assets.i.posthog.com") + "/static/array.js";
  sdk.onerror = () => { if (window.posthog === queue) delete window.posthog; };
  document.head.appendChild(sdk);

  document.addEventListener("click", (event) => {
    const link = event.target.closest('a[href^="https://github.com/"], a[href^="/docs"]');
    if (link) {
      const event_name = link.matches(".download") ? "download_clicked"
        : link.matches(".gh") ? "github_clicked" : "guide_clicked";
      window.posthog?.capture(event_name, {
        placement: link.closest("nav") ? "navigation" : "content",
      });
    }
    const level = event.target.closest("[data-tabs] [data-file]");
    if (level) window.posthog?.capture("level_selected", { level: level.textContent.trim() });
  });
})();
