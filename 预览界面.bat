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
    pause
    exit /b 1
  )
)

if not exist "node_modules" (
  echo 首次运行，正在安装前端依赖...
  call "%NPM%" install
  if errorlevel 1 (
    echo [错误] 依赖安装失败。
    pause
    exit /b 1
  )
)

if defined FC_SKIP_RUN (
  echo [检查模式] 环境正常，已跳过预览。
  exit /b 0
)

echo 正在启动前端预览（不依赖 Rust）...
start "格式转换-前端预览" cmd /k call "%NPM%" run dev
timeout /t 3 >nul
start "" "http://localhost:5273/"
endlocal