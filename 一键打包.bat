@echo off
chcp 936 >nul
setlocal
cd /d "%~dp0"
set "VER=2.0.0"
set "NAME=苏一考研政治_%VER%_安装包"
echo ================================================
echo   苏一考研政治 · 打包安装版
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

echo [3/3] 同步数据并编译安装包，请稍候...
if exist "src-tauri\resources\data" rmdir /s /q "src-tauri\resources\data"
xcopy "data" "src-tauri\resources\data" /E /I /Y >nul
pushd src-tauri
cargo tauri build
if errorlevel 1 ( popd & echo 编译失败 & pause & exit /b 1 )
popd
rmdir /s /q "src-tauri\resources\data" 2>nul

echo 整理成品...
if not exist "输出" mkdir "输出"
copy /y "src-tauri\target\release\bundle\nsis\*.exe" "输出\%NAME%.exe" >nul
if not exist "输出\%NAME%.exe" ( echo 没找到 nsis 安装包，看看 src-tauri\target\release\bundle\nsis\ 里有什么 & pause & exit /b 1 )
if exist "输出\%NAME%.exe.zip" del /q "输出\%NAME%.exe.zip"
powershell -NoProfile -ExecutionPolicy Bypass -Command "Compress-Archive -Path '输出\%NAME%.exe' -DestinationPath '输出\%NAME%.exe.zip' -Force"
if errorlevel 1 ( echo 压缩失败，但 exe 已经好了：输出\%NAME%.exe & pause & exit /b 1 )

echo.
echo 打包完成！成品在：%~dp0输出\%NAME%.exe.zip
start "" "%~dp0输出"
pause
