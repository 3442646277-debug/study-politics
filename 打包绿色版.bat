@echo off
chcp 936 >nul
setlocal
cd /d "%~dp0"
set "VER=2.0.0"
set "NAME=苏一考研政治_%VER%_绿色版"
echo ================================================
echo   苏一考研政治 · 打包免安装绿色版
echo ================================================
echo.

where cargo >nul 2>nul
if errorlevel 1 (
  echo [1/3] 没检测到 Rust，正在自动安装（约 5-10 分钟，需联网）...
  powershell -NoProfile -ExecutionPolicy Bypass -Command "iwr https://win.rustup.rs -UseBasicParsing -OutFile $env:TEMP\rustup-init.exe; Start-Process -Wait $env:TEMP\rustup-init.exe -ArgumentList '-y'"
  set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
  where cargo >nul 2>nul
  if errorlevel 1 ( echo Rust 安装失败，检查网络后重试 & pause & exit /b 1 )
) else (
  echo [1/3] 已检测到 Rust
)

echo [2/3] 检查打包工具 tauri-cli（第一次较慢）
cargo tauri --version >nul 2>nul
if errorlevel 1 (
  cargo install tauri-cli --version "^2" --locked
  if errorlevel 1 ( echo tauri-cli 安装失败，检查网络后重试 & pause & exit /b 1 )
)

echo [3/3] 编译中（不生成安装包），请稍候...
if exist "src-tauri\resources\data" rmdir /s /q "src-tauri\resources\data"
xcopy "data" "src-tauri\resources\data" /E /I /Y >nul
pushd src-tauri
cargo tauri build --no-bundle
if errorlevel 1 ( popd & echo 编译失败 & pause & exit /b 1 )
popd

echo 整理绿色版目录...
if exist "输出" if exist "输出\%NAME%" rmdir /s /q "输出\%NAME%"
if not exist "输出" mkdir "输出"
mkdir "输出\%NAME%"
if exist "src-tauri\target\release\suyi-kaoyan.exe" copy /y "src-tauri\target\release\suyi-kaoyan.exe" "输出\%NAME%\苏一考研政治.exe" >nul
if not exist "输出\%NAME%\苏一考研政治.exe" if exist "src-tauri\target\release\苏一考研政治.exe" copy /y "src-tauri\target\release\苏一考研政治.exe" "输出\%NAME%\苏一考研政治.exe" >nul
if not exist "输出\%NAME%\苏一考研政治.exe" ( echo 没找到编译出来的 exe，请把 src-tauri\target\release 里的内容截图发我 & pause & exit /b 1 )
xcopy "data" "输出\%NAME%\data" /E /I /Y >nul
if exist "使用说明.txt" copy /y "使用说明.txt" "输出\%NAME%\使用说明.txt" >nul
rmdir /s /q "src-tauri\resources\data" 2>nul

echo 压缩成 zip...
if exist "输出\%NAME%.zip" del /q "输出\%NAME%.zip"
powershell -NoProfile -ExecutionPolicy Bypass -Command "Compress-Archive -Path '输出\%NAME%' -DestinationPath '输出\%NAME%.zip' -Force"
if errorlevel 1 ( echo 压缩失败，但文件夹已经好了：输出\%NAME% & pause & exit /b 1 )

echo.
echo 打包完成！成品在：%~dp0输出\%NAME%.zip
echo 直接把这个 zip 发出去就行，别人解压即用。
start "" "%~dp0输出"
pause
