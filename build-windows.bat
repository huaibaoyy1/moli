@echo off
setlocal

cd /d "%~dp0"

if /I "%~1"=="help" goto help
if /I "%~1"=="--help" goto help

set "BUILD_ARGS=--profile quick-dev"
set "MOLI_BUILD_PROFILE=quick-dev"
set "MOLI_BUILD_TARGET=all"
if "%~1"=="" goto args_ok
if /I "%~1"=="quick" goto args_ok
if /I "%~1"=="dev" goto args_ok
if /I "%~1"=="quick-dev" goto args_ok
if /I "%~1"=="release" goto args_ok
if /I "%~1"=="--release" goto args_ok
echo Unknown argument: %~1
goto help_error

:args_ok
if /I "%~1"=="release" set "BUILD_ARGS=--release"
if /I "%~1"=="--release" set "BUILD_ARGS=--release"
if /I "%~1"=="release" set "MOLI_BUILD_PROFILE=release"
if /I "%~1"=="--release" set "MOLI_BUILD_PROFILE=release"
if "%MOLI_BUILD_PROFILE%"=="release" set "MOLI_BUILD_TARGET=dll"
if not "%~2"=="" set "MOLI_BUILD_TARGET=%~2"
if "%MOLI_BUILD_PROFILE%"=="release" if /I not "%MOLI_BUILD_TARGET%"=="dll" (
    echo Release only supports the Core DLL. Use dev for the CLI.
    exit /b 2
)
set "MOLI_BUILD_PACKAGES="
if /I "%MOLI_BUILD_TARGET%"=="dll" set "MOLI_BUILD_PACKAGES=-p moli-embed"
if /I "%MOLI_BUILD_TARGET%"=="exe" set "MOLI_BUILD_PACKAGES=-p moli"
if /I "%MOLI_BUILD_TARGET%"=="all" set "MOLI_BUILD_PACKAGES=-p moli -p moli-embed"
if not defined MOLI_BUILD_PACKAGES goto help_error
if /I not "%MOLI_BUILD_TARGET%"=="dll" if "%MOLI_BUILD_PROFILE%"=="quick-dev" set "BUILD_ARGS=%BUILD_ARGS% --features moli/protocol-server,moli/raster-pdf"
if defined MOLI_STEP_TRACE if /I not "%MOLI_BUILD_TARGET%"=="dll" if "%MOLI_BUILD_PROFILE%"=="quick-dev" set "BUILD_ARGS=%BUILD_ARGS%,moli/step-trace"
if /I "%~3"=="--dry-run" (
  echo cargo build --locked %MOLI_BUILD_PACKAGES% %BUILD_ARGS%
  echo Profile: %MOLI_BUILD_PROFILE%  Target: %MOLI_BUILD_TARGET%
  exit /b 0
)
if not "%~3"=="" goto help_error

:build_setup

where cl.exe >nul 2>nul
if not errorlevel 1 goto tool_paths
set "VSDEV_CMD="
for %%P in (
    "%ProgramFiles%\Microsoft Visual Studio\2022\Community\Common7\Tools\VsDevCmd.bat"
    "%ProgramFiles%\Microsoft Visual Studio\2022\Professional\Common7\Tools\VsDevCmd.bat"
    "%ProgramFiles%\Microsoft Visual Studio\2022\Enterprise\Common7\Tools\VsDevCmd.bat"
    "%ProgramFiles(x86)%\Microsoft Visual Studio\2022\Community\Common7\Tools\VsDevCmd.bat"
    "D:\Program Files\Microsoft Visual Studio\2022\Community\Common7\Tools\VsDevCmd.bat"
) do if not defined VSDEV_CMD if exist "%%~P" set "VSDEV_CMD=%%~P"

if defined VSDEV_CMD (
    call "%VSDEV_CMD%" -arch=x64 -host_arch=x64 >nul
)

:tool_paths
if exist "C:\Program Files\CMake\bin" set "PATH=C:\Program Files\CMake\bin;%PATH%"
if exist "C:\Program Files\NASM" set "PATH=C:\Program Files\NASM;%PATH%"
if exist "C:\Program Files\LLVM\bin" set "PATH=C:\Program Files\LLVM\bin;%PATH%"
if exist "D:\Program Files\CMake\bin" set "PATH=D:\Program Files\CMake\bin;%PATH%"
if exist "D:\Program Files\NASM" set "PATH=D:\Program Files\NASM;%PATH%"
if exist "D:\Program Files\LLVM\bin" set "PATH=D:\Program Files\LLVM\bin;%PATH%"

call :require_tool cargo || exit /b 1
call :require_tool cmake || exit /b 1
call :require_tool nasm || exit /b 1
call :require_tool clang-cl || exit /b 1
call :require_tool link || exit /b 1

echo Building Windows Moli: %MOLI_BUILD_PROFILE% %MOLI_BUILD_TARGET%
cargo build --locked %MOLI_BUILD_PACKAGES% %BUILD_ARGS%
if errorlevel 1 (
    echo Build failed.
    exit /b %errorlevel%
)

if defined CARGO_TARGET_DIR (
    set "TARGET_DIR=%CARGO_TARGET_DIR%"
) else (
    set "TARGET_DIR=target"
)
if /I not "%MOLI_BUILD_TARGET%"=="dll" call :verify_artifact "%TARGET_DIR%\%MOLI_BUILD_PROFILE%\moli.exe" || exit /b 1
if /I not "%MOLI_BUILD_TARGET%"=="exe" call :verify_artifact "%TARGET_DIR%\%MOLI_BUILD_PROFILE%\huaibao.dll" || exit /b 1
exit /b 0

:help
echo Usage:
echo   build-windows.bat [quick^|dev] [all^|dll^|exe] [--dry-run]
echo   build-windows.bat release [dll] [--dry-run]
echo   Daily development: build-windows.bat quick all. Outputs moli.exe and huaibao.dll.
echo   Default/quick/dev select all. Release selects only the Core DLL.
echo   Node addon: use build-node-windows.bat [quick^|release] [Node SDK root].
echo   MOLI_STEP_TRACE=1 adds function and step logs to moli.exe. It needs RUSTY_V8_ARCHIVE from build-v8-trace.yml.
echo   The full Cargo debug profile remains unsupported on Windows; dev uses quick-dev.
exit /b 0

:help_error
echo.
echo Use "build-windows.bat help" for usage.
exit /b 2

:require_tool
where %~1 >nul 2>&1
if errorlevel 1 (
    echo Required Windows build tool was not found: %~1
    echo Open an x64 Native Tools Command Prompt for Visual Studio or add it to PATH.
    exit /b 1
)
exit /b 0

:verify_artifact
if not exist "%~1" (
  echo Build finished, but artifact was not found: %~1
  exit /b 1
)
echo Build succeeded: %~1
exit /b 0
