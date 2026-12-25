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

if defined FC_SKIP_RUN (
  echo [检查模式] 环境正常，已跳过打包。
  exit /b 0
)

echo 开始构建 Windows 安装包（NSIS）...
echo 首次 release 编译耗时较长，请耐心等待，不要关闭窗口。
call "%NPM%" run tauri build
if errorlevel 1 (
  echo [错误] 安装包打包失败，请查看上面的日志。
  pause
  exit /b 1
)

echo 正在生成便携版压缩包并归集产物到「发布包」目录...
set "PY=py -3"
where py >nul 2>nul
if errorlevel 1 set "PY=python"
%PY% scripts\make_portable.py
if errorlevel 1 (
  echo [错误] 便携版组装失败。
  pause
  exit /b 1
)

echo 全部打包完成！产物位于「发布包」文件夹：
dir /b "发布包\*.exe" "发布包\*.zip" 2>nul
pause
endlocal
