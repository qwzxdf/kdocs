(() => {
  function Render() {
    if (typeof renderMathInElement !== "function") return;
    renderMathInElement(document.querySelector(".md-content") || document.body, {
      delimiters: [
        { left: "\\[", right: "\\]", display: true },
        { left: "\\(", right: "\\)", display: false },
      ],
      throwOnError: false,
    });
  }
  if (typeof document$ !== "undefined") {
    document$.subscribe(Render);
  } else {
    document.addEventListener("DOMContentLoaded", Render);
  }
})();
