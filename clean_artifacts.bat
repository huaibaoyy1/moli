@echo off
setlocal

set "TARGET=%CD%"
set "DRY_RUN=0"
set "LIMIT="
set "PATH_SET=0"

:parse
if "%~1"=="" goto run
if /I "%~1"=="--dry-run" (
    set "DRY_RUN=1"
    shift
    goto parse
)
if /I "%~1"=="--limit" (
    if "%~2"=="" (
        echo Missing value for --limit.
        exit /b 2
    )
    set "LIMIT=%~2"
    shift
    shift
    goto parse
)
set "ARG=%~1"
if /I "%ARG:~0,8%"=="--limit=" (
    set "LIMIT=%ARG:~8%"
    shift
    goto parse
)
if "%PATH_SET%"=="1" (
    echo Unexpected argument: %ARG%
    exit /b 2
)
set "TARGET=%~1"
set "PATH_SET=1"
shift
goto parse

:run
set "MOLI_CLEAN_TARGET=%TARGET%"
set "MOLI_CLEAN_DRY_RUN=%DRY_RUN%"
set "MOLI_CLEAN_LIMIT=%LIMIT%"
powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "$ErrorActionPreference='Stop';" ^
  "$base=[IO.Path]::GetFullPath($env:MOLI_CLEAN_TARGET);" ^
  "$root=[IO.Path]::GetFullPath((Join-Path $base '.codex_artifacts'));" ^
  "if(-not(Test-Path -LiteralPath $root)){exit 0};" ^
  "$folders=@(Get-ChildItem -LiteralPath $root -Directory | Sort-Object LastWriteTime);" ^
  "$limitText=$env:MOLI_CLEAN_LIMIT;$limit=0;" ^
  "if([string]::IsNullOrWhiteSpace($limitText)){if($env:MOLI_CLEAN_DRY_RUN -eq '1'){Write-Output ('Would remove ' + $root)}else{Remove-Item -LiteralPath $root -Recurse -Force;Write-Output ('Removed ' + $root)};exit 0};" ^
  "if(-not [int]::TryParse($limitText,[ref]$limit) -or $limit -lt 0){throw 'Invalid --limit value'};" ^
  "$selected=@($folders | Select-Object -First $limit);" ^
  "foreach($folder in $selected){if($env:MOLI_CLEAN_DRY_RUN -eq '1'){Write-Output ('Would remove ' + $folder.FullName)}else{Remove-Item -LiteralPath $folder.FullName -Recurse -Force;Write-Output ('Removed ' + $folder.FullName)}}"
exit /b %ERRORLEVEL%
