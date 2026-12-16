@echo off
setlocal
cd /d "%~dp0"
set "IGNITE_ROOT=%~dp0"
if exist "%IGNITE_ROOT%fsr" set "LARP_FSR_PATH=%IGNITE_ROOT%fsr"
set "LARP_RESOLUTION=1280x720"
set "LARP_UPSCALER=fsr"
set "LARP_UPSCALER_SCALE=ultra quality"
set "LARP_SHARPENING=off"
set "LARP_FRAME_GENERATOR=mvfg"
set "LARP_FRAME_GENERATION=2x"
call "%~dp0Play-Ignite-4GB.cmd"
