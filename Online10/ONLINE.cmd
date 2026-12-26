@echo off
cd /d "%~dp0"
powershell.exe -NoProfile -File "%~dp0Online.ps1"
pause
