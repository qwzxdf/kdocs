// K-Translation PDFビューア: pdf.js でページを描画し、段落ごとに翻訳文を重ねる
import * as pdfjsLib from './lib/pdf.min.mjs';
pdfjsLib.GlobalWorkerOptions.workerSrc = chrome.runtime.getURL('lib/pdf.worker.min.mjs');

const KT = window.KT;
const $ = (id) => document.getElementById(id);
const src = new URLSearchParams(location.search).get('src');
const CJK = /[぀-ヿ㐀-鿿豈-﫿가-힯　-〿＀-￯]/;

let lang = '日本語';
let pdf = null;
let gen = 0;            // 言語変更で古い翻訳結果を捨てるための世代番号
let inflight = 0;
let hadError = false;
const pages = new Map(); // ページ番号 -> {div, layer, ctx, dpr, paras}

function status(text, err = false) {
  const s = $('status');
  s.textContent = text;
  s.className = err ? 'err' : '';
}
function updateStatus() {
  if (hadError) return;
  status(inflight > 0 ? '翻訳中…' : '翻訳完了');
}

async function init() {
  const s = await chrome.storage.local.get(['lang']);
  lang = s.lang || '日本語';
  $('lang').value = lang;

  if (!src) { status('PDFのURLが指定されていません', true); return; }
  let name = 'PDF';
  try { name = decodeURIComponent(src.split('#')[0].split('?')[0].split('/').pop() || 'PDF'); } catch { /* そのまま */ }
  $('name').textContent = name;
  document.title = name + ' – K-Translation';

  status('PDFを読み込み中…');
  let buf;
  try {
    const r = await fetch(src, { credentials: 'include' });
    if (!r.ok) throw new Error('HTTP ' + r.status);
    buf = await r.arrayBuffer();
  } catch (e) {
    status('PDFを取得できません: ' + e.message + '（サイトへのアクセス許可、ローカルファイルは「ファイルのURLへのアクセスを許可」が必要です）', true);
    return;
  }
  try {
    pdf = await pdfjsLib.getDocument({ data: buf }).promise;
  } catch (e) { status('PDFを開けません: ' + e.message, true); return; }
  await buildPages();
}

async function buildPages() {
  const first = await pdf.getPage(1);
  const base = first.getViewport({ scale: 1 });
  const width = Math.min(980, document.documentElement.clientWidth - 40);
  const height = base.height * (width / base.width);

  // 画面に近づいたページだけ描画・翻訳（トークンと時間の節約）
  const io = new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (e.isIntersecting) { io.unobserve(e.target); renderPage(Number(e.target.dataset.n), width); }
    }
  }, { rootMargin: '700px 0px' });

  for (let n = 1; n <= pdf.numPages; n++) {
    const div = document.createElement('div');
    div.className = 'page';
    div.dataset.n = n;
    div.style.width = width + 'px';
    div.style.height = height + 'px';
    $('pages').appendChild(div);
    pages.set(n, { div });
    io.observe(div);
  }
  status(`${pdf.numPages} ページ`);
}

async function renderPage(n, width) {
  const st = pages.get(n);
  const page = await pdf.getPage(n);
  const scale = width / page.getViewport({ scale: 1 }).width;
  const vp = page.getViewport({ scale });
  const dpr = Math.min(window.devicePixelRatio || 1, 2);

  const canvas = document.createElement('canvas');
  canvas.width = Math.floor(vp.width * dpr);
  canvas.height = Math.floor(vp.height * dpr);
  canvas.style.width = vp.width + 'px';
  canvas.style.height = vp.height + 'px';
  const ctx = canvas.getContext('2d', { willReadFrequently: true });
  const layer = document.createElement('div');
  layer.className = 'layer';
  st.div.style.height = vp.height + 'px';
  st.div.textContent = '';
  st.div.append(canvas, layer);

  await page.render({ canvasContext: ctx, viewport: page.getViewport({ scale: scale * dpr }) }).promise;
  const tc = await page.getTextContent();
  Object.assign(st, { layer, ctx, dpr, paras: buildParagraphs(tc, vp) });
  translatePage(n);
}

// ---------- テキスト → 行 → 段落（等幅フォント＝コードは除外） ----------
function joinText(a, b) {
  if (/[A-Za-z]-$/.test(a) && /^[a-z]/.test(b)) return a.slice(0, -1) + b; // ハイフネーション
  if (CJK.test(a.slice(-1)) || CJK.test(b[0])) return a + b;
  return a + ' ' + b;
}

function buildParagraphs(tc, vp) {
  const styles = tc.styles || {};
  const lines = [];
  let cur = null;
  for (const it of tc.items) {
    if (!('str' in it)) continue;
    const tx = pdfjsLib.Util.transform(vp.transform, it.transform);
    if (Math.abs(tx[1]) > Math.abs(tx[0]) * 0.5) { cur = null; continue; } // 縦書き・回転は対象外
    const fs = Math.hypot(tx[2], tx[3]) || 1;
    const x = tx[4], y = tx[5], w = it.width * vp.scale;
    if (it.str === '') { if (it.hasEOL) cur = null; continue; }
    const mono = /mono|courier|consolas|menlo/i.test((styles[it.fontName] || {}).fontFamily || '');
    if (cur && Math.abs(y - cur.y) < Math.max(fs, cur.fs) * 0.45 && x >= cur.right - fs * 1.5) {
      const needSpace = x - cur.right > fs * 0.15 && !/\s$/.test(cur.text) && !/^\s/.test(it.str);
      cur.text += (needSpace ? ' ' : '') + it.str;
      cur.right = Math.max(cur.right, x + w);
      cur.fs = Math.max(cur.fs, fs);
      cur.mono = cur.mono && mono;
    } else {
      cur = { text: it.str, x, y, right: x + w, fs, mono };
      lines.push(cur);
    }
    if (it.hasEOL) cur = null;
  }

  const paras = [];
  let p = null;
  for (const L of lines) {
    const text = L.text.trim();
    if (!text) continue;
    const sameBlock = p && L.mono === p.mono && Math.abs(L.fs - p.fs) < p.fs * 0.2 &&
      L.y > p.lastY && L.y - p.lastY < p.fs * 1.9 &&
      L.x >= p.left - p.fs * 1.5 && L.x <= p.left + p.fs * 3 &&
      !(p.lastRight < p.right - p.fs * 2.5); // 直前の行が短い＝段落の終わり
    if (sameBlock) {
      p.text = joinText(p.text, text);
      p.right = Math.max(p.right, L.right);
      p.left = Math.min(p.left, L.x);
      p.bottom = L.y + L.fs * 0.25;
      p.lastY = L.y; p.lastRight = L.right;
    } else {
      p = { text, left: L.x, right: L.right, top: L.y - L.fs * 0.9, bottom: L.y + L.fs * 0.25,
            fs: L.fs, mono: L.mono, lastY: L.y, lastRight: L.right };
      paras.push(p);
    }
  }
  return paras.filter((q) => !q.mono);
}

// ---------- 翻訳と重ね描き ----------
async function translatePage(n) {
  const st = pages.get(n);
  if (!st || !st.paras) return;
  const myGen = gen;
  st.layer.textContent = '';
  const byText = new Map();
  for (const p of st.paras) {
    const k = KT.norm(p.text);
    if (!KT.needsTranslation(k, lang)) continue;
    let arr = byText.get(k);
    if (!arr) byText.set(k, (arr = []));
    arr.push(p);
  }
  if (!byText.size) return;

  inflight++; updateStatus();
  try {
    await KT.translateAll([...byText.keys()], lang, {
      concurrency: 4,
      context: 'PDF "' + $('name').textContent.slice(0, 100) + '"',
      shouldStop: () => gen !== myGen,
      onResult: (text, tr) => { if (gen === myGen) for (const p of byText.get(text)) addOverlay(st, p, tr); }
    });
  } catch (e) {
    hadError = true;
    status('エラー: ' + e.message, true);
  } finally {
    inflight--; updateStatus();
  }
}

function pageColors(st, left, top, w, h) {
  const { ctx, dpr } = st;
  const cw = ctx.canvas.width, ch = ctx.canvas.height;
  const pts = [[left, top], [left + w, top], [left, top + h], [left + w, top + h]];
  let r = 0, g = 0, b = 0;
  for (const [x, y] of pts) {
    const px = Math.min(cw - 1, Math.max(0, Math.round(x * dpr)));
    const py = Math.min(ch - 1, Math.max(0, Math.round(y * dpr)));
    const d = ctx.getImageData(px, py, 1, 1).data;
    r += d[0]; g += d[1]; b += d[2];
  }
  r /= 4; g /= 4; b /= 4;
  const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
  return [`rgb(${r | 0},${g | 0},${b | 0})`, lum > 0.5 ? '#111' : '#f2f2f2'];
}

function addOverlay(st, p, tr) {
  const pad = 2;
  const w = Math.max(p.right - p.left, 24) + pad * 2;
  const h = Math.max(p.bottom - p.top, p.fs * 1.2) + pad * 2;
  const left = p.left - pad, top = p.top - pad;
  const [bg, fg] = pageColors(st, left - 1, top - 1, w + 2, h + 2);
  const el = document.createElement('div');
  el.className = 'ov';
  el.style.cssText = `left:${left}px;top:${top}px;width:${w}px;height:${h}px;background:${bg};color:${fg};`;
  el.textContent = tr;
  st.layer.appendChild(el);
  let fs = Math.min(p.fs, 40);
  el.style.fontSize = fs + 'px';
  while (el.scrollHeight > el.clientHeight + 1 && fs > 5) { fs -= 0.5; el.style.fontSize = fs + 'px'; }
}

// ---------- UI ----------
$('lang').onchange = () => {
  lang = $('lang').value;
  chrome.storage.local.set({ lang });
  gen++; hadError = false;
  for (const n of pages.keys()) translatePage(n);
};
$('toggle').onclick = () => {
  const orig = document.body.classList.toggle('orig');
  $('toggle').textContent = orig ? '翻訳を表示' : '原文を表示';
};

init();
