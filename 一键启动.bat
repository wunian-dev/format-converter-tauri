@echo off
setlocal
cd /d "%~dp0"

set "NODE_DIR=%LOCALAPPDATA%\Programs\nodejs"
set "NPM=npm"

where npm >nul 2>nul
if errorlevel 1 (
  if exist "%NODE_DIR%\npm.cmd" (
    set "PATH=%NODE_DIR%;%PATH%"
    set "NPM=%NODE_DIR%\npm.cmd"
  ) else (
    echo [错误] 没有找到 Node.js / npm。
    echo 请安装 Node.js 18 或更高版本：https://nodejs.org/
    echo 或把便携版解压到：%NODE_DIR%
    pause
    exit /b 1
  )
)

if not exist "node_modules" (
  echo 首次运行，正在安装前端依赖...
  call "%NPM%" install
  if errorlevel 1 (
    echo [错误] 依赖安装失败，请查看上面的日志。
    pause
    exit /b 1
  )
)

echo 正在启动 Tauri 开发模式...
echo 首次编译需要几分钟，请耐心等待。
if defined FC_SKIP_RUN (
  echo [检查模式] 环境正常，已跳过启动。
  exit /b 0
)

call "%NPM%" run tauri dev
set "CODE=%errorlevel%"
if not "%CODE%"=="0" (
  echo.
  echo [提示] 启动失败，错误码 %CODE%。
  echo 若提示 不是内部或外部命令，请确认 Rust 与 Node 已在 PATH 中。
  echo 其他错误请把上面最后 20 行日志发给助手定位。
  pause
)
endlocal
