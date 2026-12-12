@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "OT_RENDERER=auto"
set "OT_PF_MOD=1"
set "OT_FORMATIONS=1"
set "OT_FPS_DIAG=1"
set "ROOT=%~dp0Dane_testu"
if not exist "%ROOT%" mkdir "%ROOT%"
if not exist "%ROOT%" goto fail
cd /d "%~dp0__DIR__" || goto fail
if not exist "OpenTzar.exe" goto fail
start "" /wait "%CD%\OpenTzar.exe" --ot-check-assets
if errorlevel 1 goto fail
if /I "%~1"=="--check" exit /b 0
if exist "FPS_TEST3_RENDER.log" ren "FPS_TEST3_RENDER.log" "archiwum-%RANDOM%-%RANDOM%.log"
if exist "FPS_TEST3_RENDER.log" goto fail
echo OpenTzar __DIR__ - pomiar FPS, ruch i szyki wlaczone
start "" /wait "%CD%\OpenTzar.exe" --root "%ROOT%" --skip-intro
if errorlevel 1 goto fail
exit /b 0
:fail
echo Nie udalo sie uruchomic testu. Sprawdz rozpakowanie i pliki diagnostyczne.
if /I "%~1"=="--check" exit /b 1
pause
exit /b 1
