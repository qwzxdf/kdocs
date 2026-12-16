//! K-Study の画面（GPUI）。SQLite を読んで、時間・グラフ・目標・教材を見せる。
//! `kstudy-ui [--demo]`。`--demo` は、見た目の確認用の例データで開く。
//!
//! 見た目は Windows 11 の Fluent Design に寄せる: 中立の灰色、アクセントは 1 色だけ、
//! 角丸は 4px と 8px、線は薄く、文字は小さめ。OS のライト／ダークに合わせて切り替える。

// コンソールの窓を出さない（画面だけを出す）。
#![cfg_attr(windows, windows_subsystem = "windows")]

mod cloud;
mod data;
mod input;

use std::collections::HashMap;
use std::time::Duration;

use gpui::{
    AnyElement, Animation, AnimationExt, App, Entity, Bounds, ClipboardItem, Stateful, Context, Div, FontWeight, Hsla, IntoElement, Render, SharedString, Window, WindowAppearance,
    WindowBounds, WindowOptions, div, prelude::*, pulsating_between, px, rgb, size,
};
use gpui::Focusable as _;
use gpui_platform::application;
use kstudy_store::Store;

use data::{Overview, hm, hms};
use kstudy_sync::CompareRow;

/// 配色。Windows 11 の標準に合わせた値。
#[derive(Clone, Copy)]
struct Pal {
    bg: u32,
    surface: u32,
    stroke: u32,
    text: u32,
    sub: u32,
    accent: u32,
    sel: u32,
    hover: u32,
    track: u32,
    good: u32,
    bar_dim: u32,
    heat: [u32; 5],
}

const LIGHT: Pal = Pal {
    bg: 0xF3F3F3, surface: 0xFCFCFC, stroke: 0xE3E3E3, text: 0x1B1B1B, sub: 0x616161,
    accent: 0x0067C0, sel: 0xE6E6E6, hover: 0xEBEBEB, track: 0xE1E1E1, good: 0x0F7B0F, bar_dim: 0xA9CBEA,
    heat: [0xE9E9E9, 0xBBD7EF, 0x7BB0DE, 0x2F80C9, 0x005A9E],
};
const DARK: Pal = Pal {
    bg: 0x202020, surface: 0x2B2B2B, stroke: 0x3A3A3A, text: 0xF3F3F3, sub: 0xADADAD,
    accent: 0x60CDFF, sel: 0x323232, hover: 0x2A2A2A, track: 0x3D3D3D, good: 0x6CCB5F, bar_dim: 0x2C5F7C,
    heat: [0x2E2E2E, 0x1E4F6B, 0x2A7DA6, 0x3FAEDF, 0x60CDFF],
};

const FONT: &str = "Segoe UI Variable Text";
const ICON_FONT: &str = "Segoe MDL2 Assets";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Stats,
    Calendar,
    Goals,
    Materials,
    Friends,
    Chat,
    Settings,
}

/// （ページ、名前、Segoe MDL2 Assets のアイコン）
const PAGES: [(Page, &str, &str); 8] = [
    (Page::Home, "ホーム", "\u{E80F}"),
    (Page::Stats, "統計", "\u{E9D2}"),
    (Page::Calendar, "カレンダー", "\u{E787}"),
    (Page::Goals, "目標", "\u{E7C1}"),
    (Page::Materials, "教材", "\u{E8F1}"),
    (Page::Friends, "フレンド", "\u{E716}"),
    (Page::Chat, "チャット", "\u{E8BD}"),
    (Page::Settings, "設定", "\u{E713}"),
];

const STATS_TABS: [&str; 3] = ["概要", "活動", "プロジェクト"];

struct App2 {
    store: Store,
    page: Page,
    stats_tab: usize,
    overview: Overview,
    tz: i64,
    pal: Pal,
    /// データベースの場所。空なら例データ（`--demo`）で、通信はしない。
    db: String,
    cloud: cloud::Shared,
    /// 5 秒おきのタイマーの回数。フレンドの読み直し（30 秒）に使う。
    ticks: u32,
    /// Windows 起動時の自動起動に登録しているか（`reg` を呼ぶので、設定のページを開いたときだけ調べる）。
    autostart: bool,
    /// フレンドのページのタブ（0 一覧、1 比較）と、比べる日数（7 か 30）。
    friends_tab: usize,
    compare_days: i64,
    /// ホームの比較の期間（1 = 今日、7 = この 7 日間）。
    home_days: usize,
    /// 比較で見る数字（0 = 勉強時間、1 = 打鍵数）。
    metric: usize,
    /// カレンダーで見ている月（年、月）と、選んでいる日（1970-01-01 からの日数）。
    cal_month: (i32, u32),
    cal_sel: i64,
    /// 今日の打鍵数（保存済みの分。計測中の分は、`live` から足す）。
    today_keys: i64,
    /// 直近 7 日の打鍵数（古い順、最後が今日）。開発者モードの「自分」の行に使う。
    week_keys: Vec<i64>,
    /// いま計測中のセッション（常駐側が毎秒書く）。画面は毎秒読んで、数字を増やして見せる。
    live: Option<kstudy_tracker::Live>,
    /// 開発者モード: フレンドの表示を、仮のデータに差し替える（通信はしない）。
    dev_mode: bool,
    /// 開発者モードで見せる、仮のフレンドのデータ。
    dev_cloud: cloud::Shared,
    /// `--demo` で、計測中の見た目を出すための開始時刻。
    started: std::time::Instant,
    /// チャットの入力欄と、いま開いている相手（0 = まだ選んでいない）。
    chat_input: Entity<input::TextInput>,
    chat_peer: i64,
    /// 友達ごとに、どこまで読んだか（相手から届いたメッセージの id）。
    chat_read: std::collections::HashMap<i64, i64>,
}

/// 3 桁ごとにカンマを入れる（12345 → "12,345"）。
fn group_digits(n: i64) -> String {
    let s = n.max(0).to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn now_ms() -> i64 {
    kstudy_tracker::win::now_ms() as i64
}

impl App2 {
    fn reload(&mut self) {
        self.overview = data::load(&self.store, now_ms(), self.tz);
        let day = 86_400_000;
        let today = (now_ms() + self.tz).div_euclid(day);
        let from = (today - 6) * day - self.tz;
        let mut week = vec![0i64; 7];
        for (d, k) in self.store.daily_keys(from, from + 7 * day, self.tz).unwrap_or_default() {
            if let Some(i) = usize::try_from(d - (today - 6)).ok().filter(|i| *i < 7) {
                week[i] = k;
            }
        }
        self.today_keys = week[6];
        self.week_keys = week;
        self.sync_dev_me();
    }

    /// 今日と今週の始まり（UNIX ミリ秒）。フレンドの合計を、自分のタイムゾーンで数えてもらうため。
    fn range_starts(&self) -> (i64, i64) {
        let day = 86_400_000;
        let today = (now_ms() + self.tz).div_euclid(day);
        let start = |d: i64| d * day - self.tz;
        (start(today), start(today - data::weekday(today)))
    }

    /// 目標を、`delta_ms` だけ増減する（`min` 未満にはしない）。
    fn adjust_goal(&mut self, kind: &str, default_ms: i64, delta_ms: i64, min_ms: i64) {
        let cur = self.store.goal(kind).ok().flatten().map_or(default_ms, |g| g.target_ms);
        let next = (cur + delta_ms).max(min_ms);
        let _ = self.store.set_goal(&kstudy_store::Goal { kind: kind.into(), target_ms: next, deadline_ms: 0 });
        self.reload();
    }

    /// 計測中の状態を読み直す。`--demo` では、25 分から増えていく見本を出す。
    fn read_live(&mut self) {
        self.live = if self.db.is_empty() {
            let extra = self.started.elapsed().as_millis() as i64;
            Some(kstudy_tracker::Live { state: "active".into(), counted_ms: 25 * 60_000 + extra, keys: 2_600 + extra / 550 })
        } else {
            kstudy_tracker::read_live(now_ms())
        };
    }

    /// 表示に使うフレンドのデータ。開発者モードのときは、仮のもの。
    fn cloud_now(&self) -> cloud::Shared {
        if self.dev_mode { self.dev_cloud.clone() } else { self.cloud.clone() }
    }

    /// 通信に使うデータベースの場所。開発者モードのときは空にして、本物のサーバーには何も送らない。
    fn net_db(&self) -> String {
        if self.dev_mode { String::new() } else { self.db.clone() }
    }

    /// 仮のデータの「自分」の直近 7 日を、本物の記録に合わせる（友達だけが仮、という見え方にする）。
    fn sync_dev_me(&self) {
        if !self.dev_mode {
            return;
        }
        if let Ok(mut c) = self.dev_cloud.lock() {
            if let Some(me) = c.compare.iter_mut().find(|r| r.is_me) {
                let n = me.days.len();
                for (i, (_, ms)) in self.overview.week.iter().rev().take(7).enumerate() {
                    if n > i {
                        me.days[n - 1 - i] = *ms;
                    }
                }
                if me.keys.len() == n {
                    for (i, k) in self.week_keys.iter().rev().enumerate() {
                        if n > i {
                            me.keys[n - 1 - i] = *k;
                        }
                    }
                }
            }
        }
    }

    /// 未読があるか（その友達から届いた最新の id が、読んだ id より新しい）。
    fn unread(&self, peer: i64) -> bool {
        let c = self.cloud_now();
        let c = c.lock().unwrap();
        c.summary.iter().any(|s| s.user_id == peer && s.last_id > self.chat_read.get(&peer).copied().unwrap_or(0))
    }

    fn any_unread(&self) -> bool {
        let ids: Vec<i64> = self.cloud_now().lock().unwrap().summary.iter().map(|s| s.user_id).collect();
        ids.into_iter().any(|id| self.unread(id))
    }

    /// 開いている会話を「読んだ」ことにして、覚えておく。
    fn mark_read(&mut self) {
        if self.page != Page::Chat || self.chat_peer == 0 {
            return;
        }
        let latest = self
            .cloud_now()
            .lock()
            .unwrap()
            .threads
            .get(&self.chat_peer)
            .and_then(|t| t.iter().filter(|m| !m.from_me).map(|m| m.id).max())
            .unwrap_or(0);
        if latest > self.chat_read.get(&self.chat_peer).copied().unwrap_or(0) {
            self.chat_read.insert(self.chat_peer, latest);
            if !self.dev_mode && !self.db.is_empty() {
                let v: Vec<String> = self.chat_read.iter().map(|(k, v)| format!("{k}:{v}")).collect();
                let _ = self.store.set_setting("chat_read", &v.join(";"));
            }
        }
    }

    /// 会話を開く（相手を選ぶ）。
    fn open_chat(&mut self, peer: i64) {
        self.chat_peer = peer;
        self.refresh_chat();
        self.mark_read();
    }

    fn refresh_chat(&self) {
        if !self.db.is_empty() && !self.dev_mode {
            cloud::chat_refresh(self.db.clone(), self.cloud.clone(), self.chat_peer);
        }
    }

    /// 入力欄の文を送る。
    fn send_chat(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.chat_peer == 0 {
            return;
        }
        let text = self.chat_input.update(cx, |i, cx| i.take_text(window, cx));
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let text: String = text.chars().take(500).collect();
        if self.dev_mode || self.db.is_empty() {
            cloud::dev_chat_send(self.cloud_now(), self.chat_peer, text);
        } else {
            cloud::chat_send(self.db.clone(), self.cloud.clone(), self.chat_peer, text);
        }
        cx.notify();
    }

    /// チャットの画面: 友達を選んで、会話を見て、送る。
    fn chat(&mut self, cx: &mut Context<Self>) -> Div {
        let p = self.pal;
        let c = self.cloud_now().lock().map(|g| g.clone()).unwrap();
        let mut page = div().flex().flex_col().gap_3().child(self.title("チャット", "友達とだけ、やりとりできます（1 通 500 文字まで）"));
        if !matches!(c.phase, cloud::Phase::LoggedIn) {
            return page.child(card(p).child(t("フレンドのページでログインすると、友達とチャットできます", 13.0, p.sub)));
        }
        if c.friends.is_empty() {
            return page.child(card(p).child(t("友達を追加すると、ここでチャットできます", 13.0, p.sub)));
        }
        if self.chat_peer == 0 || !c.friends.iter().any(|f| f.user_id == self.chat_peer) {
            self.chat_peer = c.friends[0].user_id;
        }
        // 友達の選択（未読があれば、点を付ける）
        let mut chips = div().flex().flex_wrap().gap_2();
        for f in &c.friends {
            let id = f.user_id;
            let on = id == self.chat_peer;
            let mut chip = div()
                .id(SharedString::from(format!("chat-peer-{id}")))
                .cursor_pointer().flex().items_center().gap_2().px_3().h(px(28.0)).rounded_md().border_1()
                .border_color(rgb(if on { p.accent } else { p.stroke }))
                .bg(rgb(if on { p.sel } else { p.surface }))
                .hover(move |s| s.bg(rgb(p.hover)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_chat(id);
                    { let h = this.chat_input.read(cx).focus_handle(cx); window.focus(&h, cx); }
                    cx.notify();
                }))
                .child(t(f.name.clone(), 12.5, p.text));
            if self.unread(id) && !on {
                chip = chip.child(div().size(px(7.0)).rounded_full().bg(rgb(p.accent)));
            }
            chips = chips.child(chip);
        }
        page = page.child(chips);

        // 会話（新しい側の 60 通）
        let thread = c.threads.get(&self.chat_peer).cloned().unwrap_or_default();
        let skip = thread.len().saturating_sub(60);
        let mut list = div().flex().flex_col().gap_2().p_3().min_h(px(240.0));
        if thread.is_empty() {
            list = list.child(t("まだメッセージはありません", 12.0, p.sub));
        }
        for m in thread.iter().skip(skip) {
            let bubble = div()
                .max_w(px(420.0)).px_3().py_2().rounded_lg().text_size(px(13.0))
                .bg(rgb(if m.from_me { p.accent } else { p.sel }))
                .text_color(rgb(if m.from_me { p.bg } else { p.text }))
                .child(m.body.clone());
            list = list.child(div().flex().when(m.from_me, |d| d.justify_end()).child(bubble));
        }
        page = page.child(group(p).child(list));

        // 入力欄と送信ボタン
        let line = div().flex().items_center().gap_2()
            .child(
                div().flex_1().min_w(px(0.0)).px_3().py(px(6.0)).rounded_md().border_1().border_color(rgb(p.stroke)).bg(rgb(p.surface))
                    .child(self.chat_input.clone()),
            )
            .child(button(p, "chat-send", "送信", true).on_click(cx.listener(|this, _, window, cx| {
                this.send_chat(window, cx);
                { let h = this.chat_input.read(cx).focus_handle(cx); window.focus(&h, cx); }
            })));
        page = page.child(line);
        if !c.message.is_empty() {
            page = page.child(t(c.message.clone(), 12.0, p.sub));
        }
        page
    }

    /// 開発者モード: 仮の友達が「いま勉強している」ように、毎秒、時間と打鍵数を増やす。
    fn simulate_dev_friends(&self) {
        if !self.dev_mode {
            return;
        }
        let tick = self.ticks as i64;
        if let Ok(mut c) = self.dev_cloud.lock() {
            for f in c.friends.iter_mut() {
                if f.name == "ren" && tick % 25 == 0 {
                    f.state = if f.state == "active" { "thinking".into() } else { "active".into() };
                }
                if f.state == "active" {
                    f.today_ms += 1000;
                    f.today_keys += 2 + (tick * 7 + f.user_id) % 4;
                } else if f.state == "thinking" {
                    f.today_ms += 1000;
                }
            }
        }
    }

    /// 計測中の打鍵数。
    fn live_keys(&self) -> i64 {
        self.live.as_ref().map_or(0, |l| l.keys)
    }

    /// 比較の数字の見せ方: 時間なら「1時間30分」、打鍵なら「12,345 打鍵」。
    fn fmt_metric(&self, v: i64) -> String {
        if self.metric == 1 { format!("{} 打鍵", group_digits(v)) } else { hm(v) }
    }

    /// 比較で見る数字の列（日ごと）。
    fn series<'a>(&self, r: &'a CompareRow) -> &'a [i64] {
        if self.metric == 1 { &r.keys } else { &r.days }
    }

    /// 計測中の分（比較の「自分」に足す）。
    fn live_metric(&self) -> i64 {
        if self.metric == 1 { self.live_keys() } else { self.live_ms() }
    }

    /// 計測中なら、その時間（ミリ秒）。止まっているときは 0。
    fn live_ms(&self) -> i64 {
        self.live.as_ref().map_or(0, |l| l.counted_ms)
    }

    /// 比べる画面のデータを読み直す。最初の日は「今日から数えて `compare_days` 日前」の 0 時。
    fn refresh_compare(&self) {
        if self.db.is_empty() || self.dev_mode {
            return;
        }
        let day = 86_400_000;
        let today = (now_ms() + self.tz).div_euclid(day);
        // 今日・7 日・30 日のどれでも使えるよう、いつも 30 日ぶんを取る（見せるときに、新しい側から切る）
        let from = (today - 29) * day - self.tz;
        cloud::refresh_compare(self.db.clone(), self.cloud.clone(), from, 30);
    }

    fn refresh_friends(&self) {
        if self.db.is_empty() || self.dev_mode {
            return;
        }
        let (today, week) = self.range_starts();
        cloud::refresh(self.db.clone(), self.cloud.clone(), today, week);
    }
}

/// 「−  値  ＋」の部品。設定や目標の数字を、キーボードなしで変える。
fn stepper(p: Pal, id: &str, value: String) -> (Stateful<Div>, Div, Stateful<Div>) {
    let small = |sid: String, label: &str| {
        div().id(SharedString::from(sid)).cursor_pointer().size(px(24.0)).flex().items_center().justify_center()
            .rounded_md().border_1().border_color(rgb(p.stroke)).bg(rgb(p.surface)).text_size(px(14.0)).text_color(rgb(p.text))
            .hover(move |s| s.bg(rgb(p.hover))).child(label.to_string())
    };
    (small(format!("{id}-minus"), "−"), div().w(px(64.0)).flex().justify_center().text_size(px(13.0)).text_color(rgb(p.text)).child(value), small(format!("{id}-plus"), "＋"))
}

/// Fluent のボタン。主な操作は、アクセント色で塗る。
fn button(p: Pal, id: &str, label: &str, primary: bool) -> Stateful<Div> {
    div().id(SharedString::from(id.to_string())).cursor_pointer().px_3().h(px(28.0)).flex().items_center().rounded_md()
        .border_1().border_color(rgb(if primary { p.accent } else { p.stroke }))
        .bg(rgb(if primary { p.accent } else { p.surface }))
        .text_size(px(12.5))
        .text_color(rgb(if primary { p.bg } else { p.text }))
        .hover(move |s| s.opacity(0.85))
        .child(label.to_string())
}

fn t(s: impl Into<SharedString>, size_px: f32, color: u32) -> Div {
    div().text_size(px(size_px)).text_color(rgb(color)).child(s.into())
}

/// Fluent のカード: 薄い線と小さな角丸。影や色の帯は付けない。
fn card(p: Pal) -> Div {
    div().bg(rgb(p.surface)).border_1().border_color(rgb(p.stroke)).rounded_lg().p_4()
}

fn caption(p: Pal, s: &str) -> Div {
    t(s.to_string(), 12.0, p.sub)
}

/// 細い進み具合の線（Fluent の ProgressBar は 3px 前後）。
fn progress(p: Pal, ratio: f32, color: u32) -> Div {
    div().h(px(4.0)).w_full().rounded_full().bg(rgb(p.track))
        .child(div().h_full().w(gpui::relative(ratio.clamp(0.0, 1.0))).rounded_full().bg(rgb(color)))
}

/// 設定の 1 行（左に題と説明、右に値）。行をまとめて 1 つの枠に入れる。
fn row(p: Pal, title: &str, desc: &str, right: impl Into<SharedString>) -> Div {
    div().flex().items_center().justify_between().gap_4().px_4().py_3().border_b_1().border_color(rgb(p.stroke))
        .child(div().flex().flex_col().gap(px(2.0))
            .child(t(title.to_string(), 13.0, p.text))
            .child(if desc.is_empty() { div() } else { t(desc.to_string(), 12.0, p.sub) }))
        .child(t(right, 13.0, p.sub))
}

fn group(p: Pal) -> Div {
    div().flex().flex_col().bg(rgb(p.surface)).border_1().border_color(rgb(p.stroke)).rounded_lg().overflow_hidden()
}

impl Render for App2 {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.pal = match window.appearance() {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => DARK,
            _ => LIGHT,
        };
        let p = self.pal;
        self.chat_input.update(cx, |i, _| i.set_colors(rgb(p.text).into(), rgb(p.sub).into(), rgb(p.accent).into()));
        let unread_any = self.any_unread();

        let mut nav = div().flex().flex_col().gap(px(2.0)).w(px(172.0)).px_2().py_3().flex_none();
        nav = nav.child(div().px_3().pb_3().pt_1().child(t("K-Study", 14.0, p.text).font_weight(FontWeight::SEMIBOLD)));
        for (page, name, icon) in PAGES {
            let active = self.page == page;
            nav = nav.child(
                div()
                    .id(SharedString::from(format!("nav-{name}")))
                    .flex().items_center().gap_3().h(px(34.0)).px_2().rounded_md().cursor_pointer()
                    .bg(if active { rgb(p.sel) } else { rgb(p.bg) })
                    .hover(move |s| s.bg(rgb(if active { p.sel } else { p.hover })))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.page = page;
                        this.reload();
                        if page == Page::Chat {
                            let peer = this.chat_peer;
                            this.open_chat(peer);
                            { let h = this.chat_input.read(cx).focus_handle(cx); window.focus(&h, cx); }
                        }
                        if page == Page::Friends {
                            this.refresh_friends();
                            this.refresh_compare();
                        }
                        if page == Page::Settings && !this.db.is_empty() {
                            this.autostart = kstudy_tracker::autostart::is_enabled();
                        }
                        cx.notify();
                    }))
                    // 選んでいるページの目印（Fluent の NavigationView と同じ、左の細い棒）
                    .child(div().w(px(3.0)).h(px(14.0)).rounded_full().bg(if active { rgb(p.accent) } else { rgb(if active { p.sel } else { p.bg }) }))
                    .child(div().w(px(16.0)).font_family(ICON_FONT).text_size(px(13.0)).text_color(rgb(if active { p.accent } else { p.sub })).child(icon))
                    .child(t(name, 13.0, p.text))
                    .when(page == Page::Chat && unread_any && !active, |d| d.child(div().size(px(7.0)).rounded_full().bg(rgb(p.accent)))),
            );
        }

        let content = match self.page {
            Page::Home => self.home(cx),
            Page::Stats => self.stats(cx),
            Page::Calendar => self.calendar(cx),
            Page::Goals => self.goals(cx),
            Page::Materials => self.materials(cx),
            Page::Friends => self.friends(cx),
            Page::Chat => self.chat(cx),
            Page::Settings => self.settings(cx),
        };

        div().flex().size_full().bg(rgb(p.bg)).text_color(rgb(p.text)).font_family(FONT)
            .child(nav)
            .child(
                div().id("content").flex_1().overflow_y_scroll().pr_6().pl_2().py_5()
                    .child(div().flex().flex_col().gap_4().max_w(px(720.0)).child(content)),
            )
    }
}

impl App2 {
    fn title(&self, title: &str, sub: &str) -> Div {
        let p = self.pal;
        div().flex().flex_col().gap(px(2.0)).pb_1()
            .child(t(title.to_string(), 20.0, p.text).font_weight(FontWeight::SEMIBOLD))
            .child(if sub.is_empty() { div() } else { caption(p, sub) })
    }

    // ---- ホーム: 今日・連続・今週と、7 日の棒だけ。細かいものは「統計」に回す ----
    fn home(&self, _cx: &mut Context<Self>) -> Div {
        let (p, o) = (self.pal, &self.overview);
        // 保存済みの分に、いま計測中の分を足す（保存は、セッションが終わったときだけ）
        let live = self.live_ms();
        let counting = self.live.as_ref().is_some_and(|l| l.state != "idle");
        let today_ms = o.today_ms + live;
        let this_week_ms = o.this_week_ms + live;
        let ratio = if o.goal_ms > 0 { today_ms as f32 / o.goal_ms as f32 } else { 0.0 };
        let diff = this_week_ms - o.last_week_ms;
        let diff_text = if o.last_week_ms == 0 {
            "先週の記録なし".to_string()
        } else if diff >= 0 {
            format!("先週比 +{}", hm(diff))
        } else {
            format!("先週比 −{}", hm(-diff))
        };

        let badge = match self.live.as_ref().map(|l| l.state.as_str()) {
            Some("active") => Some(("入力中", p.good)),
            Some("thinking") => Some(("思考中", p.accent)),
            _ => None,
        };
        let mut head = div().flex().items_center().justify_between().child(caption(p, "今日"));
        if let Some((label, color)) = badge {
            head = head.child(
                div().flex().items_center().gap_2()
                    .child(
                        div().size(px(8.0)).rounded_full().bg(rgb(color)).with_animation(
                            "live-dot",
                            Animation::new(Duration::from_millis(1200)).repeat().with_easing(pulsating_between(0.25, 1.0)),
                            |el, v| el.opacity(v),
                        ),
                    )
                    .child(t(format!("計測中 · {label}"), 11.0, color)),
            );
        }
        let today = card(p).flex().flex_col().gap_2().flex_1()
            .child(head)
            // 計測中は秒まで出して、動いていることを見せる
            .child(t(if counting { hms(today_ms) } else { hm(today_ms) }, 30.0, p.text).font_weight(FontWeight::SEMIBOLD))
            .child(progress(p, ratio, if ratio >= 1.0 { p.good } else { p.accent }))
            .child(caption(p, &if o.goal_ms > 0 { format!("目標 {}（{}%）", hm(o.goal_ms), (ratio * 100.0) as i64) } else { "目標は未設定".to_string() }))
            .child(caption(p, &format!("今日の打鍵 {}", group_digits(self.today_keys + self.live_keys()))));
        let small = |label: &str, value: String, note: String, note_color: u32| {
            card(p).flex().flex_col().gap_1().w(px(150.0))
                .child(caption(p, label))
                .child(t(value, 20.0, p.text).font_weight(FontWeight::SEMIBOLD))
                .child(t(note, 12.0, note_color))
        };
        div().flex().flex_col().gap_4()
            .child(self.title("ホーム", "Visual Studio と VS Code で打った時間を、自動で数えています"))
            .child(div().flex().gap_3()
                .child(today)
                .child(small("連続", format!("{} 日", o.streak), "途切れさせない".into(), p.sub))
                .child(small("今週", hm(this_week_ms), diff_text, if diff >= 0 && o.last_week_ms > 0 { p.good } else { p.sub })))
            .child(self.home_friends())
            .child(self.bars())
            .child(self.home_compare(_cx))
    }

    /// ホームの「友達はいま」: 友達がいま勉強中か、今日の時間と打鍵数（10 秒おきに更新）。
    fn home_friends(&self) -> Div {
        let p = self.pal;
        let c = self.cloud_now().lock().map(|g| g.clone()).unwrap();
        let mut card_ = card(p).flex().flex_col().gap_2().child(caption(p, "友達はいま"));
        if c.friends.is_empty() {
            let hint = if matches!(c.phase, cloud::Phase::LoggedIn) { "友達を追加すると、いま勉強しているかが、ここに出ます" } else { "フレンドのページでログインすると、友達のいまが、ここに出ます" };
            return card_.child(t(hint, 12.0, p.sub));
        }
        // 勉強中の人を上に
        let mut friends = c.friends.clone();
        let rank = |s: &str| match s { "active" => 0, "thinking" => 1, "idle" => 2, _ => 3 };
        friends.sort_by_key(|f| rank(&f.state));
        for f in &friends {
            let (label, color) = match f.state.as_str() {
                "active" => ("入力中", p.good),
                "thinking" => ("思考中", 0xE5AA28), // 注目の黄
                "idle" => ("離席中", p.sub),
                _ => ("オフライン", p.sub),
            };
            let live = f.state == "active" || f.state == "thinking";
            let dot: AnyElement = if f.state == "active" {
                // 入力中の人は、点を点滅させる
                div().size(px(8.0)).rounded_full().bg(rgb(color)).with_animation(
                    SharedString::from(format!("fdot-{}", f.user_id)),
                    Animation::new(Duration::from_millis(1200)).repeat().with_easing(pulsating_between(0.3, 1.0)),
                    |el, v| el.opacity(v),
                ).into_any_element()
            } else {
                div().size(px(8.0)).rounded_full().bg(rgb(if live { color } else { p.track })).into_any_element()
            };
            card_ = card_.child(
                div().flex().items_center().gap_3()
                    .child(div().w(px(10.0)).flex().justify_center().child(dot))
                    .child(div().w(px(90.0)).text_size(px(13.0)).text_color(rgb(p.text)).child(f.name.clone()))
                    .child(div().w(px(70.0)).text_size(px(12.0)).text_color(rgb(color)).child(label))
                    .child(div().flex_1().flex().justify_end().gap_4()
                        .child(t(if f.today_ms > 0 { format!("今日 {}", hm(f.today_ms)) } else { "今日 —".to_string() }, 12.0, p.text))
                        .child(t(format!("{} 打鍵", group_digits(f.today_keys)), 12.0, p.sub))),
            );
        }
        card_
    }

    /// 友達との比較の行を作る: （名前、自分か、合計）。新しい側から `days` 日ぶんを足す。自分には、計測中の分も足す。
    fn compare_rows(&self, c: &cloud::Cloud, days: usize) -> Vec<(String, bool, i64)> {
        let mut rows: Vec<(String, bool, i64)> = c
            .compare
            .iter()
            .filter(|r| self.series(r).len() >= days)
            .map(|r| {
                let v = self.series(r);
                (r.name.clone(), r.is_me, v[v.len() - days..].iter().sum::<i64>() + if r.is_me { self.live_metric() } else { 0 })
            })
            .collect();
        rows.sort_by(|a, b| b.2.cmp(&a.2));
        rows
    }

    /// ホームに出す、友達との比較（今日 / この 7 日間）。ログインしていない・友達がいないときは、案内だけ。
    fn home_compare(&self, cx: &mut Context<Self>) -> Div {
        let p = self.pal;
        let c = self.cloud_now().lock().map(|g| g.clone()).unwrap();
        let rows = self.compare_rows(&c, self.home_days);
        let mut tabs = div().flex().items_center().gap_1();
        for (label, n) in [("今日", 1usize), ("7 日", 7)] {
            tabs = tabs.child(button(p, &format!("hc-{n}"), label, self.home_days == n).on_click(cx.listener(move |this, _, _, cx| {
                this.home_days = n;
                cx.notify();
            })));
        }
        let mut metric_tabs = div().flex().items_center().gap_1();
        for (label, m) in [("時間", 0usize), ("打鍵", 1)] {
            metric_tabs = metric_tabs.child(button(p, &format!("hm-{m}"), label, self.metric == m).on_click(cx.listener(move |this, _, _, cx| {
                this.metric = m;
                cx.notify();
            })));
        }
        let head = div().flex().items_center().justify_between()
            .child(caption(p, if self.home_days == 1 { "友達と比べる（今日）" } else { "友達と比べる（この 7 日間）" }))
            .child(div().flex().items_center().gap_3().child(metric_tabs).child(tabs));
        let mut card_ = card(p).flex().flex_col().gap_2().child(head);
        if rows.len() <= 1 {
            let hint = if matches!(c.phase, cloud::Phase::LoggedIn) { "友達を追加すると、ここで比べられます" } else { "フレンドのページでログインすると、ここで比べられます" };
            return card_.child(t(hint, 12.0, p.sub));
        }
        let max = rows.first().map_or(1, |r| r.2).max(1) as f32;
        for (i, (name, me, total)) in rows.iter().enumerate() {
            card_ = card_.child(
                div().flex().items_center().gap_3()
                    .child(div().w(px(14.0)).text_size(px(11.0)).text_color(rgb(p.sub)).child(format!("{}", i + 1)))
                    .child(div().w(px(84.0)).text_size(px(12.0)).text_color(rgb(if *me { p.accent } else { p.text })).child(name.clone()))
                    .child(div().flex_1().child(progress(p, *total as f32 / max, if *me { p.accent } else { p.bar_dim })))
                    .child(div().w(px(70.0)).flex().justify_end().text_size(px(12.0)).text_color(rgb(p.text)).child(self.fmt_metric(*total))),
            );
        }
        card_
    }

    fn bars(&self) -> Div {
        let (p, o) = (self.pal, &self.overview);
        let max = o.week.iter().map(|w| w.1).max().unwrap_or(0).max(1) as f32;
        let max = max.max((o.week.last().map_or(0, |w| w.1) + self.live_ms()) as f32);
        let names = ["月", "火", "水", "木", "金", "土", "日"];
        let mut cols = div().flex().items_end().gap_3().h(px(104.0));
        for (i, (wd, ms)) in o.week.iter().enumerate() {
            let is_today = i == o.week.len() - 1;
            let ms = &(*ms + if is_today { self.live_ms() } else { 0 });
            let h = (*ms as f32 / max * 62.0).max(2.0);
            cols = cols.child(
                div().flex().flex_col().items_center().justify_end().gap(px(3.0)).flex_1().h_full()
                    .child(t(if *ms > 0 { hm(*ms) } else { String::new() }, 10.0, p.sub))
                    .child(div().w(px(22.0)).h(px(h)).rounded_sm().bg(rgb(if is_today { p.accent } else { p.bar_dim })))
                    .child(t(names[*wd as usize].to_string(), 11.0, if is_today { p.text } else { p.sub })),
            );
        }
        card(p).flex().flex_col().gap_2().child(caption(p, "この 7 日間")).child(cols)
    }

    fn heatmap(&self) -> Div {
        let (p, o) = (self.pal, &self.overview);
        let mut cols = div().flex().gap(px(3.0));
        for week in &o.heat {
            let mut col = div().flex().flex_col().gap(px(3.0));
            for &ms in week {
                let color: Hsla = if ms < 0 { gpui::transparent_black() } else { rgb(p.heat[data::heat_level(ms)]).into() };
                col = col.child(div().size(px(13.0)).rounded_sm().bg(color));
            }
            cols = cols.child(col);
        }
        let mut legend = div().flex().items_center().gap(px(3.0)).child(t("少", 11.0, p.sub));
        for c in p.heat {
            legend = legend.child(div().size(px(10.0)).rounded_sm().bg(rgb(c)));
        }
        legend = legend.child(t("多", 11.0, p.sub));
        card(p).flex().flex_col().gap_3()
            .child(div().flex().justify_between().child(caption(p, "18 週間の記録")).child(legend))
            .child(cols)
    }

    fn project_list(&self) -> Div {
        let (p, o) = (self.pal, &self.overview);
        let max = o.projects.first().map_or(1, |x| x.1).max(1) as f32;
        let mut list = div().flex().flex_col().gap_3();
        if o.projects.is_empty() {
            list = list.child(caption(p, "まだプロジェクトの記録がありません"));
        }
        for (name, ms) in &o.projects {
            list = list.child(
                div().flex().items_center().gap_3()
                    .child(div().w(px(130.0)).text_size(px(13.0)).child(name.clone()))
                    .child(div().flex_1().child(progress(p, *ms as f32 / max, p.accent)))
                    .child(div().w(px(80.0)).text_size(px(12.0)).text_color(rgb(p.sub)).child(hm(*ms))),
            );
        }
        card(p).flex().flex_col().gap_3().child(caption(p, "プロジェクト別（30 日）")).child(list)
    }

    // ---- 統計: タブで「概要・活動・プロジェクト」に分けて、1 画面に詰めない ----
    fn stats(&self, cx: &mut Context<Self>) -> Div {
        let (p, o) = (self.pal, &self.overview);
        let mut tabs = div().flex().gap_5().border_b_1().border_color(rgb(p.stroke));
        for (i, name) in STATS_TABS.iter().enumerate() {
            let on = self.stats_tab == i;
            tabs = tabs.child(
                div().id(SharedString::from(format!("tab-{i}"))).cursor_pointer().pb_2().pt_1()
                    .border_b_2().border_color(if on { rgb(p.accent) } else { rgb(p.bg) })
                    .child(t(*name, 13.0, if on { p.text } else { p.sub }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.stats_tab = i;
                        cx.notify();
                    })),
            );
        }
        let body = match self.stats_tab {
            0 => {
                let stat = |label: &str, ms: i64| card(p).flex_1().flex().flex_col().gap_1().child(caption(p, label)).child(t(hm(ms), 20.0, p.text).font_weight(FontWeight::SEMIBOLD));
                div().flex().flex_col().gap_3()
                    .child(div().flex().gap_3().child(stat("これまでの合計", o.total_ms)).child(stat("今週", o.this_week_ms)).child(stat("先週", o.last_week_ms)))
                    .child(self.bars())
            }
            1 => div().flex().flex_col().gap_3().child(self.heatmap()),
            _ => div().flex().flex_col().gap_3().child(self.project_list()),
        };
        div().flex().flex_col().gap_3().child(self.title("統計", "")).child(tabs).child(body)
    }

    fn goals(&self, cx: &mut Context<Self>) -> Div {
        let (p, o) = (self.pal, &self.overview);
        let ratio = if o.goal_ms > 0 { o.today_ms as f32 / o.goal_ms as f32 } else { 0.0 };
        let wratio = if o.week_goal_ms > 0 { o.this_week_ms as f32 / o.week_goal_ms as f32 } else { 0.0 };
        let (dm, dv, dp) = stepper(p, "goal-d", if o.goal_ms > 0 { hm(o.goal_ms) } else { "未設定".into() });
        let (wm, wv, wp) = stepper(p, "goal-w", if o.week_goal_ms > 0 { hm(o.week_goal_ms) } else { "未設定".into() });
        let h = 3_600_000;
        div().flex().flex_col().gap_4()
            .child(self.title("目標", ""))
            .child(card(p).flex().flex_col().gap_2()
                .child(div().flex().justify_between().items_center()
                    .child(caption(p, "1 日の目標"))
                    .child(div().flex().items_center().gap_1()
                        .child(dm.on_click(cx.listener(move |this, _, _, cx| { this.adjust_goal("daily", 0, -h / 4, h / 4); cx.notify(); })))
                        .child(dv)
                        .child(dp.on_click(cx.listener(move |this, _, _, cx| { this.adjust_goal("daily", 0, h / 4, h / 4); cx.notify(); })))))
                .child(progress(p, ratio, if ratio >= 1.0 { p.good } else { p.accent }))
                .child(caption(p, &format!("今日は {}（{}%）", hm(o.today_ms), (ratio * 100.0) as i64))))
            .child(card(p).flex().flex_col().gap_2()
                .child(div().flex().justify_between().items_center()
                    .child(caption(p, "週の目標"))
                    .child(div().flex().items_center().gap_1()
                        .child(wm.on_click(cx.listener(move |this, _, _, cx| { this.adjust_goal("weekly", 0, -h, h); cx.notify(); })))
                        .child(wv)
                        .child(wp.on_click(cx.listener(move |this, _, _, cx| { this.adjust_goal("weekly", 0, h, h); cx.notify(); })))))
                .child(progress(p, wratio, if wratio >= 1.0 { p.good } else { p.accent }))
                .child(caption(p, &format!("今週は {}（{}%）", hm(o.this_week_ms), (wratio * 100.0) as i64))))
    }

    fn materials(&self, cx: &mut Context<Self>) -> Div {
        let (p, o) = (self.pal, &self.overview);
        let mut list = group(p);
        if o.materials.is_empty() {
            list = list.child(row(p, "教材はまだありません", "名前をコピーして「クリップボードの名前で追加」", ""));
        }
        for m in &o.materials {
            let id = m.id;
            let ratio = if m.total > 0 { m.done as f32 / m.total as f32 } else { 0.0 };
            let (dm, dv, dpl) = stepper(p, &format!("done-{id}"), format!("{}", m.done));
            let (tm, tv, tpl) = stepper(p, &format!("total-{id}"), format!("{}", m.total));
            let (done, total) = (m.done, m.total);
            list = list.child(
                div().flex().flex_col().gap_2().px_4().py_3().border_b_1().border_color(rgb(p.stroke))
                    .child(div().flex().justify_between().items_center()
                        .child(div().flex().flex_col().child(t(m.name.clone(), 13.0, p.text)).child(caption(p, &m.category)))
                        .child(t(format!("{}%", (ratio * 100.0) as i64), 13.0, p.sub)))
                    .child(progress(p, ratio, p.accent))
                    .child(div().flex().items_center().justify_between()
                        .child(div().flex().items_center().gap_1().child(caption(p, "終わった量")))
                        .child(div().flex().items_center().gap_1()
                            .child(dm.on_click(cx.listener(move |this, _, _, cx| { let _ = this.store.set_material_done(id, (done - 5).max(0)); this.reload(); cx.notify(); })))
                            .child(dv)
                            .child(dpl.on_click(cx.listener(move |this, _, _, cx| { let _ = this.store.set_material_done(id, (done + 5).min(total.max(done + 5))); this.reload(); cx.notify(); })))))
                    .child(div().flex().items_center().justify_between()
                        .child(caption(p, "全体の量"))
                        .child(div().flex().items_center().gap_1()
                            .child(tm.on_click(cx.listener(move |this, _, _, cx| { let _ = this.store.set_material_total(id, (total - 10).max(0)); this.reload(); cx.notify(); })))
                            .child(tv)
                            .child(tpl.on_click(cx.listener(move |this, _, _, cx| { let _ = this.store.set_material_total(id, total + 10); this.reload(); cx.notify(); })))))
                    .child(div().flex().justify_end()
                        .child(button(p, &format!("del-{id}"), "削除", false).on_click(cx.listener(move |this, _, _, cx| { let _ = this.store.delete_material(id); this.reload(); cx.notify(); })))),
            );
        }
        div().flex().flex_col().gap_4()
            .child(self.title("教材", ""))
            .child(div().flex().gap_2().child(button(p, "add-material", "クリップボードの名前で追加", true).on_click(cx.listener(|this, _, _, cx| {
                let name = cx.read_from_clipboard().and_then(|i| i.text()).unwrap_or_default();
                let name = name.trim();
                if !name.is_empty() {
                    let _ = this.store.add_material(&name.chars().take(60).collect::<String>(), 100, "");
                    this.reload();
                }
                cx.notify();
            }))))
            .child(list)
    }

    fn friends(&self, cx: &mut Context<Self>) -> Div {
        let p = self.pal;
        let c = self.cloud_now().lock().map(|g| g.clone()).unwrap();
        let mut page = div().flex().flex_col().gap_4().child(self.title("フレンド", if self.dev_mode { "開発者モード: 仮の友達を表示しています（通信しません）" } else { "" }));
        let note = |text: String| if text.is_empty() { div() } else { t(text, 12.0, p.sub) };

        match &c.phase {
            cloud::Phase::LoggedOut => {
                page = page
                    .child(group(p).child(
                        div().flex().items_center().justify_between().gap_4().px_4().py_3()
                            .child(div().flex().flex_col().gap(px(2.0))
                                .child(t("ログインしていません", 13.0, p.text))
                                .child(caption(p, "GitHub でログインすると、招待コードで友達を追加できます")))
                            .child(button(p, "login", "GitHub でログイン", true).on_click(cx.listener(|this, _, _, cx| {
                                cloud::login(this.net_db(), this.cloud_now());
                                cx.notify();
                            }))),
                    ))
                    .child(note(c.message.clone()));
            }
            cloud::Phase::Waiting { user_code, uri } => {
                page = page.child(card(p).flex().flex_col().gap_2()
                    .child(caption(p, "ブラウザで次のページを開き、コードを入力してください"))
                    .child(t(uri.clone(), 12.0, p.sub))
                    .child(t(user_code.clone(), 28.0, p.text).font_weight(FontWeight::SEMIBOLD))
                    .child(caption(p, "承認されると、自動でログインします")));
            }
            cloud::Phase::LoggedIn => {
                let mut tabs = div().flex().gap_5().border_b_1().border_color(rgb(p.stroke));
                for (i, name) in ["一覧", "比較"].iter().enumerate() {
                    let on = self.friends_tab == i;
                    tabs = tabs.child(
                        div().id(SharedString::from(format!("ftab-{i}"))).cursor_pointer().pb_2().pt_1()
                            .border_b_2().border_color(if on { rgb(p.accent) } else { rgb(p.bg) })
                            .child(t(*name, 13.0, if on { p.text } else { p.sub }))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.friends_tab = i;
                                if i == 1 {
                                    this.refresh_compare();
                                }
                                cx.notify();
                            })),
                    );
                }
                page = page.child(tabs);
                if self.friends_tab == 1 {
                    return page.child(self.compare_view(&c, cx));
                }
                let mut bar = div().flex().gap_2().flex_wrap()
                    .child(button(p, "make-invite", "招待コードを作る", true).on_click(cx.listener(|this, _, _, cx| {
                        cloud::make_invite(this.net_db(), this.cloud_now());
                        cx.notify();
                    })))
                    .child(button(p, "paste-code", "コードを貼り付けて追加", false).on_click(cx.listener(|this, _, _, cx| {
                        let code = cx.read_from_clipboard().and_then(|i| i.text()).unwrap_or_default();
                        if !code.trim().is_empty() {
                            cloud::accept(this.net_db(), this.cloud_now(), code);
                        }
                        cx.notify();
                    })))
                    .child(button(p, "refresh", "更新", false).on_click(cx.listener(|this, _, _, cx| {
                        this.refresh_friends();
                        cx.notify();
                    })))
                    .child(button(p, "logout", "ログアウト", false).on_click(cx.listener(|this, _, _, cx| {
                        cloud::logout(this.net_db(), this.cloud_now());
                        cx.notify();
                    })));
                if let Some(code) = c.invite.clone() {
                    bar = bar.child(
                        div().flex().items_center().gap_2().px_3().h(px(28.0)).rounded_md().bg(rgb(p.sel))
                            .child(t(code.clone(), 13.0, p.text).font_weight(FontWeight::SEMIBOLD))
                            .child(t("24 時間・1 回だけ", 11.0, p.sub))
                            .child(button(p, "copy-code", "コピー", false).on_click(cx.listener(move |_, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(code.clone()));
                            }))),
                    );
                }
                page = page.child(bar).child(note(c.message.clone()));

                if !c.requests.is_empty() {
                    let mut g = group(p);
                    for r in &c.requests {
                        let id = r.user_id;
                        g = g.child(
                            div().flex().items_center().justify_between().px_4().py_2().border_b_1().border_color(rgb(p.stroke))
                                .child(div().flex().flex_col().child(t(r.name.clone(), 13.0, p.text)).child(caption(p, "フレンドの申請")))
                                .child(button(p, &format!("approve-{id}"), "承認", true).on_click(cx.listener(move |this, _, _, cx| {
                                    let (today, week) = this.range_starts();
                                    cloud::approve(this.net_db(), this.cloud_now(), id, today, week);
                                    cx.notify();
                                }))),
                        );
                    }
                    page = page.child(caption(p, "届いている申請")).child(g);
                }

                let mut g = group(p);
                if c.friends.is_empty() {
                    g = g.child(row(p, "まだフレンドがいません", "招待コードを作って、友達に送ってください", ""));
                }
                for f in &c.friends {
                    let (dot, label) = match f.state.as_str() {
                        "active" => (p.good, "勉強中"),
                        "thinking" => (0xE5AA28, "思考中"),
                        "idle" => (p.sub, "休憩中"),
                        _ => (p.track, "オフライン"),
                    };
                    g = g.child(
                        div().flex().items_center().gap_3().px_4().py_3().border_b_1().border_color(rgb(p.stroke))
                            .child(div().size(px(8.0)).rounded_full().bg(rgb(dot)))
                            .child(div().flex().flex_col().flex_1()
                                .child(t(f.name.clone(), 13.0, p.text))
                                .child(caption(p, label)))
                            .child(div().flex().flex_col().items_end()
                                .child(t(hm(f.today_ms), 13.0, p.text))
                                .child(caption(p, &format!("今週 {}", hm(f.week_ms))))),
                    );
                }
                page = page.child(caption(p, "フレンド（今日の時間）")).child(g);
            }
        }
        page
    }

    /// 友達みんなと比べる画面: 合計の横棒と、毎日の濃さ（ヒートマップを人ごとに 1 行）。
    fn compare_view(&self, c: &cloud::Cloud, cx: &mut Context<Self>) -> Div {
        let p = self.pal;
        let days = self.compare_days as usize;
        let mut period = div().flex().items_center().gap_2();
        for (label, m) in [("時間", 0usize), ("打鍵数", 1)] {
            period = period.child(button(p, &format!("metric-{m}"), label, self.metric == m).on_click(cx.listener(move |this, _, _, cx| {
                this.metric = m;
                cx.notify();
            })));
        }
        period = period.child(div().w(px(12.0))).child(t("期間", 12.0, p.sub));
        for (label, n) in [("今日", 1i64), ("7 日", 7), ("30 日", 30)] {
            period = period.child(button(p, &format!("period-{n}"), label, self.compare_days == n).on_click(cx.listener(move |this, _, _, cx| {
                this.compare_days = n;
                this.refresh_compare();
                cx.notify();
            })));
        }
        // 取ってあるのは 30 日ぶん。見せる期間の分だけ、新しい側から切る
        let all = self.compare_rows(c, days);
        let mut rows: Vec<(&CompareRow, i64)> = Vec::new();
        for (name, me, total) in &all {
            if let Some(r) = c.compare.iter().find(|r| r.name == *name && r.is_me == *me) {
                rows.push((r, *total));
            }
        }
        let mut page = div().flex().flex_col().gap_4().child(period);
        if rows.len() <= 1 {
            let msg = if c.compare.is_empty() { "読み込んでいます…" } else { "フレンドを追加すると、ここで比べられます" };
            return page.child(group(p).child(row(p, msg, "", "")));
        }
        let max = rows.first().map_or(1, |r| r.1).max(1) as f32;

        // 合計: 順位つきの横棒。自分だけアクセント色
        let mut totals = group(p);
        for (i, (r, total)) in rows.iter().enumerate() {
            let name = if r.is_me { format!("{}（あなた）", r.name) } else { r.name.clone() };
            totals = totals.child(
                div().flex().items_center().gap_3().px_4().py_3().border_b_1().border_color(rgb(p.stroke))
                    .child(div().w(px(18.0)).text_size(px(12.0)).text_color(rgb(p.sub)).child(format!("{}", i + 1)))
                    .child(div().w(px(110.0)).text_size(px(13.0)).text_color(rgb(p.text)).child(name))
                    .child(div().flex_1().child(progress(p, *total as f32 / max, if r.is_me { p.accent } else { p.bar_dim })))
                    .child(div().w(px(84.0)).flex().justify_end().text_size(px(13.0)).text_color(rgb(p.text)).child(self.fmt_metric(*total))),
            );
        }
        page = page.child(caption(p, &if days == 1 { if self.metric == 1 { "今日の打鍵数".to_string() } else { "今日の合計".to_string() } } else if self.metric == 1 { format!("この {} 日間の打鍵数", days) } else { format!("この {} 日間の合計", days) })).child(totals);
        if days == 1 {
            return page;
        }

        // 毎日: 1 日 1 マス。濃いほど長く勉強した日
        let cell = if days <= 7 { 20.0 } else { 9.0 };
        let mut strips = group(p);
        for (r, _) in &rows {
            let mut cells = div().flex().gap(px(2.0));
            let v = self.series(r);
            let from = v.len() - days;
            for (i, &ms) in v[from..].iter().enumerate() {
                let ms = ms + if r.is_me && i == days - 1 { self.live_metric() } else { 0 };
                // 打鍵数は、1 分 100 打鍵として、時間の濃さの段階に換算する
                let ms = if self.metric == 1 { ms * 600 } else { ms };
                cells = cells.child(div().size(px(cell)).rounded_sm().bg(rgb(p.heat[data::heat_level(ms)])));
            }
            strips = strips.child(
                div().flex().items_center().gap_3().px_4().py_3().border_b_1().border_color(rgb(p.stroke))
                    .child(div().w(px(110.0)).text_size(px(13.0)).text_color(rgb(if r.is_me { p.accent } else { p.text })).child(r.name.clone()))
                    .child(cells),
            );
        }
        page = page.child(caption(p, "毎日の勉強（左が古い日、右が今日）")).child(strips);

        // 平均（勉強した日だけの平均ではなく、期間全体の 1 日あたり）
        let avg = |r: &CompareRow| { let v = self.series(r); v[v.len() - days..].iter().sum::<i64>() / days as i64 };
        let me = rows.iter().find(|r| r.0.is_me);
        if let Some((mine, _)) = me {
            let others: Vec<i64> = rows.iter().filter(|r| !r.0.is_me).map(|r| avg(r.0)).collect();
            if !others.is_empty() {
                let others_avg = others.iter().sum::<i64>() / others.len() as i64;
                page = page.child(caption(p, &format!("1 日あたり: あなた {} / 友達の平均 {}", self.fmt_metric(avg(mine)), self.fmt_metric(others_avg))));
            }
        }
        page
    }

    /// カレンダー: 月ごとの表に、日ごとの勉強時間を出す。日を押すと、その日のセッションが下に出る。
    fn calendar(&self, cx: &mut Context<Self>) -> Div {
        let p = self.pal;
        let day_ms = 86_400_000i64;
        let (y, m) = self.cal_month;
        let first = data::days_from_civil(y, m, 1);
        let len = data::month_len(y, m) as i64;
        let today = (now_ms() + self.tz).div_euclid(day_ms);
        let start = |d: i64| d * day_ms - self.tz;
        let totals = self.store.daily_totals(start(first), start(first + len), self.tz).unwrap_or_default();
        let keys = self.store.daily_keys(start(first), start(first + len), self.tz).unwrap_or_default();
        // 今日のセル: 保存済みの分に、計測中の分を足す
        let at = |d: i64| totals.iter().find(|t| t.day == d).map_or(0, |t| t.counted_ms) + if d == today { self.live_ms() } else { 0 };
        let keys_at = |d: i64| keys.iter().find(|k| k.0 == d).map_or(0, |k| k.1) + if d == today { self.live_keys() } else { 0 };

        let month_total: i64 = (first..first + len).map(at).sum();
        let days_studied = (first..first + len).filter(|d| at(*d) >= 60_000).count();
        let best = (first..first + len).map(|d| (at(d), d)).max().filter(|b| b.0 > 0);

        // 月の切り替え
        let nav = |id: &'static str, label: &'static str, delta: i32| {
            button(p, id, label, false).on_click(cx.listener(move |this, _, _, cx| {
                let (y, m) = this.cal_month;
                let idx = y * 12 + (m as i32 - 1) + delta;
                this.cal_month = (idx.div_euclid(12), (idx.rem_euclid(12) + 1) as u32);
                cx.notify();
            }))
        };
        let head = div().flex().items_center().justify_between()
            .child(div().flex().items_center().gap_3()
                .child(nav("cal-prev", "＜", -1))
                .child(t(format!("{} 年 {} 月", y, m), 16.0, p.text).font_weight(FontWeight::SEMIBOLD))
                .child(nav("cal-next", "＞", 1)))
            .child(button(p, "cal-today", "今日", false).on_click(cx.listener(move |this, _, _, cx| {
                let (y, m, _) = data::civil_from_days(today);
                this.cal_month = (y, m);
                this.cal_sel = today;
                cx.notify();
            })));

        // 月のまとめ
        let summary = div().flex().gap_3()
            .child(card(p).flex_1().flex().flex_col().gap_1().child(caption(p, "この月の合計")).child(t(hm(month_total), 18.0, p.text).font_weight(FontWeight::SEMIBOLD)))
            .child(card(p).flex_1().flex().flex_col().gap_1().child(caption(p, "勉強した日")).child(t(format!("{} 日", days_studied), 18.0, p.text).font_weight(FontWeight::SEMIBOLD)))
            .child(card(p).flex_1().flex().flex_col().gap_1().child(caption(p, "1 日あたり")).child(t(hm(if days_studied > 0 { month_total / days_studied as i64 } else { 0 }), 18.0, p.text).font_weight(FontWeight::SEMIBOLD)))
            .child(card(p).flex_1().flex().flex_col().gap_1().child(caption(p, "いちばん長い日"))
                .child(t(best.map_or("—".to_string(), |b| format!("{}日 {}", data::civil_from_days(b.1).2, hm(b.0))), 18.0, p.text).font_weight(FontWeight::SEMIBOLD)));

        // 曜日の見出し + 週ごとの行
        let mut grid = div().flex().flex_col().gap(px(4.0));
        let mut wk = div().flex().gap(px(4.0));
        for name in ["月", "火", "水", "木", "金", "土", "日"] {
            wk = wk.child(div().flex_1().min_w(px(0.0)).p_2().border_1().border_color(rgb(p.surface)).flex().justify_center().child(t(name, 11.0, p.sub)));
        }
        grid = grid.child(wk);
        let lead = data::weekday(first);
        let cells = lead + len;
        let rows = (cells + 6) / 7;
        for r in 0..rows {
            let mut line = div().flex().gap(px(4.0));
            for c in 0..7 {
                let idx = r * 7 + c;
                let d = first + idx - lead;
                if idx < lead || idx >= cells {
                    line = line.child(div().flex_1().min_w(px(0.0)).h(px(64.0)).p_2().border_1().border_color(rgb(p.surface)));
                    continue;
                }
                let ms = at(d);
                let selected = d == self.cal_sel;
                let border = if selected { p.accent } else if d == today { p.sub } else { p.stroke };
                let mut cell = div().id(SharedString::from(format!("day-{d}"))).flex_1().min_w(px(0.0)).overflow_hidden().h(px(64.0)).cursor_pointer()
                    .flex().flex_col().justify_between().p_2().rounded_md()
                    .bg(rgb(p.surface)).border_1().border_color(rgb(border))
                    .child(div().flex().justify_between()
                        .child(t(format!("{}", data::civil_from_days(d).2), 11.0, if d == today { p.accent } else { p.sub }))
                        .child(if ms > 0 { t(hm(ms), 11.0, p.text) } else { div() }))
                    // 色の帯: 長く勉強した日ほど濃い
                    .child(div().h(px(5.0)).w_full().rounded_full().bg(rgb(p.heat[data::heat_level(ms)])))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.cal_sel = d;
                        cx.notify();
                    }));
                if selected {
                    cell = cell.border_2();
                }
                line = line.child(cell);
            }
            grid = grid.child(line);
        }

        // 選んだ日の詳しい中身
        let sel = self.cal_sel;
        let sessions = self.store.sessions_between(start(sel), start(sel + 1)).unwrap_or_default();
        let (_, sm, sd) = data::civil_from_days(sel);
        let clock = |ms: i64| {
            let t = (ms + self.tz).rem_euclid(day_ms) / 60_000;
            format!("{:02}:{:02}", t / 60, t % 60)
        };
        let mut detail = group(p);
        if sessions.is_empty() {
            detail = detail.child(row(p, "この日の記録はありません", "", ""));
        }
        for s in &sessions {
            let project = if s.project.is_empty() { "（プロジェクト名なし）".to_string() } else { s.project.clone() };
            let sub = format!("{}〜{}　{}", clock(s.start_ms), clock(s.end_ms), if s.keys > 0 { format!("打鍵 {}", group_digits(s.keys)) } else { String::new() });
            detail = detail.child(row(p, &project, &sub, hm(s.counted_ms)));
        }
        let day_total = at(sel);
        let day_title = format!("{} 月 {} 日　合計 {}　打鍵 {}", sm, sd, hm(day_total), group_digits(keys_at(sel)));

        div().flex().flex_col().gap_4()
            .child(self.title("カレンダー", "日ごとの勉強時間です。日を押すと、その日の中身が出ます"))
            .child(head)
            .child(summary)
            .child(card(p).child(grid))
            .child(caption(p, &day_title))
            .child(detail)
    }

    fn settings(&self, cx: &mut Context<Self>) -> Div {
        let p = self.pal;
        // 計測のしきい値（入力中・思考中・余白・AI の倍率）は、固定。画面からは変えられない。
        div().flex().flex_col().gap_4()
            .child(self.title("設定", ""))
            .child(caption(p, "起動"))
            .child(group(p).child(
                div().flex().items_center().justify_between().gap_4().px_4().py_3()
                    .child(div().flex().flex_col().gap(px(2.0))
                        .child(t("Windows 起動時に自動で始める", 13.0, p.text))
                        .child(caption(p, "画面は出さずに、右下のアイコンで裏で計測します。アイコンを押すと画面が開きます")))
                    .child(button(p, "autostart", if self.autostart { "オン" } else { "オフ" }, self.autostart)
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.db.is_empty() {
                                return;
                            }
                            let on = !this.autostart;
                            let done = if on {
                                kstudy_tracker::autostart::tray_exe().is_some_and(|exe| kstudy_tracker::autostart::enable(&exe))
                            } else {
                                kstudy_tracker::autostart::disable()
                            };
                            if done {
                                this.autostart = on;
                            }
                            cx.notify();
                        }))),
            ))
            .child(caption(p, "オンライン"))
            .child(group(p)
                .child(row(p, "サーバー", "", cloud::DEFAULT_SERVER))
                .child(row(p, "ログイン", "GitHub のデバイスフローを使います", "フレンドのページから")))
            .child(caption(p, "プライバシー"))
            .child(group(p)
                .child(row(p, "キー入力の内容", "入力があった時刻だけを使います", "記録しない")))
            .child(caption(p, "開発者"))
            .child(group(p).child(
                div().flex().items_center().justify_between().gap_4().px_4().py_3()
                    .child(div().flex().flex_col().gap(px(2.0))
                        .child(t("開発者モード", 13.0, p.text))
                        .child(caption(p, "フレンドの表示を、仮の友達（mika・ren・sota）に差し替えます。通信はしません。自分の記録は、そのままです")))
                    .child(button(p, "devmode", if self.dev_mode { "オン" } else { "オフ" }, self.dev_mode)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dev_mode = !this.dev_mode;
                            if !this.db.is_empty() {
                                let _ = this.store.set_setting("dev_mode", if this.dev_mode { "1" } else { "0" });
                            }
                            this.sync_dev_me();
                            if !this.dev_mode {
                                // 本物に戻すとき: 本物のデータを読み直す
                                this.refresh_friends();
                                this.refresh_compare();
                            }
                            cx.notify();
                        }))),
            ))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let demo = args.iter().any(|a| a == "--demo");
    // 見た目の確認用: `--page 0〜7`（ホーム・統計・カレンダー・目標・教材・フレンド・チャット・設定）、`--tab 0〜2`（統計のタブ）
    let arg_num = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<usize>().ok());
    let start_page = PAGES.get(arg_num("--page").unwrap_or(0)).map_or(Page::Home, |x| x.0);
    let start_tab = arg_num("--tab").unwrap_or(0).min(2);
    let start_ftab = arg_num("--ftab").unwrap_or(0).min(1); // フレンドのタブ（0 一覧、1 比較）
    let start_days = match arg_num("--days") { Some(1) => 1, Some(30) => 30, _ => 7 };
    let start_sel_back = arg_num("--sel").unwrap_or(0) as i64; // 見た目の確認用: カレンダーで、今日から何日前を選ぶか
    let win_height = arg_num("--height").unwrap_or(620) as f32; // 見た目の確認用: 窓の高さ
    let tz = kstudy_tracker::win::tz_offset_ms();
    let db_path = if demo { String::new() } else { kstudy_tracker::default_db_path() };
    let store = if demo { data::demo_store(now_ms(), tz) } else { Store::open(&db_path).expect("データベースを開けません") };
    let start_dev = demo || store.setting("dev_mode").ok().flatten().as_deref() == Some("1");
    let cloud_state = if demo { cloud::demo() } else { cloud::new_shared(&db_path) };

    // 常駐側が動いていなければ起動する（すでに動いていれば、向こうが自分で終わる）。
    if !demo {
        if let Some(exe) = kstudy_tracker::autostart::tray_exe() {
            let _ = std::process::Command::new(exe).spawn();
        }
    }

    application().run(move |cx: &mut App| {
        input::bind_keys(cx);
        let bounds = Bounds::centered(None, size(px(940.0), px(win_height)), cx);
        let store = store;
        cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() },
            move |window, cx| {
                let chat_input = cx.new(|cx| input::TextInput::new(cx, "メッセージを入力（Enter で送信）", rgb(0x1B1B1B).into(), rgb(0x888888).into(), rgb(0x2E90E2).into()));
                let view = cx.new(|_| {
                    let mut app = App2 { overview: Overview::default(), store, page: start_page, stats_tab: start_tab, tz, pal: LIGHT, db: db_path.clone(), cloud: cloud_state.clone(), ticks: 0, autostart: false, friends_tab: start_ftab, compare_days: start_days, home_days: 7, metric: 0, cal_month: (0, 1), cal_sel: 0, today_keys: 0, week_keys: vec![0; 7], live: None, dev_mode: start_dev, dev_cloud: cloud::demo(), started: std::time::Instant::now(), chat_input: chat_input.clone(), chat_peer: 0, chat_read: HashMap::new() };
                    let today = (now_ms() + tz).div_euclid(86_400_000);
                    let (y, m, _) = data::civil_from_days(today);
                    app.cal_month = (y, m);
                    app.cal_sel = today - start_sel_back;
                    app.chat_read = app
                        .store
                        .setting("chat_read")
                        .ok()
                        .flatten()
                        .unwrap_or_default()
                        .split(';')
                        .filter_map(|kv| kv.split_once(':').and_then(|(k, v)| Some((k.parse().ok()?, v.parse().ok()?))))
                        .collect();
                    app.reload();
                    app.read_live();
                    app.refresh_compare();
                    app
                });
                // Enter で送信
                view.update(cx, |_, vcx| {
                    vcx.subscribe_in(&chat_input, window, |this: &mut App2, _, _: &input::Submit, window, cx| this.send_chat(window, cx)).detach();
                });
                // 1 秒おきに、計測中の分を読み直す。保存済みの分とフレンドは、5 秒・30 秒おき。
                let weak = view.downgrade();
                cx.spawn(async move |cx| loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    if weak.update(cx, |this, cx| {
                        this.read_live();
                        this.ticks += 1;
                        if this.ticks % 5 == 0 {
                            this.reload();
                        }
                        // ホームとフレンドの画面を開いている間は、友達の様子を 10 秒おき、比較を 30 秒おきに読み直す。
                        if matches!(this.page, Page::Friends | Page::Home) {
                            if this.ticks % 10 == 0 {
                                this.refresh_friends();
                            }
                            if this.ticks % 30 == 0 {
                                this.refresh_compare();
                            }
                        }
                        this.simulate_dev_friends();
                        // チャット: 画面を開いている間は 3 秒おき、それ以外は 30 秒おきに、新着を確かめる
                        if this.page == Page::Chat {
                            if this.ticks % 3 == 0 {
                                this.refresh_chat();
                            }
                            this.mark_read();
                        } else if this.ticks % 30 == 0 && !this.db.is_empty() && !this.dev_mode {
                            cloud::chat_summary(this.db.clone(), this.cloud.clone());
                        }
                        cx.notify();
                    }).is_err() {
                        break;
                    }
                })
                .detach();
                view
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
