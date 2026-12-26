@echo off
setlocal
cd /d "%~dp0"
set "OT_SERVER="
set /p "OT_SERVER=Adres IPv4 serwera w LAN: "
if not defined OT_SERVER exit /b
if not exist "Profil" mkdir "Profil"
start "" "OpenTzar-TEST02.exe" --root "%CD%\Profil" --skip-intro
