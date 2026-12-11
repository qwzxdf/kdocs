// ページ一覧の説明文の中の青い用語（自動リンク）は、押してもページへ飛ばさない。
// 押すと、その行の下に用語の説明を出す（もう一度押すか、ほかを押すと消える）。
// 行のほかの場所（題名や空白）を押すと、これまでどおりそのページへ移動する。
(() => {
  function Setup() {
    document.querySelectorAll("ul.page-list").forEach((list) => {
      if (list.dataset.termNotes === "1") {
        return;
      }
      list.dataset.termNotes = "1";
      list.addEventListener("click", (event) => {
        const link = event.target.closest(".pl-desc a.autolink");
        const open = list.querySelector(".pl-note");
        if (!link) {
          if (open) {
            open.remove();
          }
          return;
        }
        event.preventDefault();
        event.stopPropagation();
        const abbr = link.querySelector("abbr[title]");
        const text = abbr ? abbr.getAttribute("title") : "";
        const desc = link.closest(".pl-desc");
        const same = open && open.previousElementSibling === desc && open.dataset.term === link.textContent;
        if (open) {
          open.remove();
        }
        if (same || !text) {
          return;
        }
        const note = document.createElement("div");
        note.className = "pl-note";
        note.dataset.term = link.textContent;
        note.textContent = link.textContent + "：" + text;
        desc.insertAdjacentElement("afterend", note);
      });
    });
  }

  if (typeof document$ !== "undefined") {
    document$.subscribe(Setup);
  } else {
    document.addEventListener("DOMContentLoaded", Setup);
  }
})();
