@echo off
setlocal
cd /d "%~dp0"
set "MOLI_NODE_BUILD=%~dp0build"
set "MOLI_NODE_PROFILE=quick"
if /I "%~2"=="release" set "MOLI_NODE_BUILD=%~dp0release\build"
if /I "%~2"=="release" set "MOLI_NODE_PROFILE=release"
if not "%~2"=="" if /I not "%~2"=="quick" if /I not "%~2"=="release" (
  echo Usage: build-windows.bat [Node source root] [quick^|release]
  exit /b 2
)
if not "%~1"=="" set "NODE_ROOT=%~1"
if not defined NODE_ROOT set "NODE_ROOT=D:\node-22.20.0"
set "MOLI_NODE_EXEC=node"
if exist "%NODE_ROOT%\node.exe" set "MOLI_NODE_EXEC=%NODE_ROOT%\node.exe"
if exist "%NODE_ROOT%\out\Release\node.exe" set "MOLI_NODE_EXEC=%NODE_ROOT%\out\Release\node.exe"
if not exist "%NODE_ROOT%\src\node_api.h" (
  echo Missing Node headers: "%NODE_ROOT%\src\node_api.h". Pass a Node source tree as the first argument.
  exit /b 1
)
if not defined NODE_LIB set "NODE_LIB=%NODE_ROOT%\out\Release\node.lib"
if not exist "%NODE_LIB%" (
  echo Missing Node import library: "%NODE_LIB%". Set NODE_LIB to the matching node.lib.
  exit /b 1
)
where cl.exe >nul 2>nul
if not errorlevel 1 goto compiler_ready
if not exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" (
  echo Install Visual Studio C++ Build Tools or run from an x64 Developer Command Prompt.
  exit /b 1
)
for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "MOLI_VS=%%i"
if not defined MOLI_VS (
  echo Visual Studio x64 C++ build tools were not found.
  exit /b 1
)
call "%MOLI_VS%\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
:compiler_ready
if not exist "%MOLI_NODE_BUILD%" mkdir "%MOLI_NODE_BUILD%"
if errorlevel 1 exit /b 1
cl /nologo /std:c++17 /EHsc /O2 /MD /LD /DNAPI_VERSION=8 /DNODE_GYP_MODULE_NAME=huaibao /I"%NODE_ROOT%\src" /I"%NODE_ROOT%\deps\uv\include" src\addon.cc /Fo"%MOLI_NODE_BUILD%\addon.obj" /Fe"%MOLI_NODE_BUILD%\huaibao.node" /link "%NODE_LIB%" /IMPLIB:"%MOLI_NODE_BUILD%\huaibao.lib"
if errorlevel 1 exit /b 1
"%MOLI_NODE_EXEC%" "%~dp0build-package.mjs" %MOLI_NODE_PROFILE%
if errorlevel 1 exit /b 1
echo Built "%MOLI_NODE_BUILD%\huaibao.node". Build moli-embed separately with Cargo; this command does not build Rust Core.
exit /b 0
