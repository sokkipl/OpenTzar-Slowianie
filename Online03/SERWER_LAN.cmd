@echo off
setlocal
cd /d "%~dp0"
ipconfig
set "IP="
set /p "IP=Prywatny adres IPv4 tego komputera: "
if not defined IP exit /b 1
OpenTzarServer.exe -bind "%IP%"
pause
