(function () {
  var themeKey = "hesar-doc-theme";
  var sideKey = "hesar-doc-sidebar";
  var wrapKey = "hesar-doc-wrap";
  var sizeKey = "hesar-doc-size";
  var labels = { "minimal-dark": "Minimal Dark", "latex": "LaTeX Paper" };

  var params = new URLSearchParams(window.location.search);
  var urlTheme = params.get("theme");
  var theme = urlTheme || localStorage.getItem(themeKey) || "minimal-dark";
  document.documentElement.setAttribute("data-theme", theme);
  document.documentElement.setAttribute("data-sidebar", localStorage.getItem(sideKey) || "open");
  document.documentElement.setAttribute("data-wrap", localStorage.getItem(wrapKey) || "off");
  if (localStorage.getItem(sizeKey)) {
    document.documentElement.style.setProperty("--code-size", localStorage.getItem(sizeKey));
  }
  if (urlTheme) localStorage.setItem(themeKey, urlTheme);

  function syncLinks(t) {
    if (window.location.protocol !== "file:") return;
    document.querySelectorAll("a[href]").forEach(function (a) {
      var href = a.getAttribute("href");
      if (!href || href.startsWith("#") || href.startsWith("http")) return;
      var parts = href.split("#");
      var base = parts[0].split("?")[0];
      a.setAttribute("href", base + "?theme=" + encodeURIComponent(t) + (parts[1] ? "#" + parts[1] : ""));
    });
  }

  function updateSideBtn(state) {
    var sb = document.getElementById("sidebar-toggle-btn");
    if (sb) sb.textContent = state === "open" ? "«" : "»";
  }

  window.setHesarTheme = function (next) {
    document.documentElement.setAttribute("data-theme", next);
    localStorage.setItem(themeKey, next);
    var lbl = document.getElementById("theme-label-full");
    if (lbl) lbl.textContent = "Theme: " + (labels[next] || next) + " ▴";
    var menu = document.getElementById("theme-menu");
    if (menu) menu.classList.remove("open");
    syncLinks(next);
  };

  window.toggleThemeMenu = function (e) {
    e.stopPropagation();
    var menu = document.getElementById("theme-menu");
    if (menu) menu.classList.toggle("open");
  };

  window.toggleSidebar = function () {
    var cur = document.documentElement.getAttribute("data-sidebar") || "open";
    var next = cur === "open" ? "closed" : "open";
    document.documentElement.setAttribute("data-sidebar", next);
    localStorage.setItem(sideKey, next);
    updateSideBtn(next);
  };

  window.toggleSettingsModal = function (open) {
    var el = document.getElementById("settings-modal");
    if (el) el.classList.toggle("open", open);
  };

  window.setCodeWrap = function (on) {
    var v = on ? "on" : "off";
    document.documentElement.setAttribute("data-wrap", v);
    localStorage.setItem(wrapKey, v);
  };

  window.setCodeSize = function (sz) {
    document.documentElement.style.setProperty("--code-size", sz);
    localStorage.setItem(sizeKey, sz);
  };

  document.addEventListener("click", function () {
    var menu = document.getElementById("theme-menu");
    if (menu) menu.classList.remove("open");
  });

  document.addEventListener("DOMContentLoaded", function () {
    window.setHesarTheme(theme);
    updateSideBtn(document.documentElement.getAttribute("data-sidebar") || "open");
    var wrapBox = document.getElementById("opt-wrap");
    if (wrapBox) wrapBox.checked = (localStorage.getItem(wrapKey) || "off") === "on";
    var sizeSel = document.getElementById("opt-size");
    if (sizeSel) sizeSel.value = localStorage.getItem(sizeKey) || "0.88rem";
    var input = document.getElementById("symbol-search");
    if (input) {
      input.addEventListener("input", function () {
        var q = input.value.toLowerCase();
        document.querySelectorAll("[data-search-item]").forEach(function (el) {
          el.style.display = el.getAttribute("data-search-item").toLowerCase().includes(q) ? "" : "none";
        });
      });
    }
  });
})();
