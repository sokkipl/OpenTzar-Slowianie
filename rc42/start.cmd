@echo off
setlocal
cd /d "%~dp0"
echo OpenTzar FINAL RC1 - WMP-1.7.28
echo 1 - klasyczne 1v1
echo 2 - klasyczne 1v1 + TV Tzar
echo 3 - wszystkie mody, 1v1 + TV Tzar
echo 4 - sam test lobby
choice /C 1234 /N /M "Wybierz: "
if errorlevel 4 goto lobby
if errorlevel 3 goto expanded
if errorlevel 2 goto tv
set "OT_MULTI_PROFILE=0"
OpenTzar-FINAL-RC1.exe
goto done
:tv
set "OT_MULTI_PROFILE=0"
OpenTzar-FINAL-RC1.exe --tv
goto done
:expanded
set "OT_MULTI_PROFILE=255"
OpenTzar-FINAL-RC1.exe --tv
goto done
:lobby
set "OT_MULTI_PROFILE=0"
OpenTzar-FINAL-RC1.exe --check --tv
:done
if errorlevel 1 echo Test nie powiodl sie.
pause
