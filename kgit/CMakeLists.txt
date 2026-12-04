cmake_minimum_required(VERSION 3.20)
project(KGit LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
# 起動を速くするため、ランタイムを exe に静的リンクする（DLL の読み込みを減らす）
set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
add_compile_options(/utf-8 /W3)
add_compile_definitions(UNICODE _UNICODE NOMINMAX WIN32_LEAN_AND_MEAN _CRT_SECURE_NO_WARNINGS)

set(IMGUI ${CMAKE_CURRENT_SOURCE_DIR}/third_party/imgui)
add_library(imgui STATIC
  ${IMGUI}/imgui.cpp ${IMGUI}/imgui_draw.cpp ${IMGUI}/imgui_tables.cpp ${IMGUI}/imgui_widgets.cpp
  ${IMGUI}/backends/imgui_impl_dx11.cpp ${IMGUI}/backends/imgui_impl_win32.cpp)
target_include_directories(imgui PUBLIC ${IMGUI} ${IMGUI}/backends)

add_executable(kgit WIN32
  src/main.cpp src/git.cpp src/app.cpp src/ui.cpp src/help.cpp src/kgit.rc)
target_include_directories(kgit PRIVATE src)
target_link_libraries(kgit PRIVATE imgui d3d11 dxgi dwmapi shell32 ole32 advapi32 user32 gdi32 shlwapi)
target_link_options(kgit PRIVATE /MANIFEST:EMBED)
