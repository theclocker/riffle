// Progressive enhancement only: the page works without this script.
(() => {
  // Phones, tablets and Macs get "send yourself the link" instead of a
  // Windows installer they can't run.
  const platform = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.userAgent;
  const windows = /win/i.test(platform) && !/phone|mobile/i.test(navigator.userAgent);
  if (!windows) document.documentElement.classList.add("not-windows");

  const copy = document.getElementById("copy-link");
  if (copy) {
    copy.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText("https://theclocker.github.io/riffle/");
        copy.textContent = "Link copied";
      } catch {
        copy.textContent = "theclocker.github.io/riffle";
      }
    });
  }

  // Keep the version line current between site updates.
  const line = document.getElementById("version");
  if (!line) return;
  fetch("https://api.github.com/repos/theclocker/riffle/releases/latest")
    .then((response) => (response.ok ? response.json() : null))
    .then((release) => {
      if (!release) return;
      const setup = (release.assets || []).find((asset) => asset.name === "Riffle-Setup.exe");
      const size = setup ? ` · ${Math.round(setup.size / 1048576)} MB` : "";
      const date = new Date(release.published_at).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric" });
      line.textContent = `Free · Version ${release.tag_name.replace(/^v/, "")} (${date})${size} · Windows 10 and 11 · no administrator password`;
    })
    .catch(() => {});
})();
