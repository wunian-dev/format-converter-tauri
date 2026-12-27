//! 子进程执行：隐藏控制台窗口、按行回传输出、支持超时与取消

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn base_command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub struct RunOutcome {
    pub ok: bool,
    /// 失败时保留的最后若干行输出，便于给出可读原因
    pub tail: String,
}

/// 执行命令并把 stderr 的每一行交给 `on_line`（ffmpeg 的 time= 就解析自这里）
pub fn run_streaming<F>(
    program: &Path,
    args: &[String],
    cancel: &AtomicBool,
    mut on_line: F,
) -> Result<RunOutcome, String>
where
    F: FnMut(&str),
{
    if cancel.load(Ordering::Relaxed) {
        return Err("任务已取消".into());
    }
    let mut child = base_command(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("无法启动 {}：{e}", program.display()))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let stdout_handle = stdout.map(|out| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let mut reader = BufReader::new(out);
            let _ = reader.read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).into_owned()
        })
    });

    let mut tail: VecDeque<String> = VecDeque::with_capacity(16);
    let mut cancelled = false;
    if let Some(err) = stderr {
        // 按字节读行再 lossy 解码：ffmpeg 输出含 GBK 中文路径时不会提前终止 stderr 读取
        let mut reader = BufReader::new(err);
        let mut raw_line = Vec::new();
        loop {
            raw_line.clear();
            match reader.read_until(b'\n', &mut raw_line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            if cancel.load(Ordering::Relaxed) {
                let _ = child.kill();
                cancelled = true;
                break;
            }
            let line = String::from_utf8_lossy(&raw_line)
                .trim_end_matches(['\r', '\n'])
                .to_string();
            on_line(&line);
            tail.push_back(line);
            if tail.len() > 12 {
                tail.pop_front();
            }
        }
    }

    let status = child
        .wait()
        .map_err(|e| format!("等待进程结束失败：{e}"))?;
    if let Some(handle) = stdout_handle {
        let _ = handle.join();
    }
    if cancelled {
        return Err("任务已取消".into());
    }
    let tail_text = tail
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" / ");
    Ok(RunOutcome {
        ok: status.success(),
        tail: tail_text.chars().take(320).collect(),
    })
}

/// 执行命令并收集完整输出（用于 LibreOffice / ffprobe 这类一次性调用）
pub fn run_capture(program: &Path, args: &[String], timeout_secs: u64) -> Result<(bool, String), String> {
    let mut child = base_command(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("无法启动 {}：{e}", program.display()))?;

    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    // 输出量很小，直接在后台线程里读，避免管道写满导致子进程阻塞
    let out_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut s) = stdout.take() {
            let _ = s.read_to_end(&mut buf);
        }
        String::from_utf8_lossy(&buf).into_owned()
    });
    let err_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut s) = stderr.take() {
            let _ = s.read_to_end(&mut buf);
        }
        String::from_utf8_lossy(&buf).into_owned()
    });

    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(40));
            }
            Err(e) => return Err(format!("等待进程失败：{e}")),
        }
    }

    let out = out_handle.join().unwrap_or_default();
    let err = err_handle.join().unwrap_or_default();
    if timed_out {
        return Err("命令执行超时".into());
    }
    let code_ok = child
        .try_wait()
        .ok()
        .flatten()
        .map(|s| s.success())
        .unwrap_or(false);
    let combined = format!("{out}\n{err}");
    Ok((code_ok, combined))
}

/// 在 PATH 中查找可执行文件
pub fn which(name: &str) -> Option<std::path::PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{name}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}
