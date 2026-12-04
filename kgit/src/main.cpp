// KGit — 起動が速い、日本語の Git クライアント。
//   kgit.exe          通常起動（ウィンドウを出す）
//   kgit.exe --auto   Windows 起動時の自動同期（ウィンドウなし。更新があれば通知）
#include <d3d11.h>
#include <dwmapi.h>
#include <dxgi.h>
#include <shellapi.h>
#include <windows.h>

#include <string>

#include "app.h"
#include "git.h"
#include "imgui.h"
#include "imgui_impl_dx11.h"
#include "imgui_impl_win32.h"

extern IMGUI_IMPL_API LRESULT ImGui_ImplWin32_WndProcHandler(HWND hWnd, UINT msg, WPARAM wParam, LPARAM lParam);

static ID3D11Device* g_dev = nullptr;
static ID3D11DeviceContext* g_ctx = nullptr;
static IDXGISwapChain* g_sc = nullptr;
static ID3D11RenderTargetView* g_rtv = nullptr;
static UINT g_resizeW = 0, g_resizeH = 0;
static bool g_minimized = false;
static bool g_ready = false;

static void CreateRTV() {
  ID3D11Texture2D* bb = nullptr;
  g_sc->GetBuffer(0, IID_PPV_ARGS(&bb));
  g_dev->CreateRenderTargetView(bb, nullptr, &g_rtv);
  bb->Release();
}

static void ReleaseRTV() {
  if (g_rtv) { g_rtv->Release(); g_rtv = nullptr; }
}

static bool CreateDevice(HWND hwnd) {
  DXGI_SWAP_CHAIN_DESC sd{};
  sd.BufferCount = 2;
  sd.BufferDesc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
  sd.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
  sd.OutputWindow = hwnd;
  sd.SampleDesc.Count = 1;
  sd.Windowed = TRUE;
  sd.SwapEffect = DXGI_SWAP_EFFECT_FLIP_DISCARD;
  const D3D_FEATURE_LEVEL levels[] = {D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_0};
  D3D_FEATURE_LEVEL got;
  HRESULT hr = D3D11CreateDeviceAndSwapChain(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, 0, levels, 2, D3D11_SDK_VERSION,
                                             &sd, &g_sc, &g_dev, &got, &g_ctx);
  if (FAILED(hr))
    hr = D3D11CreateDeviceAndSwapChain(nullptr, D3D_DRIVER_TYPE_WARP, nullptr, 0, levels, 2, D3D11_SDK_VERSION, &sd,
                                       &g_sc, &g_dev, &got, &g_ctx);
  if (FAILED(hr)) return false;
  CreateRTV();
  return true;
}

static LRESULT CALLBACK WndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
  if (g_ready && ImGui_ImplWin32_WndProcHandler(hwnd, msg, wp, lp)) return true;
  switch (msg) {
    case WM_SIZE:
      if (wp == SIZE_MINIMIZED) { g_minimized = true; return 0; }
      g_minimized = false;
      g_resizeW = LOWORD(lp);
      g_resizeH = HIWORD(lp);
      return 0;
    case WM_ACTIVATEAPP:
      if (wp && g_ready) app::OnActivate();
      return 0;
    case WM_GETMINMAXINFO: {
      auto* m = reinterpret_cast<MINMAXINFO*>(lp);
      m->ptMinTrackSize.x = 900;
      m->ptMinTrackSize.y = 560;
      return 0;
    }
    case WM_SYSCOMMAND:
      if ((wp & 0xfff0) == SC_KEYMENU) return 0;
      break;
    case WM_DPICHANGED: {
      const RECT* r = reinterpret_cast<RECT*>(lp);
      SetWindowPos(hwnd, nullptr, r->left, r->top, r->right - r->left, r->bottom - r->top, SWP_NOZORDER | SWP_NOACTIVATE);
      return 0;
    }
    case WM_CLOSE: {
      WINDOWPLACEMENT wpl{sizeof wpl};
      if (GetWindowPlacement(hwnd, &wpl)) {
        app::WindowPlacement p;
        p.x = wpl.rcNormalPosition.left;
        p.y = wpl.rcNormalPosition.top;
        p.w = wpl.rcNormalPosition.right - wpl.rcNormalPosition.left;
        p.h = wpl.rcNormalPosition.bottom - wpl.rcNormalPosition.top;
        p.maximized = wpl.showCmd == SW_SHOWMAXIMIZED;
        app::SaveWindowPlacement(p);
      }
      DestroyWindow(hwnd);
      return 0;
    }
    case WM_DESTROY:
      PostQuitMessage(0);
      return 0;
  }
  return DefWindowProcW(hwnd, msg, wp, lp);
}

// ---------------------------------------------------------------- 自動同期（--auto）

static LRESULT CALLBACK AutoProc(HWND h, UINT m, WPARAM w, LPARAM l) {
  if (m == WM_TIMER) { PostQuitMessage(0); return 0; }
  return DefWindowProcW(h, m, w, l);
}

static int RunAuto(HINSTANCE hi) {
  app::AutoSyncSummary sum = app::RunAutoSync();
  if (sum.updated == 0 && sum.failed == 0) return 0;

  WNDCLASSW wc{};
  wc.lpfnWndProc = AutoProc;
  wc.hInstance = hi;
  wc.lpszClassName = L"KGitAuto";
  RegisterClassW(&wc);
  HWND h = CreateWindowExW(WS_EX_TOOLWINDOW, wc.lpszClassName, L"KGit", WS_POPUP, 0, 0, 0, 0, nullptr, nullptr, hi, nullptr);

  std::string text;
  if (sum.updated > 0) text += std::to_string(sum.updated) + " 件のリポジトリを、最新にしました。\n";
  if (sum.failed > 0) text += std::to_string(sum.failed) + " 件で、うまくいきませんでした。\n";
  int shown = 0;
  for (const auto& l : sum.lines) {
    if (l.find("最新です") != std::string::npos || l.find("Fetch だけ") != std::string::npos) continue;
    if (shown++ >= 2) break;
    text += l + "\n";
  }
  NOTIFYICONDATAW nid{sizeof nid};
  nid.hWnd = h;
  nid.uID = 1;
  nid.uFlags = NIF_ICON | NIF_INFO | NIF_TIP;
  nid.hIcon = LoadIconW(hi, MAKEINTRESOURCEW(1));
  wcsncpy_s(nid.szTip, L"KGit", _TRUNCATE);
  wcsncpy_s(nid.szInfoTitle, L"KGit  自動同期", _TRUNCATE);
  wcsncpy_s(nid.szInfo, kgit::ToWide(text).c_str(), _TRUNCATE);
  nid.dwInfoFlags = NIIF_INFO;
  Shell_NotifyIconW(NIM_ADD, &nid);
  SetTimer(h, 1, 9000, nullptr);
  MSG msg;
  while (GetMessageW(&msg, nullptr, 0, 0) > 0) {
    TranslateMessage(&msg);
    DispatchMessageW(&msg);
  }
  Shell_NotifyIconW(NIM_DELETE, &nid);
  return 0;
}

// ---------------------------------------------------------------- 通常起動

int WINAPI wWinMain(HINSTANCE hi, HINSTANCE, PWSTR cmdLine, int) {
  if (cmdLine && wcsstr(cmdLine, L"--auto")) return RunAuto(hi);

  SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
  CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);

  app::WindowPlacement wp = app::LoadWindowPlacement();

  // 最初の 1 フレームまで、背景を暗くしておく（白くちらつかないように）
  WNDCLASSEXW wc{sizeof wc};
  wc.style = CS_HREDRAW | CS_VREDRAW;
  wc.lpfnWndProc = WndProc;
  wc.hInstance = hi;
  wc.hCursor = LoadCursorW(nullptr, IDC_ARROW);
  bool savedDark = app::SavedDark();
  wc.hbrBackground = CreateSolidBrush(savedDark ? RGB(0x20, 0x20, 0x20) : RGB(0xf3, 0xf3, 0xf3));
  wc.lpszClassName = L"KGitMain";
  wc.hIcon = LoadIconW(hi, MAKEINTRESOURCEW(1));
  wc.hIconSm = wc.hIcon;
  RegisterClassExW(&wc);

  HWND hwnd = CreateWindowExW(0, wc.lpszClassName, L"KGit", WS_OVERLAPPEDWINDOW, wp.x, wp.y, wp.w, wp.h, nullptr, nullptr, hi, nullptr);
  BOOL dark = savedDark ? TRUE : FALSE;
  DwmSetWindowAttribute(hwnd, 20 /*DWMWA_USE_IMMERSIVE_DARK_MODE*/, &dark, sizeof dark);
  ShowWindow(hwnd, wp.maximized ? SW_SHOWMAXIMIZED : SW_SHOW);
  UpdateWindow(hwnd);

  if (!CreateDevice(hwnd)) {
    MessageBoxW(hwnd, L"Direct3D を初期化できませんでした。", L"KGit", MB_ICONERROR);
    return 1;
  }

  IMGUI_CHECKVERSION();
  ImGui::CreateContext();
  ImGuiIO& io = ImGui::GetIO();
  io.IniFilename = nullptr;
  io.ConfigFlags |= ImGuiConfigFlags_NavEnableKeyboard;
  ImGui_ImplWin32_Init(hwnd);
  ImGui_ImplDX11_Init(g_dev, g_ctx);
  g_ready = true;
  float dpi = ImGui_ImplWin32_GetDpiScaleForHwnd(hwnd);
  app::Init(hwnd, dpi);

  HANDLE wake = kgit::WakeEvent();
  int active = 6;
  bool done = false;
  while (!done) {
    MSG msg;
    bool had = false;
    while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
      TranslateMessage(&msg);
      DispatchMessageW(&msg);
      if (msg.message == WM_QUIT) done = true;
      had = true;
    }
    if (done) break;
    if (had) active = 4;
    if (g_minimized) {
      app::Tick();  // 最小化中も、自動 Fetch は続ける
      MsgWaitForMultipleObjects(1, &wake, FALSE, 1000, QS_ALLINPUT);
      continue;
    }
    // 何も起きていないときは、次の入力か、git の結果が届くまで眠る（CPU を使わない）
    if (!had && active <= 0 && !app::WantsFastFrames()) {
      MsgWaitForMultipleObjects(1, &wake, FALSE, 500, QS_ALLINPUT);
      active = 3;
      continue;
    }

    if (g_resizeW != 0 && g_resizeH != 0) {
      ReleaseRTV();
      g_sc->ResizeBuffers(0, g_resizeW, g_resizeH, DXGI_FORMAT_UNKNOWN, 0);
      g_resizeW = g_resizeH = 0;
      CreateRTV();
    }

    ImGui_ImplDX11_NewFrame();
    ImGui_ImplWin32_NewFrame();
    ImGui::NewFrame();
    app::Frame();
    ImGui::Render();

    float clear[4];
    app::ClearColor(clear);
    g_ctx->OMSetRenderTargets(1, &g_rtv, nullptr);
    g_ctx->ClearRenderTargetView(g_rtv, clear);
    ImGui_ImplDX11_RenderDrawData(ImGui::GetDrawData());
    g_sc->Present(1, 0);
    if (active > 0) --active;
    app::AfterFrame();
  }

  app::Shutdown();
  // 後始末は省いて、すぐ終わる（OS が回収する）
  ExitProcess(0);
}
