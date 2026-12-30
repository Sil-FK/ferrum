@echo off
title Ferrum Browser
if exist "%~dp0target\release\ferrum-browser.exe" (
    start "" "%~dp0target\release\ferrum-browser.exe"
) else (
    echo Compilation de Ferrum Browser en mode Release...
    cd /d "%~dp0"
    cargo build --release
    start "" "%~dp0target\release\ferrum-browser.exe"
)
