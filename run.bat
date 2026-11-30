@echo off
title Pecherie
cd /d "%~dp0"
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
if not exist "target\release\pecherie.exe" (
    echo Compilation initiale en cours...
    cargo build --release
    if errorlevel 1 (
        echo [ERREUR] La compilation a echoue.
        pause
        exit /b 1
    )
)
start "" "target\release\pecherie.exe"
