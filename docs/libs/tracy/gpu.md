---
title: Tracy GPU 計測
tags:
  - 外部ライブラリ
  - プロファイラ
  - DirectX
---

# Tracy GPU 計測

<div class="page-badges" markdown>
<span class="rank rank-sometimes">たまに</span>
<span class="ver ver-11">C++11〜</span>
`#include <tracy/TracyD3D12.hpp>`
</div>

フレームが 16.6 ms を超えたとき最初に知りたいのは「CPU が遅いのか GPU が遅いのか」です。CPU 側にゾーンを置いて `Present` の前後を測っても、答えは出ません。描画命令は CPU がコマンドを積んだあとに GPU が実行します。CPU の線が短くても GPU は前のフレームの仕事でまだ忙しいかもしれません。逆に、CPU の線に長い `Present` が見えても、それが GPU 待ちなのか V-Sync 待ちなのかは、CPU の側からは分かりません。

Tracy は GPU 自身に時刻を書かせて、その結果を CPU のゾーンと同じタイムラインに並べて見せます。シャドウ マップに 1.2 ms、G バッファに 3.4 ms、ライティングに 2.1 ms、というようにパスごとの GPU の時間が、CPU のゾーンの真下に出ます。このページは D3D11 と D3D12 で、そのコンテキストとゾーンを作る手順を動く形で説明します。Vulkan と OpenGL はマニュアルの範囲で短く触れます。

!!! tip "ポイント"
    - GPU 計測は API ごとの<strong>コンテキスト</strong>を 1 つ作り描画の区間を <strong>GPU ゾーン</strong>で囲み、毎フレーム <strong>Collect</strong> で結果を取り出す
    - D3D11 は `TracyD3D11Context(device, devicecontext)`、D3D12 は `TracyD3D12Context(device, queue)`。D3D12 はキューごとに 1 つ作る
    - GPU ゾーンのマクロは、コンテキストを第 1 引数に取る。D3D12 はさらにコマンド リストを取りそのコマンド リストが記録中でなければならない
    - 結果は数フレーム遅れて届く。Collect を呼ぶ場所は Present の直後
    - CPU と GPU の時計は別物。D3D12 のコンテキストは較正つきだが、D3D11 は作成時に 1 回だけ合わせる
    - 計測結果はドライバーとハードウェアの質に左右される。極端な値が出たらまず疑う

マクロの名前と引数は公式マニュアルの「GPU profiling」と v0.15.0 のヘッダー（`TracyD3D11.hpp`、`TracyD3D12.hpp`）で確かめました。マニュアルは D3D11 のゾーンを `TracyD3D11Zone(name)`、収集を `TracyD3D11Collect` とコンテキストの引数なしで書いています。ヘッダーではどちらも第 1 引数に `ctx` を取ります。このページはヘッダーに合わせて書きます。コードは手元でコンパイルしていません。

## CPU と GPU のタイムライン {#timeline}

GPU は CPU とは別の時計で、別のタイミングに動きます。CPU がコマンドを記録して `ExecuteCommandLists` や `Present` を呼ぶと仕事は GPU のキューに積まれます。実行が始まるのはそのあとです。CPU は次のフレームの更新へ先に進みます。

<svg class="fig flow" viewBox="0 0 720 330" role="img" aria-label="CPU の線と GPU の線。GPU は少し遅れて同じ仕事を実行する"><defs><marker id="tgA" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">CPU が記録し、GPU があとで実行する</text><text x="14" y="56" text-anchor="start" style="font-size:12px;font-weight:400">時間</text><line x1="110" y1="52" x2="705" y2="52" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgA)"/><text x="14" y="100" text-anchor="start" style="font-size:12px;font-weight:600">CPU（ゲーム）</text><rect x="110" y="80" width="130" height="32" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="175.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Update</text><rect x="240" y="80" width="160" height="32" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="320.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">コマンドを記録</text><rect x="400" y="80" width="70" height="32" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><text x="435.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Submit</text><rect x="470" y="80" width="80" height="32" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="510.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Present</text><rect x="550" y="80" width="80" height="32" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="590.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Update</text><rect x="630" y="80" width="75" height="32" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="667.5" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">記録</text><text x="14" y="190" text-anchor="start" style="font-size:12px;font-weight:600">GPU</text><rect x="440" y="170" width="90" height="32" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><text x="485.0" y="186.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Shadow</text><rect x="530" y="170" width="110" height="32" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><text x="585.0" y="186.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">GBuffer</text><rect x="640" y="170" width="65" height="32" rx="6" fill="rgba(60,170,100,0.25)" stroke="#3caa64" stroke-width="1.6"/><text x="672.5" y="186.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Light</text><line x1="435" y1="112" x2="450" y2="168" stroke="currentColor" stroke-width="1.8" stroke-dasharray="5 3" marker-end="url(#tgA)"/><text x="332" y="144" text-anchor="middle" style="font-size:11px;font-weight:400">提出から実行まで遅れがある</text><text x="14" y="256" text-anchor="start" style="font-size:12px;font-weight:400">Tracy の画面では、GPU の線が CPU の線の下にずれて並ぶ。ずれの大きさが「CPU が先に進んだ分」。</text><text x="14" y="280" text-anchor="start" style="font-size:12px;font-weight:400">合わせ方がずれると（時計が合っていないと）、GPU の線が左右にずれて見えて、遅れが正しく読めない。</text><text x="14" y="310" text-anchor="start" style="font-size:12px;font-weight:400">GPU の結果は後から届く。Collect を呼んだ時点で、読めるものだけが Tracy に送られる。</text></svg>

Tracy の画面では GPU の線が、CPU の線の下に並びます。「提出（Submit）」の位置から、少し遅れて GPU のゾーンが始まります。この遅れはバグではありません。CPU が先行している量が見えているだけです。ただし、遅れが毎フレーム大きくなっていくなら GPU が間に合っていません。いずれ CPU が待たされます。

### 時刻の仕組み {#mechanism}

GPU の時間を測る仕組みは API 標準のタイムスタンプ クエリです。ゾーンの始まりと終わりで GPU が自分の時刻（チック）をバッファーに書き込みます。結果を CPU が読み戻して、チックの差に 1 チックの長さを掛けて時間にします。

<svg class="fig flow" viewBox="0 0 720 250" role="img" aria-label="GPU のゾーン 1 つ分の流れ（D3D12）"><defs><marker id="tgB" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">1 つの GPU ゾーンができるまで</text><rect x="14" y="70" width="132" height="80" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="80.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">TracyD3D12Zone</text><text x="80.0" y="110.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">コマンドに時刻の</text><text x="80.0" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">書き込みを記録</text><rect x="154" y="70" width="132" height="80" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="220.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">ExecuteCommandLists</text><text x="220.0" y="110.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">GPU が実行して</text><text x="220.0" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">時刻（チック）を書く</text><rect x="294" y="70" width="132" height="80" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="360.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">結果を読み戻す</text><text x="360.0" y="110.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">（クエリの結果を</text><text x="360.0" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">CPU が読める所へ）</text><rect x="434" y="70" width="132" height="80" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><text x="500.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">TracyD3D12Collect</text><text x="500.0" y="110.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">読めた分を</text><text x="500.0" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">Tracy に送る</text><rect x="574" y="70" width="132" height="80" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="640.0" y="96.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">ビューア</text><text x="640.0" y="110.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">GPU の線に</text><text x="640.0" y="124.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">ゾーンが出る</text><line x1="146" y1="110" x2="154" y2="110" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgB)"/><line x1="286" y1="110" x2="294" y2="110" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgB)"/><line x1="426" y1="110" x2="434" y2="110" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgB)"/><line x1="566" y1="110" x2="574" y2="110" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgB)"/><text x="14" y="190" text-anchor="start" style="font-size:12px;font-weight:400">時刻の単位は GPU のチック。Tracy は、キューの周波数からナノ秒に直して、CPU の時計と合わせる。</text><text x="14" y="214" text-anchor="start" style="font-size:12px;font-weight:400">黄色の Collect だけが、ゲームのコードに書く場所。毎フレーム呼んで、結果を取り出す。</text><text x="14" y="238" text-anchor="start" style="font-size:11px;font-weight:400">グレーの 2 つは GPU とドライバーの仕事で、書き込みと読み戻しは Tracy が裏で行う。</text></svg>

ゲームのコードに書くのはゾーンのマクロと Collect の 2 か所だけです。時刻の書き込みと読み戻しは Tracy が裏で行います。D3D12 の仕組みをヘッダー（v0.15.0）で読んだ範囲で補うと次の通りです。

- ゾーンのマクロはゾーンの始まりと終わりで、コマンド リストにタイムスタンプの書き込みを記録するオブジェクトを作る。スコープを抜けたときに終わりを記録する
- キューの `GetTimestampFrequency` で 1 チックの長さ（ナノ秒）を求める
- キューの `GetClockCalibration` で GPU の時刻と CPU の時刻を同時に取って、2 つの時計を対応づける
- `Collect` は結果が読み出せるぶんだけを取って、Tracy に送る。読めないものは次の機会に回す

D3D11 は `D3D11_QUERY_TIMESTAMP_DISJOINT` と `D3D11_QUERY_TIMESTAMP` を使います。「DISJOINT」は計測の間にクロックの周波数が変わるなどして、結果が信頼できない場合に真になります。Tracy はそのような結果を捨てて警告を出します（ヘッダーの動作です。マニュアルには書かれていません）。D3D11 と D3D12 の素のタイムスタンプ クエリは、このサイトの別のページで説明しています（[D3D11](../../directx/dx11/query-timing.md)、[D3D12](../../directx/dx12/query-timing.md)）。

## 時計のずれと較正 {#calibration}

CPU と GPU の時計は別のものです。この 2 つを対応づけないと GPU のゾーンを CPU の時間軸のどこに置けばよいか分かりません。マニュアルはこう説明しています。<strong>較正されたコンテキストを作らない限り CPU と GPU のタイマーは同期していないことがある。</strong>ただし較正つきのコンテキストが使えるかどうかは、API とハードウェアで限られます。較正のないコンテキストのずれはビューアー側の Options で補正できます。

<svg class="fig flow" viewBox="0 0 720 300" role="img" aria-label="時計のずれ（ドリフト）と、較正（キャリブレーション）"><defs><marker id="tgC" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">CPU と GPU の時計は、放っておくとずれる</text><text x="14" y="52" text-anchor="start" style="font-size:12px;font-weight:600">較正なし（最初に 1 回だけ合わせる）</text><line x1="60" y1="130" x2="330" y2="130" stroke="#94a3b8" stroke-width="2" opacity="1"/><text x="30" y="134" text-anchor="middle" style="font-size:11px;font-weight:400">CPU</text><line x1="60" y1="130" x2="330" y2="100" stroke="#dc4646" stroke-width="2" opacity="1"/><text x="30" y="100" text-anchor="middle" style="font-size:11px;font-weight:400">GPU</text><circle cx="60" cy="130" r="4" fill="#3caa64"/><text x="60" y="150" text-anchor="middle" style="font-size:11px;font-weight:400">最初に合わせる</text><text x="330" y="150" text-anchor="end" style="font-size:11px;font-weight:400">長いと、ずれていく</text><text x="390" y="52" text-anchor="start" style="font-size:12px;font-weight:600">較正あり（定期的に合わせ直す）</text><line x1="400" y1="130" x2="690" y2="130" stroke="#94a3b8" stroke-width="2" opacity="1"/><polyline points="400,130 450,120 480,130 530,120 560,130 610,120 640,130 690,122" fill="none" stroke="#dc4646" stroke-width="2"/><circle cx="480" cy="130" r="4" fill="#3caa64"/><circle cx="560" cy="130" r="4" fill="#3caa64"/><circle cx="640" cy="130" r="4" fill="#3caa64"/><text x="540" y="150" text-anchor="middle" style="font-size:11px;font-weight:400">合わせ直しのたびに戻る</text><text x="14" y="200" text-anchor="start" style="font-size:12px;font-weight:400">D3D12 のコンテキストは、いつも較正つき（マニュアル）。</text><text x="14" y="222" text-anchor="start" style="font-size:12px;font-weight:400">D3D11 は、このページで読んだ範囲では、コンテキストを作るときに 1 回合わせる作りだった（ヘッダー v0.15.0）。</text><text x="14" y="244" text-anchor="start" style="font-size:12px;font-weight:400">長いキャプチャで GPU の線がだんだんずれるときは、ビューアーの Options で、ずれを手で直す（後述）。</text><text x="14" y="280" text-anchor="start" style="font-size:11px;font-weight:400">図は模式図。実際のずれの大きさは機種で違い、資料に数字はない。</text></svg>

較正の仕方は API で違います。

- <strong>D3D12</strong>: コンテキストは、常に較正つきです（マニュアルの記述）
- <strong>Vulkan</strong>: `VK_EXT_calibrated_timestamps` 拡張を有効にして、`vkGetPhysicalDeviceCalibrateableTimeDomainsEXT` と `vkGetCalibratedTimestampsEXT` の関数ポインターを渡し、`TracyVkContext` の代わりに `TracyVkContextCalibrated` を使う
- <strong>OpenGL</strong>: 既定は較正なし。コンテキストを作るときに 1 回だけ合わせる。`TracyOpenGL.hpp` を取り込む前に `TRACY_OPENGL_AUTO_CALIBRATION` を定義すると、およそ 1 秒に 1 回、再較正する。ただし、これは `glGetInteger64v(GL_TIMESTAMP)` を呼び CPU と GPU の同期（パイプラインの停止）を起こす
- <strong>D3D11</strong>: マニュアルには、較正についての記述がない。v0.15.0 のヘッダーを読むとコンテキストを作るときにタイムスタンプを取って 1 回だけ合わせている。定期的な再較正は読んだ範囲には見当たらなかった。

長い計測で GPU の線がだんだんずれるときは、D3D11 や OpenGL のような較正なしのコンテキストを疑います。ビューアーの Options にある「GPU zones」のドロップダウンで、コンテキストごとにずれ（オフセット）を手で設定できます。「Auto」ボタンはずれを自動で測ります。ただし、マニュアルの脚注によればこれは「ずれは直線的」という仮定の上で、遅延の時間変化を計算して取り除くものです。結果が間違っていることもあります。

## GPU 計測の注意 {#caveat}

マニュアルは GPU の計測について「計測結果が当てにならなかったり間違っていたりすることがある」と、はっきり書いています。結果の質はグラフィックス ドライバーの出来とハードウェアのタイマーの実装に左右されます。Tracy はできるだけ信頼できるように工夫していますが、GPU とは信頼性が高くない API 呼び出しを通して話すしかありません。

マニュアルは Linux の例（Intel のドライバーが 64 ビットと言いながら、36 ビットの精度しかない。AMD の GPU で低電力モードに入るたびにタイムスタンプのレジスタがリセットされる）を挙げています。これらは Linux の話ですが、教訓は共通です。変な値（負の長さ桁違いに長い区間）が出たら、自分のコードより先にドライバーと GPU を疑います。違うドライバー、OS、ハードウェアで試すと改善することがあります。

D3D12 には動的な周波数制御による誤差があります。マニュアルは `ID3D12Device::SetStablePowerState()` を使うと正確に測れるが、速度を犠牲にすると述べています。開発者モードでない機械では呼ぶとデバイスが OS に取り除かれます。出荷版のコードには入れないでください。

## D3D11 のコンテキストとゾーン {#d3d11}

D3D11 のマクロはマニュアルでは、次のように紹介されています。`TracyD3D11.hpp` を取り込み `TracyD3D11Context(device, devicecontext)` で `TracyD3D11Ctx` を作ります。後始末は `TracyD3D11Destroy` です。GPU ゾーンは `TracyD3D11Zone` で色つきは `TracyD3D11ZoneC` です。結果は `TracyD3D11Collect` で集めます。置き場所はスワップ チェーンの `Present` の直後です。注意点は 2 つあります。<strong>D3D11 のコマンド リスト（遅延コンテキスト）は、サポートされていません。</strong>ゾーンは即時コンテキストで使います。もう 1 つは名前を付ける `TracyD3D11ContextName(ctx, name, size)` です。

### 準備 {#d3d11-setup}

```cpp
#include <d3d11.h>
#include <dxgi.h>
#include <wrl/client.h>

#include <tracy/Tracy.hpp>
#include <tracy/TracyD3D11.hpp>

using Microsoft::WRL::ComPtr;

// デバイスなどは、別の場所（DX11 のページの手順）で作ってある前提
ComPtr<ID3D11Device> g_device;
ComPtr<ID3D11DeviceContext> g_context;  // 即時コンテキスト
ComPtr<IDXGISwapChain> g_swap_chain;
TracyD3D11Ctx g_tracy_ctx = nullptr;     // Tracy が持つコンテキスト（ポインター）

void InitGpuProfiler() {
  // デバイスと「即時コンテキスト」を渡す。ここで GPU の時計と CPU の時計を 1 回合わせる
  g_tracy_ctx = TracyD3D11Context(g_device.Get(), g_context.Get());

  // ビューアーの GPU の線に出る名前。size は、終端を含まない文字数
  constexpr char kName[] = "Main D3D11";
  TracyD3D11ContextName(g_tracy_ctx, kName, sizeof(kName) - 1);
}

void ShutdownGpuProfiler() {
  TracyD3D11Destroy(g_tracy_ctx);  // デバイスを解放する前に呼ぶ（Tracy が AddRef しているため）
  g_tracy_ctx = nullptr;
}
```

`TracyD3D11Context` はデバイスと即時コンテキストに `AddRef` して、保持します（ヘッダーの動作）。`TracyD3D11Destroy` を呼ぶ前にデバイスを解放しても、デバイスは消えませんが終了処理の順序を意識しておくとリーク検出の警告を減らせます。名前の長さに終端の NUL を含めないのは、ほかの `size` つきの Tracy のマクロと同じ決まりです（マニュアルの「Handling text strings」）。

### 毎フレームの流れ {#d3d11-frame}

```cpp
void RenderFrame() {
  ZoneScopedN("RenderFrame");  // CPU のゾーン

  {
    ZoneScopedN("Shadow (CPU)");               // CPU 側の積む処理の時間
    TracyD3D11Zone(g_tracy_ctx, "Shadow");     // GPU 側の実行時間。スコープを抜けると終わりを記録する
    DrawShadowMaps();
  }
  {
    ZoneScopedN("GBuffer (CPU)");
    TracyD3D11Zone(g_tracy_ctx, "GBuffer");
    DrawGBuffer();
  }
  {
    ZoneScopedN("Lighting (CPU)");
    TracyD3D11Zone(g_tracy_ctx, "Lighting");
    DrawLighting();
  }

  g_swap_chain->Present(1, 0);
  TracyD3D11Collect(g_tracy_ctx);  // Present の直後。この時点で読めるぶんが Tracy に送られる
  FrameMark;                       // フレームの区切り
}
```

GPU ゾーンのマクロは直後のスコープの終わりまでを 1 つの区間にします。同じスコープに 2 つ以上置くと変数名が衝突します（マニュアルの「Multiple zones in one scope」）。そのときは、`TracyD3D11NamedZone` を使います。名前を付ける変数が第 2 引数です。ヘッダーの宣言は `TracyD3D11NamedZone(ctx, varname, name, active)` で `active` が偽ならそのゾーンは記録されません。

CPU のゾーンと GPU のゾーンを同じ名前にしない工夫も要ります。ビューアーでは検索や統計で名前が重なって、見分けにくくなるためです（筆者の勧めです）。上の例では CPU 側に「(CPU)」を付けました。

### 描画の順序と Collect {#d3d11-collect}

`TracyD3D11Collect` は GPU の仕事が終わるのを待ちません。そのとき読める結果だけを送ります。1 フレーム目の結果が 2〜3 フレーム後に届く、というのが普通です。GPU が忙しくて結果がなかなか返らないときは、読めるものが増えるまで GPU の線は空のまま続きます。待たない作りなのでフレームの速度はほとんど落ちません。

D3D11 の素のタイムスタンプ クエリの扱い（周波数の取得、リングバッファー）は[GPU Queries and Timing（D3D11）](../../directx/dx11/query-timing.md)で解説しています。Tracy は同じ仕組みを内部で使っています。

## D3D12 のコンテキストとゾーン {#d3d12}

D3D12 はキューごとにコンテキストを作ります。`TracyD3D12.hpp` を取り込み `TracyD3D12Context(device, queue)` で `TracyD3D12Ctx` を作り `TracyD3D12Destroy(ctx)` で片づけます。マニュアルによればキューは指定したデバイスから作ったもので、この時点でコマンド リストは要りません。種類（DIRECT、COMPUTE、COPY）は問われません。複数のコンテキストをそれぞれ別のキューで作れます。

<svg class="fig flow" viewBox="0 0 720 270" role="img" aria-label="キューごとにコンテキストを作る"><defs><marker id="tgD" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path d="M0,0 L9,4.5 L0,9 z" fill="currentColor"/></marker></defs><text x="14" y="22" class="fig-title">D3D12：1 つのキューに 1 つのコンテキスト</text><rect x="14" y="50" width="150" height="44" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="89.0" y="72.0" text-anchor="middle" dominant-baseline="central" style="font-size:13px;font-weight:600">ID3D12Device</text><rect x="230" y="50" width="160" height="44" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><text x="310.0" y="72.0" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">DIRECT キュー</text><line x1="164" y1="72" x2="230" y2="72" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgD)"/><rect x="450" y="50" width="240" height="44" rx="6" fill="rgba(229,170,40,0.28)" stroke="#e5aa28" stroke-width="1.6"/><text x="570.0" y="65.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">TracyD3D12Ctx（コンテキスト 0）</text><text x="570.0" y="79.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">ビューアーの線が 1 本できる</text><line x1="390" y1="72" x2="450" y2="72" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgD)"/><rect x="230" y="112" width="160" height="44" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="310.0" y="134.0" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">COMPUTE キュー</text><line x1="164" y1="72" x2="230" y2="134" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgD)"/><rect x="450" y="112" width="240" height="44" rx="6" fill="rgba(76,139,245,0.22)" stroke="#4c8bf5" stroke-width="1.6"/><text x="570.0" y="127.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">TracyD3D12Ctx（コンテキスト 1）</text><text x="570.0" y="141.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">ビューアーの線が 1 本できる</text><line x1="390" y1="134" x2="450" y2="134" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgD)"/><rect x="230" y="174" width="160" height="44" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="310.0" y="196.0" text-anchor="middle" dominant-baseline="central" style="font-size:12px;font-weight:600">COPY キュー</text><line x1="164" y1="72" x2="230" y2="196" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgD)"/><rect x="450" y="174" width="240" height="44" rx="6" fill="rgba(148,163,184,0.18)" stroke="#94a3b8" stroke-width="1.6"/><text x="570.0" y="189.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">TracyD3D12Ctx（コンテキスト 2）</text><text x="570.0" y="203.0" text-anchor="middle" dominant-baseline="central" style="font-size:11px;font-weight:600">ビューアーの線が 1 本できる</text><line x1="390" y1="196" x2="450" y2="196" stroke="currentColor" stroke-width="1.8" marker-end="url(#tgD)"/><text x="14" y="250" text-anchor="start" style="font-size:12px;font-weight:400">コンテキストの番号は 0〜255 の通し番号で、1 つのプロセスで 256 個まで（マニュアル）。</text><text x="14" y="232" text-anchor="start" style="font-size:11px;font-weight:400">※ 番号は作った順。図の 0, 1, 2 は例。キューの種類はマニュアルの範囲の「どの種類でもよい」を示す。</text></svg>

ゾーンは `TracyD3D12Zone(ctx, cmdList, name)` です。色つきは `TracyD3D12ZoneC(ctx, cmdList, name, color)` です。<strong>渡すコマンド リストは開いた（記録中の）状態でなければなりません。</strong>収集は `TracyD3D12Collect(ctx)` です。マニュアルは置く場所に「同期的な GPU 待ち（`ID3D12CommandQueue::Wait` など）のあと」と「`IDXGISwapChain::Present` のあと」を挙げています。名前は `TracyD3D12ContextName(ctx, name, size)` です。

### 準備 {#d3d12-setup}

```cpp
#include <d3d12.h>
#include <dxgi1_4.h>
#include <wrl/client.h>

#include <tracy/Tracy.hpp>
#include <tracy/TracyD3D12.hpp>

using Microsoft::WRL::ComPtr;

// デバイス・キュー・スワップ チェーンは、DX12 のページの手順で作ってある前提
ComPtr<ID3D12Device> g_device;
ComPtr<ID3D12CommandQueue> g_queue;      // DIRECT キュー
ComPtr<IDXGISwapChain3> g_swap_chain;
TracyD3D12Ctx g_tracy_ctx = nullptr;

void InitGpuProfiler() {
  // キューごとに 1 つ。コマンド リストは、まだ要らない
  g_tracy_ctx = TracyD3D12Context(g_device.Get(), g_queue.Get());

  constexpr char kName[] = "Direct Queue";
  TracyD3D12ContextName(g_tracy_ctx, kName, sizeof(kName) - 1);
}

void ShutdownGpuProfiler() {
  TracyD3D12Destroy(g_tracy_ctx);  // キューより先に壊す。GPU の完了を待ったあとに呼ぶ
  g_tracy_ctx = nullptr;
}
```

終了時は GPU が仕事を終えたことをフェンスで確かめてから `TracyD3D12Destroy` を呼びます。仕事が残っている間に壊すと書き込み先のクエリ領域を GPU が使っている最中に解放しかねません（筆者の注意です）。

### コマンド リストに GPU ゾーンを入れる {#d3d12-record}

```cpp
void RecordShadowPass(ID3D12GraphicsCommandList* cmd) {
  // cmd は Reset 済みで、まだ Close していない（開いた状態）
  TracyD3D12Zone(g_tracy_ctx, cmd, "Shadow");  // このスコープの間の GPU の時間が測られる
  SetShadowPipeline(cmd);
  DrawShadowCasters(cmd);
}  // ここでゾーンが閉じる。この時点で cmd は、まだ開いていなければならない

void RecordFrame(ID3D12GraphicsCommandList* cmd) {
  ZoneScopedN("RecordFrame");

  {
    TracyD3D12Zone(g_tracy_ctx, cmd, "Frame (GPU)");  // 外側のゾーン。入れ子にできる
    RecordShadowPass(cmd);
    RecordGBufferPass(cmd);
    RecordLightingPass(cmd);
  }

  cmd->Close();  // ゾーンのスコープを抜けたあとで閉じる
}
```

マニュアルが挙げる落とし穴が、ここにあります。`Close` のあとでゾーンのデストラクターが走ると、閉じたコマンド リストに命令を足すことになって、エラーです。そのため、ゾーンの外側に波括弧を足して、スコープを `Close` の前に終わらせます。上の例はこの規則を守っています。Vulkan のマニュアルの例（`vkEndCommandBuffer` のあとにゾーンが破棄される）が、同じ間違いを説明しています。

### 提出と Collect {#d3d12-submit}

```cpp
void SubmitAndPresent(ID3D12GraphicsCommandList* cmd) {
  ID3D12CommandList* lists[] = {cmd};
  g_queue->ExecuteCommandLists(1, lists);

  g_swap_chain->Present(1, 0);
  TracyD3D12Collect(g_tracy_ctx);  // Present のあと。読める結果だけを Tracy に送る
  FrameMark;
}

void WaitForGpu(ID3D12Fence* fence, UINT64 value, HANDLE event) {
  if (fence->GetCompletedValue() < value) {
    fence->SetEventOnCompletion(value, event);
    WaitForSingleObject(event, INFINITE);  // 同期的な待ち
    TracyD3D12Collect(g_tracy_ctx);        // 待ったあとにも、Collect を呼ぶ（マニュアルの推奨）
  }
}
```

`TracyD3D12Collect` は 1 つのスレッドだけが同時に実行できます。ほかのスレッドが実行している間は呼んでもすぐ戻ります（ヘッダーの動作）。毎フレーム呼ぶだけなら気にする必要はありません。

フェンスの待ちの直後に Collect を置くのは、待った時点で GPU の仕事が終わっているからです。結果の読み出しがすぐに成功します。コマンド キューとフェンスの使い方は、[ID3D12CommandQueue](../../directx/dx12/api/id3d12commandqueue.md)と[ID3D12Fence](../../directx/dx12/api/id3d12fence.md)のページにあります。

### 計測用に電力状態を固定する {#d3d12-stable}

GPU の周波数が動的に変わると、同じパスでもフレームごとに時間が揺れます。

```cpp
// 計測専用のビルドだけで有効にする。出荷版には入れない。
// 開発者モードでない機械では、デバイスが OS に取り除かれる（マニュアル）。
#if defined(MY_GPU_PROFILING)
g_device->SetStablePowerState(TRUE);  // GPU の周波数を固定する。性能は下がる
#endif
```

固定すると揺れは小さくなる代わりに全体の速度は下がります。「実際のゲームの速さ」ではなく、「パス同士の比較」に使います。`MY_GPU_PROFILING` はこのページの例のための仮の名前です。

## Vulkan と OpenGL {#vk-gl}

このサイトの DirectX の読者には中心ではありませんが、マニュアルの範囲を簡単に紹介します。

### OpenGL {#opengl}

`TracyOpenGL.hpp` を取り込み描画コンテキストごとに `TracyGpuContext` を宣言します（普通は 1 つです）。Tracy は 1 スレッドに 1 コンテキストで、コンテキストの移動がないことを前提にします。名前は `TracyGpuContextName(name, size)` です。ゾーンは `TracyGpuZone(name)`、色つきは `TracyGpuZoneC(name, color)` です。結果は定期的に `TracyGpuCollect` で集め置き場所は、バッファー交換（swap buffers）の直後です。

注意点が 3 つあります。OSX と iOS では OpenGL の計測は使えません。Nvidia のドライバーは 2 つの OpenGL コンテキストを同時に使うと、一貫した結果を出せません。`TracyGpuCollect` は数 µs かかる遅い処理です。

### Vulkan {#vulkan}

`TracyVulkan.hpp` を取り込み `TracyVkContext(physdev, device, queue, cmdbuf)` で `TracyVkCtx` を作ります。物理デバイス、論理デバイス、キュー、コマンド バッファーは互いに関係していなければなりません。キューはグラフィックスかコンピュートに対応し、コマンド バッファーは初期状態で、リセット可能なものです。後始末は `TracyVkDestroy(ctx)` です。ゾーンは `TracyVkZone(ctx, cmdbuf, name)`、収集は `TracyVkCollect(ctx, cmdbuf)` でコマンド バッファーは記録中で、レンダー パスの外にあることが条件です。複数のコンテキストを作れます。

Vulkan 1.2 の機能を使う `TracyVkContextHostCalibrated` と `TracyVkCollectHost`、シンボルを動的に読み込む `TRACY_VK_USE_SYMBOL_TABLE` もありますが、ここでは扱いません。

### そのほかの API {#other-apis}

マニュアルは Metal、OpenCL、CUDA、WebGPU、ROCm にも触れています。このページでは扱いません。

## ビューアーでの見方 {#viewer}

GPU のコンテキストはタイムラインの左の見出しで、水色のラベルになります。CPU のスレッドと同じようにゾーンが入れ子で並びます。マウスを重ねるクリックしてゾーンの情報を見る中ボタンでズームする、といった操作が CPU のゾーンと同じように使えます。D3D12 と Vulkan など複数のキューを持つコンテキストは、スレッドごとにも分かれて表示されます。

「Statistics」ウィンドウには、「GPU」のモードがあり GPU のゾーンを合計時間の順に並べられます。「Find zone」は GPU のゾーンにも使え GPU の実行時間のヒストグラムを描きます（ゾーンのグループ分けと、見つかったゾーンの一覧は CPU のゾーンのみ）。ビューアーの使い方は[Tracy ビューアーの見方](viewer.md)で詳しく説明します。

Options の「Draw GPU zones」で、GPU のゾーンの表示をまとめて切れます。ドロップダウンの「GPU zones」では、コンテキストごとに表示を切りずれを設定できます。

### 読み方の例 {#reading}

見る順番を筆者の例で示します。数字は説明用の仮のものです。

1. フレーム時間のグラフで、重いフレームを選ぶ（例：24 ms）
2. CPU の線を見る。更新と描画の記録が合計 6 ms なら CPU は間に合っている
3. GPU の線を見る。GBuffer が 3 ms、Lighting が 16 ms なら遅いのはライティングの GPU 側
4. Lighting の GPU ゾーンを「Find zone」で検索して、ヒストグラムを見る。毎フレーム 16 ms なのかたまたま重い 1 回なのかを分ける
5. 原因が絞れたら次の節の PIX と RenderDoc で、1 フレームの内訳を命令のレベルまで調べる

## PIX・RenderDoc との使い分け {#pix}

ここはマニュアルには書かれていません。筆者の整理です。

Tracy は <strong>長い時間の流れ</strong>を見る道具です。数百フレームを並べて重いフレームを探し、CPU と GPU と OS（コンテキスト スイッチ）を同じ時間軸で見られます。一方、Tracy の GPU ゾーンの粒度は、自分が置いた区間です。区間の中の個々のドローコールやリソースの状態までは見えません。

PIX と RenderDoc は <strong>1 フレームを深く調べる</strong>道具です。そのフレームのすべての命令とリソース、シェーダーを取り出して見られます。代わりに数百フレームの傾向や CPU 側の動きを同じ画面で追うのは苦手です。

実際の流れは、こうなります。まず Tracy で「どのフレームのどのパスが重いか」を見つけます。次に、PIX か RenderDoc で、そのパスの中身を調べます。使い方は[RenderDoc と PIX](../../vs/renderdoc-pix.md)と[GPU デバッグの流れ](../../vs/gpu-debug.md)にあります。

## よくあるミス {#mistakes}

??? failure "GPU の線が、まったく出ない"
    `TracyD3D12Collect`（または `TracyD3D11Collect`）を呼んでいません。ゾーンの記録だけでは結果は Tracy に送られません。`Present` の直後で毎フレーム呼びます。また、ゾーンのマクロやコンテキスト作成が、`TRACY_ENABLE` のない翻訳単位では空になっています。

??? failure "コマンド リストを閉じたあとにゾーンが破棄されて、エラーになる"
    `Close` と同じスコープにゾーンを置いています。ゾーンはスコープを抜けるときに終わりの時刻をコマンド リストへ記録します。ゾーンに入る波括弧を足して `Close` の前にスコープが終わるようにします。

??? failure "同じ関数で GPU ゾーンを 2 つ置いたら、コンパイルできない"
    `TracyD3D12Zone` などは同じ名前の変数を作ります。同じスコープに複数あると衝突します。波括弧で区切るか `TracyD3D12NamedZone`（変数名を引数に取る版）を使います。

??? failure "D3D11 で、遅延コンテキストの描画を測ろうとした"
    D3D11 のコマンド リストは、サポートされていません。ゾーンは即時コンテキストの命令にだけ使います。遅延コンテキストの命令を測りたい区間として囲んでも測れません。

??? failure "GPU の線が、CPU の線に対してだんだんずれていく"
    較正のないコンテキスト（D3D11、既定の OpenGL）の時計のずれです。Options の GPU zones で、ずれを手で直すか「Auto」で測ります。OpenGL なら `TRACY_OPENGL_AUTO_CALIBRATION` で再較正できますが、同期の停止が起きます。

??? failure "GPU の時間が負や桁違いになる"
    ドライバーやハードウェアのタイマーの問題の可能性があります。D3D12 では `SetStablePowerState(TRUE)` を試します（開発者モードの機械で、計測用のビルドだけ）。別のドライバーや GPU でも試します。

??? failure "GPU ゾーンを 256 個以上のコンテキストで作ろうとした"
    GPU のコンテキストの ID は、0〜255 の 8 ビットで、1 つのプロセスで 256 個までです。キューごとに 1 つ作る程度なら問題になりません。毎フレーム作り直しているとすぐに尽きます。コンテキストは起動時に 1 度だけ作ります。

## これだけ覚える {#summary}

!!! abstract "まとめ"
    - [x] GPU の時間は、GPU に測らせる。Tracy ではコンテキストを作り GPU ゾーンで囲み Collect で取り出す
    - [x] D3D11 は `TracyD3D11Context(device, devicecontext)`、D3D12 は `TracyD3D12Context(device, queue)`（キューごと）
    - [x] ゾーンは `TracyD3D11Zone(ctx, name)` と `TracyD3D12Zone(ctx, cmdList, name)`。D3D12 は開いたコマンド リストで、`Close` の前にスコープを閉じる
    - [x] Collect は、`Present` の直後（D3D12 は同期的な待ちのあとにも）
    - [x] 時計は D3D12 は較正つき。D3D11 は作成時に 1 回。ずれたら Options で補正する
    - [x] Tracy は「どのフレームのどのパスが重いか」、PIX と RenderDoc は「そのパスの中身」

## 参考資料 {#references}

- Bartosz Taudul, "Tracy Profiler: The user manual"（[wolfpld/tracy の manual/tracy.tex](https://github.com/wolfpld/tracy/blob/master/manual/tracy.tex)）。master ブランチを 2026-12-11 に取得して読んだ。版番号は文書の中に書かれていない。最新のリリースは v0.15.0 だった。読んだ節は「GPU profiling」（OpenGL、Vulkan、Direct3D 11、Direct3D 12、Multiple zones in one scope、Transient GPU zones）、「Options menu」の GPU zones の項目、「Statistics window」と「Find zone window」の GPU の記述、「Feature support matrix」
- マクロの引数と D3D11・D3D12 の内部動作（較正、周波数、Collect）は v0.15.0 の `public/tracy/TracyD3D11.hpp` と `public/tracy/TracyD3D12.hpp` を読んで確かめた。ヘッダーの読解はこのページの「時刻の仕組み」と「較正」の記述の根拠で、マニュアルの記述とは区別して書いた
- 読めなかった範囲、書かなかった範囲: Metal、OpenCL、CUDA、WebGPU、ROCm の節（概要の紹介のみ）、Vulkan の細部（ホスト較正、シンボル テーブル）、トランジェント ゾーンの使い方、コンピュート キューや COPY キューの個別の注意（マニュアルに書かれていない）。コードはコンパイルしていない。「PIX・RenderDoc との使い分け」の節は、マニュアルにない筆者の整理

## 関連ページ

- [Tracy の導入](install.md)
- [Tracy のゾーン](zones.md)
- [Tracy を使いこなす](practice.md)
- [Tracy メモリ・コールスタック・サンプリング](memory-callstack.md)
- [Tracy ビューアーの見方](viewer.md)
- [GPU Queries and Timing（D3D11）](../../directx/dx11/query-timing.md)
- [GPU Queries and Timing（D3D12）](../../directx/dx12/query-timing.md)
- [RenderDoc と PIX](../../vs/renderdoc-pix.md)
- [GPU デバッグの流れ](../../vs/gpu-debug.md)
- [Tracy（紹介）](../../vs/tracy.md)
