@echo off
cd /d "%~dp0"

if not exist "dpira1n.exe" (
    echo DPIra1n executable not found. Building...
    cargo build --release -p dpira1n-cli
    if errorlevel 1 exit /b 1
    copy /y "target\release\dpira1n.exe" "dpira1n.exe" >nul
)

"dpira1n.exe" %*