@echo off
setlocal
cd /d "%~dp0"
set "MOLI_NODE_MODE=quick"
if /I "%~1"=="release" set "MOLI_NODE_MODE=release"
if not "%~1"=="" if /I not "%~1"=="quick" if /I not "%~1"=="dev" if /I not "%~1"=="release" (
  echo Usage: build-node-windows.bat [quick^|dev^|release] [Node source root]
  exit /b 2
)
set "MOLI_NODE_PACKAGE=%~dp0bindings\node"
if "%MOLI_NODE_MODE%"=="release" set "MOLI_NODE_PACKAGE=%~dp0bindings\node\release"
set "MOLI_NODE_PROFILE=quick-dev"
if "%MOLI_NODE_MODE%"=="release" set "MOLI_NODE_PROFILE=release"
set "MOLI_NODE_TARGET=%~dp0target"
if defined CARGO_TARGET_DIR for %%I in ("%CARGO_TARGET_DIR%") do set "MOLI_NODE_TARGET=%%~fI"
where cl.exe >nul 2>nul
if not errorlevel 1 goto compiler_ready
if not exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" (
  echo Run from an x64 Developer Command Prompt with Visual Studio C++ tools installed.
  exit /b 1
)
for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "MOLI_EMBED_VS=%%i"
if not defined MOLI_EMBED_VS exit /b 1
call "%MOLI_EMBED_VS%\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
:compiler_ready
if exist "C:\Program Files\CMake\bin" set "PATH=C:\Program Files\CMake\bin;%PATH%"
if exist "C:\Program Files\NASM" set "PATH=C:\Program Files\NASM;%PATH%"
if exist "C:\Program Files\LLVM\bin" set "PATH=C:\Program Files\LLVM\bin;%PATH%"
call build-windows.bat %MOLI_NODE_MODE%
if errorlevel 1 exit /b 1
call bindings\node\build-windows.bat "%~2" %MOLI_NODE_MODE%
if errorlevel 1 exit /b 1
copy /y "%MOLI_NODE_TARGET%\%MOLI_NODE_PROFILE%\huaibao.dll" "%MOLI_NODE_PACKAGE%\build\huaibao.dll" >nul
if errorlevel 1 exit /b 1
echo Built Node runtime: "%MOLI_NODE_PACKAGE%"
exit /b 0
