// Points the download buttons at the latest release's files and highlights the
// visitor's system. Without JavaScript, or if GitHub can't be reached, every
// button still opens the latest release page.
(function () {
  "use strict";

  var REPO = "nickmorell/bifrost";

  function detectOs() {
    var p = (navigator.userAgentData && navigator.userAgentData.platform) ||
      navigator.platform || navigator.userAgent || "";
    p = p.toLowerCase();
    if (p.indexOf("win") !== -1) return "windows";
    if (p.indexOf("mac") !== -1) return "mac";
    if (p.indexOf("linux") !== -1 && p.indexOf("android") === -1) return "linux";
    return null;
  }

  var buttons = Array.prototype.slice.call(document.querySelectorAll(".dl"));
  var os = detectOs();
  var labels = { windows: "Windows", mac: "macOS", linux: "Linux" };

  if (os) {
    buttons.forEach(function (b) {
      if (b.getAttribute("data-os") === os) b.classList.add("mine");
    });
    var hero = document.getElementById("hero-download");
    if (hero) hero.textContent = "Download for " + labels[os];
  }

  if (!window.fetch) return;
  fetch("https://api.github.com/repos/" + REPO + "/releases/latest", {
    headers: { Accept: "application/vnd.github+json" },
    credentials: "omit",
    referrerPolicy: "no-referrer"
  })
    .then(function (r) { return r.ok ? r.json() : null; })
    .then(function (release) {
      if (!release || !release.assets) return;
      buttons.forEach(function (b) {
        var suffix = "-" + b.getAttribute("data-asset");
        var asset = release.assets.filter(function (a) {
          return a.name.slice(-suffix.length) === suffix;
        })[0];
        if (asset) {
          b.href = asset.browser_download_url;
          var mb = Math.round(asset.size / 1048576);
          var detail = b.querySelector(".dl-detail");
          if (detail && mb > 0) detail.textContent += " · " + mb + " MB";
        }
      });
      var v = document.getElementById("dl-version");
      if (v && release.tag_name) {
        v.textContent = "BiFrost " + release.tag_name + ", straight from GitHub.";
      }
    })
    .catch(function () { /* keep the release-page links */ });
})();
