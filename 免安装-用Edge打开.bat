@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"
set "EDGE=%ProgramFiles(x86)%\Microsoft\Edge\Application\msedge.exe"
if not exist "%EDGE%" set "EDGE=%ProgramFiles%\Microsoft\Edge\Application\msedge.exe"
if not exist "%EDGE%" (
  echo 没找到 Edge 浏览器，可直接双击 ui\index.html 用任意浏览器打开
  pause & exit /b 1
)
start "" "%EDGE%" --app="file:///%cd:\=/%/ui/index.html" --allow-file-access-from-files --window-size=1320,900
