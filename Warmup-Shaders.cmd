@echo off
setlocal
cd /d "%~dp0"
set "IGNITE_ROOT=%~dp0"
if not defined IGNITE_GAME_DIR if defined LARP_GAME_DIR set "IGNITE_GAME_DIR=%LARP_GAME_DIR%"
if not defined IGNITE_GAME_DIR set "IGNITE_GAME_DIR=D:\Games\YourXboxDump"
set "IGNITE_EXE=%IGNITE_ROOT%ignite.exe"
if not exist "%IGNITE_EXE%" set "IGNITE_EXE=%IGNITE_ROOT%vodka.exe"
if not exist "%IGNITE_EXE%" if exist "%IGNITE_ROOT%target\release\ignite.exe" set "IGNITE_EXE=%IGNITE_ROOT%target\release\ignite.exe"
if not defined LARP_DATA_DIR set "LARP_DATA_DIR=%IGNITE_ROOT%..\ignite-data"
if not defined LARP_CACHE_DIR set "LARP_CACHE_DIR=%IGNITE_ROOT%..\ignite-cache"
set "LARP_GAME_DIR=%IGNITE_GAME_DIR%"
"%IGNITE_EXE%" prepare-shaders --pipelines "%IGNITE_GAME_DIR%"
