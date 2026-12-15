// K-Translation ページ翻訳（shared.js の後に注入される）
(() => {
  if (window.__ktContent) return; // 二重注入防止
  window.__ktContent = true;
  const KT = window.KT;

  let seenText = new WeakSet();      // 処理済みテキストノード
  let seenAttr = new WeakMap();      // 要素 -> 処理済み属性名
  let applied = [];                  // 元に戻す関数の一覧
  let state = { active: false, lang: '', mode: 'replace' };
  let running = false, rerun = false;
  let observer = null, obsTimer = null, badge = null, titleDone = false;

  const style = document.createElement('style');
  style.dataset.kt = '1';
  style.textContent = '.kt-bi{opacity:.72;font-size:.92em}';
  document.documentElement.appendChild(style);

  chrome.runtime.onMessage.addListener((msg, sender, send) => {
    if (msg.type === 'ct-translate') {
      start(msg.lang, msg.mode)
        .then((count) => send({ ok: true, count }))
        .catch((e) => { showBadge('エラー: ' + e.message, 8000); send({ ok: false, error: e.message }); });
      return true;
    }
    if (msg.type === 'ct-restore') {
      stop();
      showBadge('元に戻しました', 1800);
      send({ ok: true });
    }
    if (msg.type === 'ct-status') send({ translated: state.active, lang: state.lang, mode: state.mode });
  });

  async function start(lang, mode) {
    if (state.active && (state.lang !== lang || state.mode !== mode)) restoreAll(); // 言語・表示変更 → キャッシュで即再翻訳
    state = { active: true, lang, mode };
    startObserver();
    const count = await runPass();
    if (count === 0) showBadge('翻訳する文章が見つかりません（翻訳済み・コード・翻訳先と同じ言語のみ）', 4000);
    return count < 0 ? null : count; // null＝別の翻訳が実行中
  }

  function stop() {
    state.active = false;
    if (observer) { observer.disconnect(); observer = null; }
    restoreAll();
  }

  function restoreAll() {
    for (const fn of applied.reverse()) { try { fn(); } catch { /* 要素が消えている等 */ } }
    applied = [];
    seenText = new WeakSet();
    seenAttr = new WeakMap();
    titleDone = false;
  }

  // ---------- 翻訳対象の収集（コード・非表示・翻訳済みを除外） ----------
  function collect(lang) {
    const targets = [];
    const verdict = new Map();
    const skipEl = (el) => {
      let v = verdict.get(el);
      if (v === undefined) {
        v = KT.SKIP_TAGS.has(el.tagName.toUpperCase()) ||
            el.closest(KT.CODE_SELECTOR) !== null ||
            (!!el.checkVisibility && !el.checkVisibility());
        verdict.set(el, v);
      }
      return v;
    };

    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) {
      const n = walker.currentNode;
      if (seenText.has(n)) continue;
      const p = n.parentElement;
      if (!p || skipEl(p)) continue;
      const text = KT.norm(n.nodeValue);
      if (!KT.needsTranslation(text, lang)) { seenText.add(n); continue; }
      targets.push({ kind: 'text', node: n, el: p, text });
    }

    for (const attr of ['placeholder', 'title']) {
      for (const el of document.body.querySelectorAll(`[${attr}]`)) {
        const done = seenAttr.get(el);
        if (done && done.has(attr)) continue;
        if (el.closest(KT.CODE_SELECTOR)) continue;
        const text = KT.norm(el.getAttribute(attr));
        if (KT.needsTranslation(text, lang)) targets.push({ kind: 'attr', el, attr, text });
        else markAttr(el, attr);
      }
    }
    if (!titleDone && KT.needsTranslation(document.title, lang)) {
      targets.push({ kind: 'title', text: KT.norm(document.title) });
    }

    // 画面付近を先に翻訳（体感速度）
    const vh = window.innerHeight * 1.5;
    for (const t of targets) {
      if (!t.el) { t.rank = 0; continue; }
      const r = t.el.getBoundingClientRect();
      t.rank = r.bottom > -vh && r.top < vh ? 0 : 1;
    }
    targets.sort((a, b) => a.rank - b.rank);
    return targets;
  }

  function markAttr(el, attr) {
    let s = seenAttr.get(el);
    if (!s) { s = new Set(); seenAttr.set(el, s); }
    s.add(attr);
  }

  // ---------- 適用 ----------
  function apply(t, tr, mode) {
    if (!tr) return;
    if (t.kind === 'text') {
      const n = t.node;
      if (!n.isConnected || seenText.has(n)) return;
      seenText.add(n);
      const orig = n.nodeValue;
      if (KT.norm(tr) === KT.norm(orig)) return;
      if (mode === 'bilingual') {
        const span = document.createElement('span');
        span.className = 'kt-bi';
        if (/^(block|list-item|table-cell)$/.test(getComputedStyle(t.el).display)) {
          span.style.display = 'block';
          span.textContent = tr;
        } else {
          span.textContent = ' ｜ ' + tr;
        }
        n.after(span);
        applied.push(() => span.remove());
      } else {
        const lead = orig.match(/^\s*/)[0], trail = orig.match(/\s*$/)[0];
        n.nodeValue = lead + tr + trail;
        applied.push(() => { n.nodeValue = orig; });
      }
    } else if (t.kind === 'attr') {
      const orig = t.el.getAttribute(t.attr);
      markAttr(t.el, t.attr);
      t.el.setAttribute(t.attr, tr);
      applied.push(() => t.el.setAttribute(t.attr, orig));
    } else if (t.kind === 'title') {
      const orig = document.title;
      titleDone = true;
      document.title = tr;
      applied.push(() => { document.title = orig; });
    }
  }

  // ---------- 実行（直列化。実行中に追加があれば再実行） ----------
  async function runPass() {
    if (running) { rerun = true; return -1; }
    running = true;
    let total = 0;
    try {
      do { rerun = false; total += await pass(); } while (rerun && state.active);
    } finally { running = false; }
    return total; // 今回翻訳した件数
  }

  async function pass() {
    const { lang, mode } = state;
    const targets = collect(lang);
    if (!targets.length) return 0;
    const byText = new Map();
    for (const t of targets) {
      let arr = byText.get(t.text);
      if (!arr) byText.set(t.text, (arr = []));
      arr.push(t);
    }
    showBadge(`翻訳中… 0/${byText.size}`);
    let applied_n = 0;
    await KT.translateAll([...byText.keys()], lang, {
      concurrency: 5,
      context: `"${document.title.slice(0, 100)}" (${location.hostname})`, // ページのタイトルとサイト

      shouldStop: () => !state.active || state.lang !== lang || state.mode !== mode,
      onResult: (text, tr) => { for (const t of byText.get(text)) { apply(t, tr, mode); applied_n++; } },
      onProgress: (d, n) => showBadge(`翻訳中… ${d}/${n}`)
    });
    // 対象があったのに1件も訳文が届かなかった＝黙って失敗している状態。画面に出す
    if (applied_n === 0 && state.active) throw new Error(`翻訳結果を受け取れませんでした（対象 ${targets.length} 件）`);
    showBadge(`翻訳完了（${applied_n}件）`, 2500);
    return applied_n;
  }

  // 動的に追加された内容（無限スクロール等）も自動で翻訳
  function startObserver() {
    if (observer) return;
    observer = new MutationObserver((muts) => {
      let relevant = false;
      for (const m of muts) {
        for (const n of m.addedNodes) {
          if (n.nodeType === 1 && n.classList.contains('kt-bi')) continue;
          if (n.nodeType === 1 || n.nodeType === 3) { relevant = true; break; }
        }
        if (relevant) break;
      }
      if (!relevant) return;
      clearTimeout(obsTimer);
      obsTimer = setTimeout(() => {
        if (state.active) runPass().catch((e) => showBadge('エラー: ' + e.message, 8000));
      }, 700);
    });
    observer.observe(document.body, { childList: true, subtree: true });
  }

  function showBadge(text, hideAfter) {
    if (!badge) {
      badge = document.createElement('div');
      badge.dataset.kt = '1';
      badge.style.cssText =
        'position:fixed;right:16px;bottom:16px;z-index:2147483647;padding:7px 14px 7px 10px;border-radius:999px;' +
        'background:linear-gradient(135deg,#6366f1,#a855f7);color:#fff;font:600 12px/1.4 system-ui,sans-serif;' +
        'box-shadow:0 4px 14px rgba(99,102,241,.45);pointer-events:none;';
      document.documentElement.appendChild(badge);
    }
    badge.textContent = 'K  ' + text;
    badge.style.display = 'block';
    clearTimeout(badge._t);
    if (hideAfter) badge._t = setTimeout(() => (badge.style.display = 'none'), hideAfter);
  }
})();
