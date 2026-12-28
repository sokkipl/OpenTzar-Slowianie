@echo off
setlocal
cd /d "%~dp0"
title OpenTzar TEST35
set "CSC=%WINDIR%\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
if not exist "%CSC%" (
 echo Brak kompilatora .NET Framework 4.x dla Windows x64.
 goto problem
)
echo OpenTzar TEST35 - przygotowanie launchera...
"%CSC%" /nologo /target:exe /main:Pair35 /platform:x64 /optimize+ /codepage:65001 /out:OpenTzar-TEST35.exe /resource:ui\stone.jpg,neutral.stone /resource:src\footer.jpg,launcher.footer /reference:System.dll /reference:System.Core.dll /reference:System.Drawing.dll /reference:System.Windows.Forms.dll /reference:System.Web.Extensions.dll /reference:System.IO.Compression.dll /reference:System.IO.Compression.FileSystem.dll /reference:System.Security.dll /reference:Microsoft.Web.WebView2.Core.dll /reference:Microsoft.Web.WebView2.WinForms.dll src\Stone.cs src\Portal.cs src\Pair.cs
if errorlevel 1 goto problem
if /I "%~1"=="check" goto check
echo.
echo 1 - Dwa okna graczy 1v1
echo 2 - Dwa okna graczy i TV Tzar
echo 3 - Sprawdz lobby bez uruchamiania gry
choice /C 123 /N /M "Wybierz 1, 2 lub 3: "
if errorlevel 3 goto check
if errorlevel 2 goto tv
OpenTzar-TEST35.exe
goto done
:tv
OpenTzar-TEST35.exe --tv
goto done
:check
OpenTzar-TEST35.exe --check --tv
:done
if errorlevel 1 goto problem
if /I not "%~1"=="check" pause
exit /b 0
:problem
echo Test przerwany. Sprawdz komunikat powyzej.
if /I not "%~1"=="check" pause
exit /b 1
