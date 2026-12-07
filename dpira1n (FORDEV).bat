@echo off
cd /d "%~dp0"
if exist "dpira1n.exe" ("dpira1n.exe" --dev %*) else (cargo run --release -p dpira1n-cli -- --dev %*)
