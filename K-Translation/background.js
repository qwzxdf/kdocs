// K-Translation: API呼び出し・キャッシュ・並列制御（APIキーはページ側に渡さない）
const CONCURRENCY = { anthropic: 6, openai: 6, gemini: 3 }; // Gemini無料枠はレート制限が厳しいので控えめ
const CACHE_LIMIT = 20000;
let active = 0;
const waiters = [];
let cache = null;     // Map<"言語\n原文", 訳文>
let stats = null;
let saveTimer = null;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function acquire(limit) {
  if (active < limit) { active++; return; }
  await new Promise((r) => waiters.push(r)); // release() がスロットを引き継ぐ
}
function release() {
  const w = waiters.shift();
  if (w) w(); else active--;
}

async function loadAll() {
  if (cache) return;
  const s = await chrome.storage.local.get(['cache', 'stats']);
  cache = new Map(Object.entries(s.cache || {}));
  stats = Object.assign({ inTok: 0, outTok: 0, cacheHits: 0, apiCalls: 0 }, s.stats);
}
function saveSoon() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    while (cache.size > CACHE_LIMIT) cache.delete(cache.keys().next().value);
    chrome.storage.local.set({ cache: Object.fromEntries(cache), stats });
  }, 600);
}

chrome.runtime.onMessage.addListener((msg, sender, sendResponse) => {
  if (msg.type === 'translate') {
    handleTranslate(msg.texts, msg.lang, msg.ctx)
      .then((translations) => sendResponse({ ok: true, translations }))
      .catch((e) => sendResponse({ ok: false, error: String(e.message || e) }));
    return true;
  }
  if (msg.type === 'clear-cache') {
    cache = new Map(); stats = { inTok: 0, outTok: 0, cacheHits: 0, apiCalls: 0 };
    chrome.storage.local.remove(['cache', 'stats']).then(() => sendResponse({ ok: true }));
    return true;
  }
});

// 用語集: 1行に「原語 = 訳語」（=・＝・→・=>・: のどれでも可。# で始まる行と空行は無視）
function parseGlossary(text) {
  const out = [];
  for (const line of String(text || '').split('\n')) {
    const t = line.trim();
    if (!t || t.startsWith('#')) continue;
    const m = t.match(/^(.+?)\s*(?:=>|→|＝|=|:|：)\s*(.+)$/);
    if (m && m[1].trim() && m[2].trim()) out.push([m[1].trim(), m[2].trim()]);
  }
  return out;
}
const hashStr = (s) => { let h = 5381; for (let i = 0; i < s.length; i++) h = ((h << 5) + h + s.charCodeAt(i)) | 0; return (h >>> 0).toString(36); };

async function handleTranslate(texts, lang, ctx) {
  await loadAll();
  const { glossary = '' } = await chrome.storage.local.get('glossary');
  const gloss = parseGlossary(glossary);
  // 用語集があるときは、その内容もキャッシュのキーに含める（用語集を変えたら、以前の訳は使わず訳し直す）
  const keyOf = (t) => (gloss.length ? `${lang}\n#${hashStr(glossary)}\n${t}` : `${lang}\n${t}`);
  const out = new Array(texts.length).fill(null);
  const miss = [];
  texts.forEach((t, i) => {
    const hit = cache.get(keyOf(t));
    if (hit !== undefined) { out[i] = hit; stats.cacheHits++; } else miss.push(i);
  });
  if (miss.length) {
    const res = await callLLM(miss.map((i) => texts[i]), lang, ctx, gloss);
    miss.forEach((i, j) => {
      if (res[j] != null) { out[i] = res[j]; cache.set(keyOf(texts[i]), res[j]); }
    });
  }
  saveSoon();
  return out;
}

// ---------- プロバイダー別のリクエスト組み立て ----------
// build(): {url, init}、parse(data): {text, inTok, outTok}
const PROVIDERS = {
  anthropic: {
    defaultModel: 'claude-haiku-5-5',
    build: (key, model, system, user, maxTokens) => ({
      url: 'https://api.anthropic.com/v1/messages',
      init: {
        headers: {
          'content-type': 'application/json',
          'x-api-key': key,
          'anthropic-version': '2023-06-01',
          'anthropic-dangerous-direct-browser-access': 'true'
        },
        body: JSON.stringify({
          model, max_tokens: maxTokens, temperature: 0, system,
          messages: [{ role: 'user', content: user }]
        })
      }
    }),
    parse: (d) => ({
      text: (d.content || []).map((b) => b.text || '').join(''),
      inTok: d.usage?.input_tokens || 0,
      outTok: d.usage?.output_tokens || 0
    })
  },
  openai: {
    defaultModel: 'gpt-4o-mini',
    build: (key, model, system, user, maxTokens) => ({
      url: 'https://api.openai.com/v1/chat/completions',
      init: {
        headers: { 'content-type': 'application/json', authorization: 'Bearer ' + key },
        body: JSON.stringify({
          model, max_completion_tokens: maxTokens,
          ...(/^gpt-4/.test(model) ? { temperature: 0 } : {}), // 新しい系列はtemperature指定を受け付けない
          messages: [{ role: 'system', content: system }, { role: 'user', content: user }]
        })
      }
    }),
    parse: (d) => ({
      text: d.choices?.[0]?.message?.content || '',
      inTok: d.usage?.prompt_tokens || 0,
      outTok: d.usage?.completion_tokens || 0
    })
  },
  gemini: {
    defaultModel: 'gemini-flash-lite-latest', // 軽量で速く、名前が「最新の lite」を指す別名なので提供終了に強い
    build: (key, model, system, user, maxTokens, think = 0) => {
      // 思考を最小にして高速・低コストに。モデルが受け付けない設定なら request() が次の設定で再送する
      const cfg = THINK_CONFIGS[think];
      return {
        url: `https://generativelanguage.googleapis.com/v1beta/models/${encodeURIComponent(model)}:generateContent`,
        init: {
          headers: { 'content-type': 'application/json', 'x-goog-api-key': key },
          body: JSON.stringify({
            systemInstruction: { parts: [{ text: system }] },
            contents: [{ role: 'user', parts: [{ text: user }] }],
            generationConfig: {
              temperature: 0,
              // 思考を止められないモデルでは、思考にトークンを食われて訳文が空になるので余裕を持たせる
              maxOutputTokens: maxTokens + (cfg ? 0 : 4096),
              ...(cfg ? { thinkingConfig: cfg } : {})
            }
          })
        }
      };
    },
    parse: (d) => ({
      // 思考の要約パート（thought: true）は訳文ではないので除く
      text: (d.candidates?.[0]?.content?.parts || []).filter((p) => !p.thought).map((p) => p.text || '').join(''),
      inTok: d.usageMetadata?.promptTokenCount || 0,
      outTok: d.usageMetadata?.candidatesTokenCount || 0,
      finish: d.candidates?.[0]?.finishReason || d.promptFeedback?.blockReason || ''
    })
  }
};

// Gemini の思考設定。上から順に試し、400で「think」を含むエラーが返ったら次へ進む（最後は設定なし）
const THINK_CONFIGS = [{ thinkingBudget: 0 }, { thinkingLevel: 'minimal' }, { thinkingLevel: 'low' }, null];
const thinkIdx = {}; // モデル名 -> 通った設定の番号（サービスワーカーが生きている間だけ覚える）

async function getConfig() {
  const s = await chrome.storage.local.get(['provider', 'keys', 'models']);
  const provider = PROVIDERS[s.provider] ? s.provider : 'gemini';
  return {
    provider,
    key: (s.keys || {})[provider],
    model: (s.models || {})[provider] || PROVIDERS[provider].defaultModel
  };
}

// 「番号|テキスト」形式: JSONより出入力トークンが少ない
async function callLLM(texts, lang, ctx, gloss = [], round = 0) {
  const input = texts.map((t, i) => `${i + 1}|${t}`).join('\n');
  const totalChars = texts.reduce((n, t) => n + t.length, 0);
  let system =
    `Translate each numbered line into ${lang}. Reply with the same numbered lines ("n|translation"), one per line, nothing else. ` +
    'Lines are separate web/UI/document text fragments from one page, in reading order: use the neighbouring lines as context, keep each natural and concise; never merge or split lines. ' +
    'Leave URLs, numbers, code, identifiers, file names and brand/product names unchanged.';
  // ページの文脈（タイトルとサイト）。略語や専門語の訳が安定する。1行だけなので費用はほぼ増えない
  if (ctx) system += `\nPage: ${String(ctx).slice(0, 140)}.`;
  // 用語集は、この回の文に出てくる語だけを渡す（トークンの節約）
  const hay = texts.join('\n').toLowerCase();
  const terms = gloss.filter(([s]) => hay.includes(s.toLowerCase())).slice(0, 30);
  if (terms.length) system += '\nGlossary (always translate these terms exactly as given):\n' + terms.map(([s, d]) => `${s} = ${d}`).join('\n');
  const r = await request(system, input, Math.min(8192, 256 + totalChars * 2));
  stats.apiCalls++;
  stats.inTok += r.inTok; stats.outTok += r.outTok;
  recordUsage(r.inTok, r.outTok);

  const res = new Array(texts.length).fill(null);
  for (const line of r.text.split('\n')) {
    const m = line.match(/^\s*(\d+)\s*[|｜]\s?(.*)$/);
    if (m) { const i = Number(m[1]) - 1; if (i >= 0 && i < res.length) res[i] = m[2].trim(); }
  }
  // 1行も読み取れない＝形式違い・空応答・ブロック。黙って「完了」にせず、原因を画面に出す
  if (round >= 1 && res.every((v) => v == null)) {
    throw new Error(`翻訳結果を読み取れませんでした（終了理由: ${r.finish || '不明'}、応答: ${r.text.slice(0, 80) || '空'}）`);
  }
  const missing = res.map((v, i) => (v == null ? i : -1)).filter((i) => i >= 0);
  if (missing.length && round < 1) {          // 欠けた行だけ1回再試行
    const sub = await callLLM(missing.map((i) => texts[i]), lang, ctx, gloss, round + 1);
    missing.forEach((i, j) => (res[i] = sub[j]));
  }
  return res;
}

async function request(system, user, maxTokens) {
  const { provider, key, model } = await getConfig();
  if (!key) throw new Error('APIキーが未設定です（K-Translationのポップアップで設定してください）');
  const P = PROVIDERS[provider];
  let think = thinkIdx[model] || 0;

  for (let attempt = 0; ; attempt++) {
    const { url, init } = P.build(key, model, system, user, maxTokens, think);
    init.method = 'POST';
    await acquire(CONCURRENCY[provider] || 4);
    let res = null, netErr = null;
    try { res = await fetch(url, { ...init, signal: AbortSignal.timeout(30000) }); } catch (e) { netErr = e; } finally { release(); }

    if (res && res.ok) { thinkIdx[model] = think; recordLimits(provider, res.headers); return P.parse(await res.json()); }
    // 思考設定が合わないと「Request contains an invalid argument」とだけ返る（本文に thinking とは出ない）。
    // 400 なら設定を1つ進めて再送する。全部ダメなら通常のエラーとして扱う
    if (res && res.status === 400 && provider === 'gemini' && think < THINK_CONFIGS.length - 1) { think++; continue; }
    if (res && res.status === 429) await recordRateLimitHit(provider, res);
    const retryable = netErr || [429, 500, 502, 503, 529].includes(res.status);
    if (retryable && attempt < 4) {
      const ra = res ? Number(res.headers.get('retry-after')) : 0;
      await sleep((ra ? ra * 1000 : 800 * 2 ** attempt) + Math.random() * 300);
      continue;
    }
    if (netErr) throw new Error('通信エラー: ' + netErr.message);
    const hint = res.status === 404 ? '\n→ モデル名が古い可能性があります。K-Translationのポップアップを開いてモデルを選び直してください。' : '';
    throw new Error(`${provider} API error ${res.status}: ${(await res.text()).slice(0, 200)}${hint}`);
  }
}

// ---------- 使用量の記録（ポップアップに「直近1分のトークン」などを出すため） ----------
// ブラウザを閉じれば消える storage.session に、API 1回ごとの [時刻, 入力トークン, 出力トークン] を24時間分だけ残す
let usageChain = Promise.resolve(); // 並列の呼び出しで書き込みが競合しないよう、1つずつ順番に書く
function recordUsage(inTok, outTok) {
  usageChain = usageChain.then(async () => {
    const { usageLog = [] } = await chrome.storage.session.get('usageLog');
    const now = Date.now();
    const log = usageLog.filter((e) => now - e[0] < 24 * 3600 * 1000);
    log.push([now, inTok, outTok]);
    await chrome.storage.session.set({ usageLog: log });
  }).catch(() => { /* 記録に失敗しても翻訳は止めない */ });
}

// サービスが応答ヘッダーで教えてくれる上限（OpenAI・Claude）。Gemini は返さない
function recordLimits(provider, h) {
  const num = (k) => { const v = h.get(k); return v == null || v === '' ? null : Number(v); };
  let lim = null;
  if (provider === 'openai') {
    lim = { tpm: num('x-ratelimit-limit-tokens'), tpmLeft: num('x-ratelimit-remaining-tokens'),
            rpm: num('x-ratelimit-limit-requests'), rpmLeft: num('x-ratelimit-remaining-requests') };
  } else if (provider === 'anthropic') {
    lim = { tpm: num('anthropic-ratelimit-input-tokens-limit'), tpmLeft: num('anthropic-ratelimit-input-tokens-remaining'),
            otpm: num('anthropic-ratelimit-output-tokens-limit'), otpmLeft: num('anthropic-ratelimit-output-tokens-remaining'),
            rpm: num('anthropic-ratelimit-requests-limit'), rpmLeft: num('anthropic-ratelimit-requests-remaining') };
  }
  if (lim && Object.values(lim).some((v) => v != null)) {
    chrome.storage.session.set({ ['limits_' + provider]: { ...lim, ts: Date.now() } }).catch(() => {});
  }
}

// 429（制限に達した）のとき、どの制限か・何秒待てばよいかを控える（Gemini は本文に入っている）
async function recordRateLimitHit(provider, res) {
  let info = '', retry = res.headers.get('retry-after') || '';
  try {
    const j = await res.clone().json();
    const det = j.error?.details || [];
    const qf = det.find((d) => /QuotaFailure/.test(d['@type']));
    const ri = det.find((d) => /RetryInfo/.test(d['@type']));
    info = qf?.violations?.[0]?.quotaId || qf?.violations?.[0]?.description || j.error?.message || '';
    if (ri?.retryDelay) retry = ri.retryDelay;
  } catch { /* JSON でない応答 */ }
  chrome.storage.session.set({ last429: { provider, ts: Date.now(), info: String(info).slice(0, 120), retry: String(retry) } }).catch(() => {});
}

// 「このサイトを常に翻訳」: 許可済みサイトを開いたら自動で翻訳
chrome.tabs.onUpdated.addListener(async (tabId, info, tab) => {
  if (info.status !== 'complete' || !tab.url) return;
  let u;
  try { u = new URL(tab.url); } catch { return; }
  if (!/^https?:$/.test(u.protocol)) return;
  const s = await chrome.storage.local.get(['autoSites', 'lang', 'mode']);
  if (!(s.autoSites || {})[u.hostname]) return;
  if (!(await getConfig()).key) return;
  try {
    await chrome.scripting.executeScript({ target: { tabId }, files: ['shared.js', 'content.js'] });
    await chrome.tabs.sendMessage(tabId, { type: 'ct-translate', lang: s.lang || '日本語', mode: s.mode || 'replace' });
  } catch { /* 権限なし等は無視 */ }
});
