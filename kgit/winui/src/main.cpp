// KGit WinUI 3 版：最小の土台（起動時間を測るため）。
#include <windows.h>
#include <unknwn.h>

#include <winrt/Windows.Foundation.h>
#include <winrt/Windows.Foundation.Collections.h>
#include <winrt/Microsoft.UI.Xaml.h>
#include <winrt/Microsoft.UI.Xaml.Controls.h>
#include <winrt/Microsoft.UI.Xaml.Markup.h>
#include <winrt/Microsoft.UI.Xaml.XamlTypeInfo.h>
#include <winrt/Microsoft.UI.Xaml.Media.h>

#include <MddBootstrap.h>
#include <WindowsAppSDK-VersionInfo.h>

using namespace winrt;
using namespace winrt::Microsoft::UI::Xaml;

struct App : ApplicationT<App, Markup::IXamlMetadataProvider> {
  XamlTypeInfo::XamlControlsXamlMetaDataProvider provider;
  Window window{nullptr};

  void OnLaunched(LaunchActivatedEventArgs const&) {
    Resources().MergedDictionaries().Append(Controls::XamlControlsResources());
    window = Window();
    window.Title(L"KGit");
    Controls::StackPanel panel;
    panel.Padding(ThicknessHelper::FromUniformLength(24));
    Controls::TextBlock t;
    t.Text(L"KGit（WinUI 3）");
    t.FontSize(24);
    panel.Children().Append(t);
    Controls::Button b;
    b.Content(box_value(L"Fetch"));
    panel.Children().Append(b);
    window.Content(panel);
    window.Activate();
    if (auto s = _wgetenv(L"KGIT_EXIT_AFTER_SHOW"); s) PostQuitMessage(0);
  }

  Markup::IXamlType GetXamlType(Windows::UI::Xaml::Interop::TypeName const& t) { return provider.GetXamlType(t); }
  Markup::IXamlType GetXamlType(hstring const& n) { return provider.GetXamlType(n); }
  com_array<Markup::XmlnsDefinition> GetXmlnsDefinitions() { return provider.GetXmlnsDefinitions(); }
};

int WINAPI wWinMain(HINSTANCE, HINSTANCE, PWSTR, int) {
  // フレームワーク（Windows App Runtime 1.8）を探して読み込む
  if (FAILED(MddBootstrapInitialize2(::Microsoft::WindowsAppSDK::Release::MajorMinor, ::Microsoft::WindowsAppSDK::Release::VersionTag,
                                     PACKAGE_VERSION{}, MddBootstrapInitializeOptions_OnNoMatch_ShowUI))) {
    return 1;
  }
  init_apartment(apartment_type::single_threaded);
  Application::Start([](auto&&) { make<App>(); });
  MddBootstrapShutdown();
  return 0;
}
