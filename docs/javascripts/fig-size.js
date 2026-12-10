(() => {
  // 静的な図（svg.fig）を、viewBox の幅どおり（1 単位 = 1px）の大きさで出す。
  // 幅の指定がないと、ページの幅いっぱいまで引き伸ばされて、文字が巨大になる。
  // 画面より広い図は、CSS の max-width: 100% で縮む。
  function Apply() {
    document.querySelectorAll(".md-typeset svg.fig").forEach((svg) => {
      if (svg.dataset.sized || svg.hasAttribute("width")) return;
      const vb = svg.viewBox && svg.viewBox.baseVal;
      if (!vb || !vb.width) return;
      svg.dataset.sized = "1";
      svg.style.width = vb.width + "px";
    });
  }
  if (typeof document$ !== "undefined") document$.subscribe(Apply);
  else document.addEventListener("DOMContentLoaded", Apply);
})();
