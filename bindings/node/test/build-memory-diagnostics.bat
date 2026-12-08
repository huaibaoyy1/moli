@echo off
setlocal
if not "%~1"=="" (
  echo Dev-only diagnostic build; release and other profile arguments are not accepted.
  exit /b 2
)
cd /d "%~dp0..\..\.."
if not exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" exit /b 1
for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "MOLI_MEMORY_VS=%%i"
if not defined MOLI_MEMORY_VS exit /b 1
call "%MOLI_MEMORY_VS%\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
cargo build --offline --locked --profile quick-dev -p moli -p moli-embed --features moli/protocol-server,moli/raster-pdf,moli-embed/memory-diagnostics
if errorlevel 1 exit /b 1
echo Diagnostic Core library: target\quick-dev\huaibao.dll. This replaces quick-dev Core; run build-node-windows.bat quick after diagnostics to restore the normal build.
