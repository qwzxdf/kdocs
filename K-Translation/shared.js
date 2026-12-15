// content.js と viewer.js の両方で使う共通ロジック（クラシックスクリプト）
(() => {
  if (window.KT) return;

  // コード・数式・編集領域など「翻訳してはいけない」要素
  const SKIP_TAGS = new Set([
    'SCRIPT', 'STYLE', 'NOSCRIPT', 'TEMPLATE', 'CODE', 'PRE', 'KBD', 'SAMP', 'VAR', 'TT',
    'TEXTAREA', 'INPUT', 'SELECT', 'OPTION', 'SVG', 'MATH', 'CANVAS', 'IFRAME', 'OBJECT'
  ]);
  const CODE_SELECTOR = [
    '[translate="no"]', '.notranslate', '[contenteditable=""]', '[contenteditable="true"]',
    'pre', 'code', 'kbd', 'samp',
    '.hljs', '.highlight', '.prism-code', '[class*="language-"]', '[class*="lang-"]',
    '.CodeMirror', '.cm-editor', '.monaco-editor', '.ace_editor', '.sourceCode',
    '.blob-code', '.react-syntax-highlighter', '.shiki', '.codehilite', '.code-block',
    '.katex', '.MathJax', 'mjx-container', '[data-kt]', '.kt-bi'
  ].join(',');

  const norm = (s) => s.replace(/\s+/g, ' ').trim();
  const count = (t, re) => (t.match(re) || []).length;

  // 翻訳する価値があるか（トークン節約のため、不要なものはAPIに送らない）
  function needsTranslation(raw, lang) {
    const t = norm(raw);
    if (t.length < 2 || !/\p{L}/u.test(t)) return false;                    // 数字・記号のみ
    if (/^(https?:\/\/|ftp:\/\/|www\.)\S+$/i.test(t)) return false;         // URL
    if (/^\S+@\S+\.\S+$/.test(t)) return false;                             // メール
    if (!/\s/.test(t)) {                                                     // 単語1つ
      if (/[_./\\:#@=<>{}()[\]$%]/.test(t)) return false;                    // foo_bar, a.b, path/to
      if (/[a-z][A-Z]/.test(t)) return false;                                // camelCase
      if (/\d/.test(t) && /[A-Za-z]/.test(t)) return false;                  // v1.2, gpt4
    }
    // コードっぽい行
    if (/(=>|::|\(\)|;\s*$|\{\s*$|^[$>#]\s|\bfunction\s*\(|\b(const|let|var)\s+\w+\s*=|\bimport\s+.+\s+from\b|\bdef\s+\w+\()/.test(t)) return false;
    if (count(t, /[{}[\]();=<>\\|_$#]/g) / t.length > 0.25) return false;

    // すでに翻訳先の言語なら送らない
    const letters = count(t, /\p{L}/gu) || 1;
    const kana = count(t, /[぀-ヿ]/g);
    const han = count(t, /\p{Script=Han}/gu);
    const hangul = count(t, /\p{Script=Hangul}/gu);
    if (lang === '日本語' && kana > 0 && (kana + han) / letters > 0.6) return false;
    if (lang === '한국어' && hangul / letters > 0.6) return false;
    if ((lang === '简体中文' || lang === '繁體中文') && kana === 0 && han / letters > 0.6) return false;
    if (lang === 'English' && count(t, /[^\u0000-ɏ]/g) === 0 &&
        count(t, /\b(the|and|of|to|in|is|for|with|that|this|are|on|you)\b/gi) >= 2) return false;
    return true;
  }

  // 重複排除 → チャンク分割 → 並列リクエスト。結果は届いた順に onResult(原文, 訳文) で通知
  async function translateAll(items, lang, opts = {}) {
    const { concurrency = 5, maxChars = 2500, maxItems = 40, onResult, onProgress, shouldStop, context } = opts;
    const uniq = [...new Set(items)];
    const chunks = [];
    let cur = [], chars = 0;
    for (const s of uniq) {
      if (cur.length && (cur.length >= maxItems || chars + s.length > maxChars)) { chunks.push(cur); cur = []; chars = 0; }
      cur.push(s); chars += s.length;
    }
    if (cur.length) chunks.push(cur);

    let done = 0, error = null;
    async function worker() {
      while (chunks.length && !error && !(shouldStop && shouldStop())) {
        const chunk = chunks.shift();
        let res;
        try { res = await chrome.runtime.sendMessage({ type: 'translate', texts: chunk, lang, ctx: context }); }
        catch (e) { res = { ok: false, error: e.message }; }
        if (!res || !res.ok) { error = (res && res.error) || '不明なエラー'; return; }
        if (shouldStop && shouldStop()) return;
        chunk.forEach((s, i) => { if (res.translations[i] != null) onResult(s, res.translations[i]); });
        done += chunk.length;
        if (onProgress) onProgress(done, uniq.length);
      }
    }
    await Promise.all(Array.from({ length: Math.min(concurrency, chunks.length) }, worker));
    if (error) throw new Error(error);
    return uniq.length;
  }

  window.KT = { SKIP_TAGS, CODE_SELECTOR, norm, needsTranslation, translateAll };
})();
