@echo off
setlocal
cd /d "%~dp0"
set "IGNITE_ROOT=%~dp0"
if not defined IGNITE_GAME_DIR if defined LARP_GAME_DIR set "IGNITE_GAME_DIR=%LARP_GAME_DIR%"
if not defined IGNITE_GAME_DIR set "IGNITE_GAME_DIR=D:\Games\YourXboxDump"
if not exist "%IGNITE_GAME_DIR%\game_scarlett_master.exe" (
    echo [IGNITE] Set IGNITE_GAME_DIR to your Xbox Series title dump directory.
    exit /b 1
)
set "IGNITE_EXE=%IGNITE_ROOT%ignite.exe"
if not exist "%IGNITE_EXE%" set "IGNITE_EXE=%IGNITE_ROOT%vodka.exe"
if not exist "%IGNITE_EXE%" if exist "%IGNITE_ROOT%target\release\ignite.exe" set "IGNITE_EXE=%IGNITE_ROOT%target\release\ignite.exe"
if not defined LARP_DATA_DIR set "LARP_DATA_DIR=%IGNITE_ROOT%..\ignite-data"
if not defined LARP_CACHE_DIR set "LARP_CACHE_DIR=%IGNITE_ROOT%..\ignite-cache"
if exist "%IGNITE_ROOT%shader-replace" set "LARP_SHADER_REPLACE=%IGNITE_ROOT%shader-replace"
if not defined LARP_SHADER_REPLACE if exist "%IGNITE_ROOT%target\shader-replace" set "LARP_SHADER_REPLACE=%IGNITE_ROOT%target\shader-replace"
set "LARP_HOME=%IGNITE_ROOT%"
set "LARP_GAME_DIR=%IGNITE_GAME_DIR%"
set "LARP_RESOLUTION=1920x1080"
set "LARP_FRAME_RATE=60"
set "LARP_CONTROLS=mnk"
set "LARP_LAZY_PIPELINES=1"
"%IGNITE_EXE%" run --execute --console series-x "%IGNITE_GAME_DIR%\game_scarlett_master.exe" -- -skipToIIS
