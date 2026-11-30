@echo off
setlocal
set exe=target\x86_64-pc-windows-msvc\release\dont_starve_access_service.exe
if not exist %exe% (
    echo "exe not found. Run cargo build --release"%
    exit /b 1
)
if not exist "dist" (
    mkdir dist
    echo "created dist/"
)
echo "copying files to dist/"
copy /y prism.dll dist\
copy /y target\x86_64-pc-windows-msvc\release\dont_starve_access_service.exe dist\
copy /y launch_game.bat dist\
