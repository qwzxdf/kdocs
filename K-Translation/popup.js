const $ = (id) => document.getElementById(id);

// 各サービスの設定と「APIキーの取り方」ガイド
const PROV = {
  anthropic: {
    keyHint: 'sk-ant-...',
    url: 'https://console.anthropic.com/settings/keys',
    title: 'Claude のAPIキーの取り方',
    steps: [
      'console.anthropic.com を開き、Googleアカウントやメールでログイン／登録する。',
      '左メニューの「Billing（請求）」でクレジットを購入する（従量課金。数ドルから可）。',
      '「Settings → API Keys」を開き、「Create Key」を押す。',
      '表示された sk-ant-… のキーをコピーする（表示は一度きり）。',
      'このポップアップのAPIキー欄に貼り付ける。'
    ],
    note: 'Claude.ai の月額プランとは別契約・別料金です。画面の名称は変更されることがあります。'
  },
  openai: {
    keyHint: 'sk-...',
    url: 'https://platform.openai.com/api-keys',
    title: 'ChatGPT（OpenAI）のAPIキーの取り方',
    steps: [
      'platform.openai.com を開き、ログイン／登録する。',
      '「Settings → Billing」でクレジットを追加する（従量課金）。',
      '「API keys」を開き、「Create new secret key」を押す。',
      '表示された sk-… のキーをコピーする（表示は一度きり）。',
      'このポップアップのAPIキー欄に貼り付ける。'
    ],
    note: 'ChatGPT Plus などの月額プランとは別契約・別料金です。画面の名称は変更されることがあります。'
  },
  gemini: {
    keyHint: 'AIza...',
    url: 'https://aistudio.google.com/apikey',
    title: 'Gemini（Google）のAPIキーの取り方',
    steps: [
      'aistudio.google.com/apikey を開き、Googleアカウントでログインする。',
      '「APIキーを作成」を押し、プロジェクトを選ぶ（なければ新規作成）。',
      '表示された AIza… のキーをコピーする。',
      'このポップアップのAPIキー欄に貼り付ける。'
    ],
    note: '無料枠あり。ただし1分・1日あたりのリクエスト数やトークン数に制限があり、長いページや連続使用だと制限（429エラー）に達することがあります（数値はモデルや時期で変わります）。無料枠の入力は Google の製品改善に使われる場合があります。確実に使うなら課金を有効にしてください。'
  }
};

let settings = { provider: 'gemini', keys: {}, models: {}, lang: '日本語', mode: 'replace', autoSites: {}, glossary: '' };
let tab = null, host = null, canAuto = false, translated = false;

const save = () => chrome.storage.local.set(settings);
const msg = (t, cls = '') => { const m = $('msg'); m.textContent = t; m.className = cls; };

async function init() {
  Object.assign(settings, await chrome.storage.local.get(['provider', 'keys', 'models', 'lang', 'mode', 'autoSites', 'glossary']));
  settings.keys = settings.keys || {}; settings.models = settings.models || {}; settings.autoSites = settings.autoSites || {};
  [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  try {
    const u = new URL(tab.url);
    if (/^https?:$/.test(u.protocol)) { host = u.hostname; canAuto = true; $('host').textContent = host + ' に記憶されます'; }
  } catch { /* chrome:// など */ }
  if (!canAuto) { $('auto').disabled = true; $('host').textContent = 'このページでは使えません'; }
  $('auto').checked = canAuto && !!settings.autoSites[host];

  $('lang').value = settings.lang;
  $('glossary').value = settings.glossary || '';
  renderMode();
  renderProvider();
  if (!settings.keys[settings.provider]) $('settings').open = true;
  renderStats();
  renderUsage();
  setInterval(renderUsage, 2000); // ポップアップを開いている間は2秒ごとに更新
  try {
    const st = await chrome.tabs.sendMessage(tab.id, { type: 'ct-status' });
    translated = !!(st && st.translated);
  } catch { translated = false; }
  renderGo();
}

function renderMode() {
  document.querySelectorAll('#mode button').forEach((b) => b.classList.toggle('on', b.dataset.mode === settings.mode));
}
function renderGo() { $('go').textContent = translated ? 'もう一度翻訳（新しい部分）' : 'このページを翻訳'; }

function renderProvider() {
  const p = PROV[settings.provider];
  $('provider').value = settings.provider;
  $('key').value = settings.keys[settings.provider] || '';
  $('key').placeholder = p.keyHint;
  $('guideTitle').textContent = p.title;
  const ol = $('guideSteps');
  ol.textContent = '';
  for (const s of p.steps) { const li = document.createElement('li'); li.textContent = s; ol.appendChild(li); }
  $('guideNote').textContent = p.note;
  refreshModels();
  renderUsage();
}

// ---------- 使えるモデルだけを表示する ----------
// 一覧APIは「新規ユーザーには提供終了」のモデルも返すことがあるため、候補を実際に1回呼んで通ったものだけ残す。
const API_HEADERS = {
  anthropic: (key) => ({ 'x-api-key': key, 'anthropic-version': '2023-06-01', 'anthropic-dangerous-direct-browser-access': 'true' }),
  openai: (key) => ({ authorization: 'Bearer ' + key }),
  gemini: (key) => ({ 'x-goog-api-key': key })
};

// そのサービスが返すモデル一覧（候補）。安くて新しい順
async function listCandidates(provider, key) {
  const get = async (url) => {
    const r = await fetch(url, { headers: API_HEADERS[provider](key), signal: AbortSignal.timeout(12000) });
    if (!r.ok) {
      let detail = '';
      try { detail = (await r.json()).error?.message || ''; } catch { /* JSONでない応答 */ }
      throw new Error(`HTTP ${r.status} ${detail}`.slice(0, 160));
    }
    return r.json();
  };
  const newest = (a, b) => b[0].localeCompare(a[0], undefined, { numeric: true });
  // 翻訳には軽量モデルが向く。lite・mini → haiku・flash → それ以外の順に確認し、同じ階級では新しい順
  // 注意: 「gemini」の中の mini に反応しないよう、mini は前後が「-」か端のときだけ数える
  const rank = (id) => (/lite|(^|-)mini($|-)/i.test(id) ? 0 : /haiku|flash/i.test(id) ? 1 : 2);
  const cheapFirst = (a, b) => (rank(a[0]) - rank(b[0])) || newest(a, b);
  let list = [];
  if (provider === 'gemini') {
    const d = await get('https://generativelanguage.googleapis.com/v1beta/models?pageSize=200');
    list = (d.models || [])
      .filter((m) => (m.supportedGenerationMethods || []).includes('generateContent') &&
        /^models\/gemini-.*flash/.test(m.name) && !/tts|image|embed|live|audio|native|computer|robotics|omni|-exp/i.test(m.name))
      .map((m) => [m.name.replace('models/', ''), m.displayName || m.name.replace('models/', '')]);
  } else if (provider === 'anthropic') {
    const d = await get('https://api.anthropic.com/v1/models?limit=100');
    list = (d.data || []).map((m) => [m.id, m.display_name || m.id]);
  } else {
    const d = await get('https://api.openai.com/v1/models');
    list = (d.data || []).map((m) => m.id)
      .filter((id) => /^gpt-4(o|\.\d)/.test(id) && !/audio|realtime|image|tts|transcribe|search|instruct|embedding|moderation|preview|-\d{4}-\d{2}-\d{2}$/.test(id))
      .map((id) => [id, id]);
  }
  return list.sort(cheapFirst).slice(0, 8); // 確認の呼び出しは最大8回
}

// 最小の呼び出し（1〜16トークン）で実際に使えるかを確かめる。成功(200)したものだけを「使える」とする。
// 404（提供終了）・429（無料枠の上限）・503や無応答（混雑）は、今は使えないので表示しない
async function probe(provider, key, id) {
  const json = { 'content-type': 'application/json', ...API_HEADERS[provider](key) };
  let url, body;
  if (provider === 'gemini') {
    url = `https://generativelanguage.googleapis.com/v1beta/models/${encodeURIComponent(id)}:generateContent`;
    body = { contents: [{ parts: [{ text: 'hi' }] }], generationConfig: { maxOutputTokens: 16 } };
  } else if (provider === 'anthropic') {
    url = 'https://api.anthropic.com/v1/messages';
    body = { model: id, max_tokens: 1, messages: [{ role: 'user', content: 'hi' }] };
  } else {
    url = 'https://api.openai.com/v1/chat/completions';
    body = { model: id, max_completion_tokens: 16, messages: [{ role: 'user', content: 'hi' }] };
  }
  try {
    const r = await fetch(url, { method: 'POST', headers: json, body: JSON.stringify(body), signal: AbortSignal.timeout(8000) });
    return r.ok;
  } catch { return false; }
}

// 3つずつ確認し、使えると分かったものから順に onFound で画面へ出す（全部の確認を待たせない）
async function usableModels(provider, key, onFound) {
  const cands = await listCandidates(provider, key);
  const queue = [...cands];
  const found = new Set();
  async function worker() {
    while (queue.length) {
      const c = queue.shift();
      if (await probe(provider, key, c[0])) {
        found.add(c[0]);
        if (onFound) onFound(cands.filter((x) => found.has(x[0]))); // 候補の順（軽量・新しい順）を保つ
      }
    }
  }
  await Promise.all(Array.from({ length: 3 }, worker));
  return { list: cands.filter((x) => found.has(x[0])), hidden: cands.length - found.size };
}

function setModelOptions(list, placeholder) {
  const sel = $('model');
  sel.textContent = '';
  if (!list.length) {
    const o = document.createElement('option');
    o.value = ''; o.textContent = placeholder;
    sel.appendChild(o);
    sel.disabled = true;
    return;
  }
  sel.disabled = false;
  for (const [v, label] of list) { const o = document.createElement('option'); o.value = v; o.textContent = label; sel.appendChild(o); }
}

const keyTag = (key) => key.length + ':' + key.slice(-6); // キーそのものは保存しない

async function refreshModels() {
  const prov = settings.provider, key = settings.keys[prov];
  if (!key) { setModelOptions([], 'APIキーを入力すると表示されます'); return; }

  const { modelCache = {} } = await chrome.storage.local.get('modelCache');
  const c = modelCache[prov];
  let list;
  if (c && c.tag === keyTag(key) && Date.now() - c.ts < 3600 * 1000) {
    list = c.list; // 1時間は前回の確認結果を使う（混雑は一時的なので、長くは覚えない）
  } else {
    setModelOptions([], '使えるモデルを確認中…');
    try {
      const r = await usableModels(prov, key, (found) => { if (settings.provider === prov) applyList(prov, found); });
      list = r.list;
      if (r.hidden > 0 && list.length && settings.provider === prov) msg(`${r.hidden}個のモデルは、今は応答しないため表示していません（提供終了・無料枠の上限・混雑）`);
    }
    catch (e) {
      if (settings.provider === prov) {
        setModelOptions([], '取得できません');
        const reason = e.name === 'TimeoutError' ? '応答がありません（通信を確認してください）' : e.message;
        msg('モデル一覧を取得できません: ' + reason + ' APIキーと通信を確認してください。', 'err');
      }
      return;
    }
    if (settings.provider !== prov) return; // 確認中にサービスが切り替わった
    if (list.length) { modelCache[prov] = { tag: keyTag(key), ts: Date.now(), list }; chrome.storage.local.set({ modelCache }); }
  }
  if (settings.provider !== prov) return;
  if (!list.length) {
    setModelOptions([], '今は使えるモデルがありません');
    msg('今は応答するモデルがありません。混雑や無料枠の上限の可能性があります。少し待って「キャッシュと統計を消去」で再確認してください。', 'err');
    return;
  }
  applyList(prov, list);
}

function applyList(prov, list) {
  setModelOptions(list);
  let cur = settings.models[prov];
  if (!list.some(([v]) => v === cur)) { cur = list[0][0]; settings.models[prov] = cur; save(); } // 使えない保存値は捨てる
  $('model').value = cur;
}

async function renderStats() {
  const { stats } = await chrome.storage.local.get('stats');
  const s = stats || { inTok: 0, outTok: 0, cacheHits: 0, apiCalls: 0 };
  $('stats').textContent =
    `累計: 入力 ${s.inTok.toLocaleString()} / 出力 ${s.outTok.toLocaleString()} トークン・API ${s.apiCalls} 回・キャッシュ命中 ${s.cacheHits} 件`;
}

// ---------- 使用量（直近1分のトークン・回数と、サービスが返す上限） ----------
const fmt = (n) => Number(n).toLocaleString();

async function renderUsage() {
  const prov = settings.provider;
  const s = await chrome.storage.session.get(['usageLog', 'limits_' + prov, 'last429']);
  const now = Date.now(), log = s.usageLog || [];
  const minute = log.filter((e) => now - e[0] < 60000);
  const inT = minute.reduce((n, e) => n + e[1], 0), outT = minute.reduce((n, e) => n + e[2], 0);
  const lim = s['limits_' + prov];
  const known = !!(lim && lim.tpm);

  // トークン: 上限が分かるサービス（OpenAI・Claude）は、上限に対する割合を棒で出す
  let tok = `入力 ${fmt(inT)} / 出力 ${fmt(outT)} トークン`;
  let pct = 0;
  if (known) {
    // OpenAI は入力＋出力の合計が上限の対象。Claude は入力と出力に別々の上限がある
    pct = prov === 'openai' ? (inT + outT) / lim.tpm : Math.max(inT / lim.tpm, lim.otpm ? outT / lim.otpm : 0);
    tok += `（上限 ${fmt(lim.tpm)}/分${lim.otpm ? '・出力 ' + fmt(lim.otpm) + '/分' : ''}）`;
  }
  $('tokText').textContent = tok;
  $('tokBar').style.width = Math.min(100, Math.round(pct * 100)) + '%';
  $('tokBar').classList.toggle('hot', pct >= 0.8);
  $('tokBar').parentElement.style.display = known ? '' : 'none';

  let req = `リクエスト: 直近1分 ${minute.length}回・24時間 ${log.length}回`;
  if (lim && lim.rpm) req += `（上限 ${fmt(lim.rpm)}回/分）`;
  $('reqText').textContent = req;

  // 制限に達した（429）直後は、どの制限か・何秒待てばよいかを出す
  const hit = s.last429;
  const warn = $('limitWarn');
  if (hit && hit.provider === prov && now - hit.ts < 5 * 60000) {
    warn.textContent = `制限に達しました（${hit.info || '429'}）${hit.retry ? '・目安 ' + hit.retry + ' 後に再試行' : ''}`;
    warn.style.display = '';
  } else warn.style.display = 'none';

  $('limNote').textContent = known ? '' :
    prov === 'gemini' ? 'Gemini は上限の値を返しません。上限は AI Studio の「レート制限」画面と、公式の制限表で確認できます。'
                      : '上限は、翻訳を1回行うと表示されます。';
  $('limDocs').style.display = !known && prov === 'gemini' ? '' : 'none';
}
$('limDocs').onclick = () => chrome.tabs.create({ url: 'https://ai.google.dev/gemini-api/docs/rate-limits' });

async function inject() {
  await chrome.scripting.executeScript({ target: { tabId: tab.id }, files: ['shared.js', 'content.js'] });
}

async function runTranslate() {
  if (!settings.keys[settings.provider]) {
    $('settings').open = true; $('guide').classList.add('show'); $('help').classList.add('on');
    msg('先にAPIキーを入力してください（取り方は下のガイド）', 'err');
    return;
  }
  $('go').disabled = true;
  msg('翻訳中…（ページ右下に進捗が出ます）');
  try {
    await inject();
    const res = await chrome.tabs.sendMessage(tab.id, { type: 'ct-translate', lang: settings.lang, mode: settings.mode });
    if (res && res.ok) {
      translated = true;
      if (res.count == null) msg('別の翻訳が実行中です。終わるとページ右下に表示されます');
      else if (res.count === 0) msg('翻訳する文章が見つかりませんでした（翻訳済み・コード・翻訳先と同じ言語のみ）');
      else msg(`完了（${res.count}件）`, 'ok');
      renderGo();
      setTimeout(renderStats, 1200); // バックグラウンドが統計を保存するのを少し待つ
    }
    else msg('エラー: ' + (res && res.error), 'err');
  } catch (e) {
    msg('このページでは使えません: ' + e.message, 'err');
  }
  $('go').disabled = false;
}

$('go').onclick = runTranslate;

$('undo').onclick = async () => {
  try {
    await inject();
    await chrome.tabs.sendMessage(tab.id, { type: 'ct-restore' });
    translated = false; renderGo(); msg('原文に戻しました', 'ok');
  } catch (e) { msg('エラー: ' + e.message, 'err'); }
};

$('lang').onchange = () => { settings.lang = $('lang').value; save(); if (translated) runTranslate(); };

document.querySelectorAll('#mode button').forEach((b) => {
  b.onclick = () => { settings.mode = b.dataset.mode; renderMode(); save(); if (translated) runTranslate(); };
});

// 「このサイトを常に翻訳」: そのサイトへのアクセス許可を求め、許可されたら記憶する
$('auto').onchange = async () => {
  if (!canAuto) return;
  if ($('auto').checked) {
    const ok = await chrome.permissions.request({ origins: [new URL(tab.url).origin + '/*'] });
    if (!ok) { $('auto').checked = false; msg('サイトへのアクセスが許可されませんでした', 'err'); return; }
    settings.autoSites[host] = true; save();
    msg(host + ' を常に翻訳します', 'ok');
    if (!translated) runTranslate();
  } else {
    delete settings.autoSites[host]; save();
    msg('自動翻訳を解除しました', 'ok');
  }
};

// PDF: 専用ビューア（pdf.js）で開く。元のサイトへのアクセス許可を求める
$('pdf').onclick = async () => {
  const src = tab.url;
  if (/^https?:/.test(src)) {
    const ok = await chrome.permissions.request({ origins: [new URL(src).origin + '/*'] });
    if (!ok) { msg('PDFの取得にはサイトへのアクセス許可が必要です', 'err'); return; }
  } else if (/^file:/.test(src)) {
    msg('ローカルPDFは chrome://extensions → K-Translation の詳細で「ファイルのURLへのアクセスを許可する」をオンにしてください');
  } else { msg('このタブはPDFではありません', 'err'); return; }
  chrome.tabs.create({ url: chrome.runtime.getURL('viewer.html') + '?src=' + encodeURIComponent(src) });
};

// API設定
$('provider').onchange = () => { settings.provider = $('provider').value; save(); renderProvider(); };
$('key').onchange = () => { settings.keys[settings.provider] = $('key').value.trim(); save(); refreshModels(); };
$('glossary').onchange = () => { settings.glossary = $('glossary').value; save(); };
$('model').onchange =() => { settings.models[settings.provider] = $('model').value; save(); };
$('help').onclick = () => { $('guide').classList.toggle('show'); $('help').classList.toggle('on'); };
$('openKeyPage').onclick = () => chrome.tabs.create({ url: PROV[settings.provider].url });
$('clear').onclick = async () => {
  await chrome.runtime.sendMessage({ type: 'clear-cache' });
  await chrome.storage.local.remove('modelCache'); // 使えるモデルの確認結果も消して、もう一度確認する
  refreshModels();
  renderStats(); msg('キャッシュを消去しました', 'ok');
};

init();
