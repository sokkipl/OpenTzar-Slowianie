@echo off
setlocal
if "%~1"=="" (
  echo Przeciagnij plik WMP na START_EDYTOR_DEV01.cmd.
  echo To jest test edytora, nie aktualizacja gry.
  pause
  exit /b 2
)
set "MAP=%~f1"
if not exist "%MAP%" (
  echo Nie znaleziono mapy.
  pause
  exit /b 2
)
cd /d "%~dp0"
start "" /wait "%~dp0OpenTzar.exe" --ot-check-assets
if errorlevel 1 goto failed
start "" /wait "%~dp0OpenTzar.exe" --root "%~dp0." --editor "%MAP%"
if errorlevel 1 goto failed
exit /b 0
:failed
echo Blad edytora. Sprawdz log OpenTzar i wyslij go do testow.
pause
exit /b 1
