# KGit の WinUI 3 版（Windows App SDK 1.8、アンパッケージ、コードだけで UI を組む）。
# 事前に deps/restore.ps1 で NuGet のパッケージを取り、投影ヘッダー（gen/）を作る。
cmake_minimum_required(VERSION 3.25)
project(kgit_winui CXX)
set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

set(PK ${CMAKE_CURRENT_SOURCE_DIR}/deps/pkgs)
file(GLOB FOUND_DIR ${PK}/microsoft.windowsappsdk.foundation/1.8.260803002)
file(GLOB WINUI_DIR ${PK}/microsoft.windowsappsdk.winui/*)
file(GLOB RUNTIME_DIR ${PK}/microsoft.windowsappsdk.runtime/*)
file(GLOB WIL_DIR ${PK}/microsoft.windows.implementationlibrary/*)

add_executable(kgit_winui WIN32
  src/main.cpp
  src/settings.cpp
  src/sync.cpp
  src/encoding.cpp
  src/repoconfig.cpp
  src/github.cpp
  ../src/git.cpp
  src/app.manifest
  ../src/kgit.rc)
target_include_directories(kgit_winui PRIVATE
  ${CMAKE_CURRENT_SOURCE_DIR}/gen
  ${FOUND_DIR}/include
  ${RUNTIME_DIR}/include
  ${WINUI_DIR}/include
  ${WIL_DIR}/include
  ${CMAKE_CURRENT_SOURCE_DIR}/../src)
target_compile_definitions(kgit_winui PRIVATE UNICODE _UNICODE NOMINMAX WIN32_LEAN_AND_MEAN _CRT_SECURE_NO_WARNINGS)
target_compile_options(kgit_winui PRIVATE /utf-8 /bigobj /EHsc /W3 /O2 /permissive-)
target_link_libraries(kgit_winui PRIVATE WindowsApp.lib ${FOUND_DIR}/lib/native/x64/Microsoft.WindowsAppRuntime.Bootstrap.lib
  shell32 ole32 advapi32 user32 dwmapi bcrypt winhttp crypt32)
set_target_properties(kgit_winui PROPERTIES MSVC_RUNTIME_LIBRARY "MultiThreaded")
add_custom_command(TARGET kgit_winui POST_BUILD
  COMMAND ${CMAKE_COMMAND} -E copy_if_different ${FOUND_DIR}/runtimes/win-x64/native/Microsoft.WindowsAppRuntime.Bootstrap.dll $<TARGET_FILE_DIR:kgit_winui>)
