@echo off
setlocal
cd /d "%~dp0.."
if not "%~1"=="" set "NODE_ROOT=%~1"
if not defined NODE_ROOT set "NODE_ROOT=D:\node-22.20.0"
if not defined NODE_LIB set "NODE_LIB=%NODE_ROOT%\out\Release\node.lib"
if not exist "%NODE_ROOT%\src\node_api.h" (
  echo Missing Node headers: "%NODE_ROOT%\src\node_api.h".
  exit /b 1
)
if not exist "%NODE_LIB%" (
  echo Missing Node import library: "%NODE_LIB%".
  exit /b 1
)
where cl.exe >nul 2>nul
if not errorlevel 1 goto compiler_ready
if not exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" (
  echo Install Visual Studio x64 C++ build tools.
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
if not exist build mkdir build
cl /nologo /std:c++17 /EHsc /O2 /MD /LD /DNAPI_VERSION=8 /DNODE_GYP_MODULE_NAME=memory_probe /I"%NODE_ROOT%\src" test\native-memory-probe.cc /Fobuild\memory-probe.obj /Febuild\memory-probe.node /link "%NODE_LIB%" psapi.lib /IMPLIB:build\memory-probe.lib
if errorlevel 1 exit /b 1
echo Built "%CD%\build\memory-probe.node". Read-only snapshots and explicit LFH optimization experiment; no Core build.
exit /b 0
