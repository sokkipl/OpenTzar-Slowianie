@echo off
setlocal
cd /d "%~dp0"
if not exist "OpenTzar.exe" goto WRONG_FOLDER
if not exist "opentzar-pathfinding-v1.txt" goto WRONG_FOLDER
if not exist "opentzar-formations-v1.txt" goto WRONG_FOLDER
if not exist "OpenTzar_SI_SLOWIAN_TEST02.exe" goto WRONG_FOLDER
if not exist "SI_TEST02_USERDATA" mkdir "SI_TEST02_USERDATA"
if not exist "SI_TEST02_USERDATA\settings.json" if exist "%LOCALAPPDATA%\OpenTzar\Player\UserData\settings.json" copy "%LOCALAPPDATA%\OpenTzar\Player\UserData\settings.json" "SI_TEST02_USERDATA\settings.json" >nul
start "" /wait "%CD%\OpenTzar_SI_SLOWIAN_TEST02.exe" --root "%CD%\SI_TEST02_USERDATA" --skip-intro
exit /b %errorlevel%
:WRONG_FOLDER
echo Rozpakuj paczke do kopii folderu gry OpenTzar WMP-1.6, obok OpenTzar.exe.
pause
exit /b 1
