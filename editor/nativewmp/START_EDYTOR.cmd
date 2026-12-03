@echo off
setlocal
cd /d "%~dp0"
start "" /wait "%~dp0OpenTzar.exe" --ot-check-assets
if errorlevel 1 goto failed
if "%~1"=="" (
  start "" /wait "%~dp0OpenTzar.exe" --root "%~dp0." --editor
) else (
  start "" /wait "%~dp0OpenTzar.exe" --root "%~dp0." --editor "%~f1"
)
if errorlevel 1 goto failed
exit /b 0
:failed
echo Blad edytora. Sprawdz log OpenTzar i wyslij go do testow.
pause
exit /b 1
