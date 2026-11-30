@echo off

setlocal

set service_name=dont_starve_access_service.exe

tasklist /FI "IMAGENAME eq %service_name%" | findstr /I "%service_name%" >nul

if errorlevel 1 (
    echo %service_name% is not running. Starting...
    start /b "" "%service_name%"
) else (
    echo %service_name% is already running
)

echo Launching game...
start /b "" "steam://rungameid/219740"
