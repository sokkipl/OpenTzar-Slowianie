@echo off
setlocal
pushd "%~dp0" || exit /b 1
if not exist "OpenTzar_Legacy_RENDER_DIAG.exe" (
  echo Missing OpenTzar_Legacy_RENDER_DIAG.exe
  popd
  exit /b 2
)
set "OT_RENDERER=opengl"
set "OT_FPS_DIAG=1"
>>"FPS_TEST3_RENDER.log" echo ==== Legacy GPU TEST3 RENDER DIAG %DATE% %TIME% ====
start "" /wait "OpenTzar_Legacy_RENDER_DIAG.exe"
set "RESULT=%ERRORLEVEL%"
>>"FPS_TEST3_RENDER.log" echo Exit code: %RESULT%
popd
exit /b %RESULT%
