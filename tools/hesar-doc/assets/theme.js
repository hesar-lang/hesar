(function () {
  var key = "hesar-doc-theme";
  var params = new URLSearchParams(window.location.search);
  var fromUrl = params.get("theme");
  var saved = fromUrl || localStorage.getItem(key) || "minimal-dark";
  document.documentElement.setAttribute("data-theme", saved);
  if (fromUrl) localStorage.setItem(key, fromUrl);

  function syncLinks(theme) {
    if (window.location.protocol !== "file:") return;
    document.querySelectorAll("a[href]").forEach(function (a) {
      var href = a.getAttribute("href");
      if (!href || href.startsWith("#") || href.startsWith("http")) return;
      var parts = href.split("#");
      var base = parts[0].split("?")[0];
      a.setAttribute("href", base + "?theme=" + encodeURIComponent(theme) + (parts[1] ? "#" + parts[1] : ""));
    });
  }

  function updateBtn(theme) {
    var btn = document.getElementById("theme-toggle-btn");
    if (btn) btn.textContent = theme === "minimal-dark" ? "Switch to LaTeX Paper" : "Switch to Minimal Dark";
  }

  window.toggleHesarTheme = function () {
    var cur = document.documentElement.getAttribute("data-theme") || "minimal-dark";
    var next = cur === "minimal-dark" ? "latex" : "minimal-dark";
    document.documentElement.setAttribute("data-theme", next);
    localStorage.setItem(key, next);
    updateBtn(next);
    syncLinks(next);
  };

  document.addEventListener("DOMContentLoaded", function () {
    var cur = document.documentElement.getAttribute("data-theme") || "minimal-dark";
    updateBtn(cur);
    syncLinks(cur);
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
