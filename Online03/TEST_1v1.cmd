@echo off
setlocal
cd /d "%~dp0"
set "GAME=%~f1"
if not defined GAME for /f "delims=" %%D in ('powershell.exe -NoProfile -STA -Command "Add-Type -AssemblyName System.Windows.Forms; $d=New-Object Windows.Forms.FolderBrowserDialog; $d.Description='Wskaz folder oryginalnego Tzara z Packs lub DATA'; if($d.ShowDialog() -eq 'OK'){$d.SelectedPath}"') do set "GAME=%%D"
if not defined GAME exit /b 1
"%~dp0OpenTzarServer.exe" -duel "%GAME%"
if errorlevel 1 pause
