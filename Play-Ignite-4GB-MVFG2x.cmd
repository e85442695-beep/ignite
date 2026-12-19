@echo off
setlocal
cd /d "%~dp0"
set "IGNITE_ROOT=%~dp0"
if exist "%IGNITE_ROOT%fsr" set "LARP_FSR_PATH=%IGNITE_ROOT%fsr"
if exist "%IGNITE_ROOT%dittosr" set "LARP_DITTOSR_PATH=%IGNITE_ROOT%dittosr"
set "LARP_RESOLUTION=1280x720"
call "%~dp0Play-Ignite-4GB.cmd"
