@echo off
setlocal
cd /d "%~dp0"
if not exist "opentzar-pathfinding-v1.txt" (
    echo Rozpakuj paczke do kopii folderu OpenTzar WMP-1.2, obok OpenTzar.exe.
    pause
    exit /b 1
)
if not exist "OpenTzar_SZYKI_TEST01.exe" (
    echo Brakuje pliku OpenTzar_SZYKI_TEST01.exe.
    pause
    exit /b 1
)
set "OT_PF_MOD=1"
set "OT_FORMATIONS=1"
start "" /wait "%CD%\OpenTzar_SZYKI_TEST01.exe" --root "%CD%"
set "OT_EXIT=%errorlevel%"
if not "%OT_EXIT%"=="0" (
    echo Gra zakonczyla sie z kodem %OT_EXIT%.
    pause
)
exit /b %OT_EXIT%
