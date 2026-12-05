@echo off
setlocal
cd /d "%~dp0"
if not exist "OpenTzar.exe" (
  echo Rozpakuj paczke do kopii folderu OpenTzar WMP-1.
  pause
  exit /b 1
)
set "OT_PF_MOD="
set "OT_PF_PERF_LOG="
set "OT_PF_DIAG_LOG="
set "SWITCH=Mods\Pathfinding\enabled.txt"
if exist "%SWITCH%" type "%SWITCH%"
echo.
echo 1. Graj z wlaczonym modulem ^(zapamietaj^)
echo 2. Graj z wylaczonym modulem ^(zapamietaj^)
echo 3. Pomiar ON ^(bez zmiany ustawienia^)
echo 4. Pomiar OFF ^(bez zmiany ustawienia^)
echo 5. Porownaj zapisane pomiary
choice /C 12345 /N /M "Wybierz 1-5: "
if errorlevel 5 goto compare
if errorlevel 4 goto off
if errorlevel 3 goto on
if errorlevel 2 goto disable
if errorlevel 1 goto enable
exit /b 1
:enable
if not exist "Mods\Pathfinding" mkdir "Mods\Pathfinding"
>"%SWITCH%" echo 1
if errorlevel 1 goto write_error
goto play
:disable
if not exist "Mods\Pathfinding" mkdir "Mods\Pathfinding"
>"%SWITCH%" echo 0
if errorlevel 1 goto write_error
goto play
:on
set "OT_PF_MOD=1"
set "OT_PF_PERF_LOG=%~dp0PATHFINDING_PERF_ON.log"
goto play
:off
set "OT_PF_MOD=0"
set "OT_PF_PERF_LOG=%~dp0PATHFINDING_PERF_OFF.log"
goto play
:compare
powershell -NoProfile -File "%~dp0POROWNAJ_PATHFINDING.ps1"
pause
exit /b
:write_error
echo Nie mozna zapisac ustawienia moda. Sprawdz uprawnienia folderu.
pause
exit /b 1
:play
start "" /wait "%~dp0OpenTzar_PATHFINDING_MOD_01.exe" --root "%~dp0." --skip-intro
exit /b %errorlevel%
