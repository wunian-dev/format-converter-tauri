//! 任务调度：登记 job_id、后台线程执行、取消令牌、进度 / 结束事件

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager};

use crate::engine::{binaries::Binaries, formats, pathutil};
use crate::model::{FailureItem, FinishedPayload, JobRequest, ProgressPayload};

/// 任务注册表：job_id → 取消令牌
#[derive(Clone)]
pub struct JobRegistry {
    active: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
}

impl Default for JobRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl JobRegistry {
    pub fn new() -> Self {
        Self {
            active: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn insert(&self, id: &str) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        self.active
            .lock()
            .unwrap()
            .insert(id.to_string(), flag.clone());
        flag
    }

    pub fn cancel(&self, id: &str) {
        if let Some(flag) = self.active.lock().unwrap().get(id) {
            flag.store(true, Ordering::Relaxed);
        }
    }

    fn remove(&self, id: &str) {
        self.active.lock().unwrap().remove(id);
    }
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn lock_shared<'a, T>(m: &'a Mutex<T>) -> std::sync::MutexGuard<'a, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn emit_progress(
    app: &AppHandle,
    job_id: &str,
    file_index: usize,
    file_total: usize,
    file_name: &str,
    file_percent: u32,
    message: &str,
) {
    emit_progress_with_overall(app, job_id, file_index, file_total, file_name, file_percent, message, None);
}

#[allow(clippy::too_many_arguments)]
fn emit_progress_with_overall(
    app: &AppHandle,
    job_id: &str,
    file_index: usize,
    file_total: usize,
    file_name: &str,
    file_percent: u32,
    message: &str,
    overall_override: Option<f64>,
) {
    let overall = overall_override.unwrap_or_else(|| {
        if file_total == 0 {
            0.0
        } else {
            ((file_index as f64 - 1.0) + file_percent as f64 / 100.0) / file_total as f64 * 100.0
        }
    });
    let _ = app.emit(
        "job:progress",
        ProgressPayload {
            job_id: job_id.to_string(),
            overall: overall.clamp(0.0, 100.0) as u32,
            file_index,
            file_total,
            file_name: file_name.to_string(),
            file_percent,
            message: message.to_string(),
        },
    );
}

fn snapshot_dir(dir: &Path) -> HashSet<PathBuf> {
    let mut set = HashSet::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            set.insert(entry.path());
        }
    }
    set
}

fn resolve_output_dir(request: &JobRequest) -> Result<PathBuf, String> {
    let trimmed = request.output_dir.trim();
    if trimmed.is_empty() {
        let first = request
            .files
            .first()
            .ok_or_else(|| "任务没有可处理的文件".to_string())?;
        let parent = Path::new(first)
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        return Ok(parent);
    }
    let dir = PathBuf::from(trimmed);
    std::fs::create_dir_all(&dir).map_err(|e| format!("无法创建输出目录：{e}"))?;
    Ok(dir)
}

/// 校验并启动任务，立即返回 job_id；实际工作在后台线程执行
pub fn start(app: AppHandle, registry: &JobRegistry, request: JobRequest) -> Result<String, String> {
    if request.files.is_empty() {
        return Err("请先添加文件".into());
    }
    let mode = request.mode.trim().to_ascii_lowercase();
    if mode != "convert" && mode != "compress" {
        return Err(format!("未知任务模式：{}", request.mode));
    }
    let target = crate::engine::normalize_target(&request.target_format);
    if target.is_empty() {
        return Err("请选择目标格式".into());
    }
    if mode == "compress" && request.target_bytes == 0 {
        return Err("请输入大于 0 的目标大小".into());
    }
    for path in &request.files {
        if !Path::new(path).is_file() {
            return Err(format!("文件不存在：{path}"));
        }
    }

    let output_dir = resolve_output_dir(&request)?;

    let job_id = format!("job-{}-{}", std::process::id(), now_millis());
    let cancel = registry.insert(&job_id);
    let registry_cleanup = registry.clone();
    let id_for_thread = job_id.clone();

    std::thread::Builder::new()
        .name(job_id.clone())
        .spawn(move || {
            run_job(
                app,
                id_for_thread.clone(),
                request,
                mode,
                target,
                output_dir,
                cancel,
            );
            registry_cleanup.remove(&id_for_thread);
        })
        .map_err(|e| format!("无法启动转换线程：{e}"))?;

    Ok(job_id)
}

#[allow(clippy::too_many_arguments)]
fn run_job(
    app: AppHandle,
    job_id: String,
    request: JobRequest,
    mode: String,
    target: String,
    output_dir: PathBuf,
    cancel: Arc<AtomicBool>,
) {
    let started = Instant::now();
    let files = request.files.clone();
    let total = files.len();
    let bins = Binaries::detect(app.path().resource_dir().ok().as_deref());

    // 并发工作线程数：图片/文本/PDF 并行收益明显；封顶 4 避免 ffmpeg/x264 与 LibreOffice 超订 CPU
    let cpu = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let worker_count = cpu.clamp(1, 4).min(total.max(1));

    struct Shared {
        success: usize,
        failures: Vec<FailureItem>,
        produced: Vec<String>,
        completed: usize,
        percents: Vec<u32>,
        processed: Vec<bool>,
        last_emit: Instant,
    }

    let next_index = AtomicUsize::new(0);
    let taken: Mutex<HashSet<String>> = Mutex::new(HashSet::new());
    // 已知文件集合：每次任务完成后在锁内做目录差集，保证并发下产物不重复、不遗漏
    let known_files: Mutex<HashSet<PathBuf>> = Mutex::new(snapshot_dir(&output_dir));
    let shared: Mutex<Shared> = Mutex::new(Shared {
        success: 0,
        failures: Vec::new(),
        produced: Vec::new(),
        completed: 0,
        percents: vec![0; total],
        processed: vec![false; total],
        last_emit: Instant::now() - std::time::Duration::from_millis(500),
    });

    emit_progress(
        &app,
        &job_id,
        1,
        total,
        files.first().map(|s| formats::file_name(s)).as_deref().unwrap_or(""),
        0,
        "准备中...",
    );

    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            let app = &app;
            let job_id = &job_id;
            let files = &files;
            let bins = &bins;
            let mode = &mode;
            let target = &target;
            let output_dir = &output_dir;
            let cancel = &cancel;
            let next_index = &next_index;
            let taken = &taken;
            let known_files = &known_files;
            let shared = &shared;
            let target_bytes = request.target_bytes;

            scope.spawn(move || loop {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let index = next_index.fetch_add(1, Ordering::Relaxed);
                if index >= files.len() {
                    break;
                }
                let input = &files[index];
                let name = formats::file_name(input);
                let stem = formats::stem(input);
                let source = Path::new(input);

                let output = {
                    let mut guard = lock_shared(&taken);
                    pathutil::unique_output(output_dir, &stem, target, &mut guard, Some(source))
                };

                let mut progress_fn = |percent: u32, message: &str| {
                    let now = Instant::now();
                    let snapshot = {
                        let mut st = lock_shared(&shared);
                        if let Some(slot) = st.percents.get_mut(index) {
                            *slot = (*slot).max(percent);
                        }
                        if percent < 100
                            && now.duration_since(st.last_emit).as_millis() < 60
                        {
                            None
                        } else {
                            st.last_emit = now;
                            let sum: u64 = st.percents.iter().map(|v| *v as u64).sum();
                            let overall = if total == 0 {
                                0.0
                            } else {
                                sum as f64 / (total as f64 * 100.0) * 100.0
                            };
                            let display_idx = (st.completed + 1).min(total.max(1));
                            let active: Vec<u32> = st
                                .percents
                                .iter()
                                .zip(st.processed.iter())
                                .filter(|(v, done)| !**done && **v > 0)
                                .map(|(v, _)| *v)
                                .collect();
                            let active_avg = if active.is_empty() {
                                percent
                            } else {
                                active.iter().map(|v| *v as u32).sum::<u32>()
                                    / active.len() as u32
                            };
                            Some((display_idx, active_avg.min(100), overall))
                        }
                    };
                    if let Some((idx_no, active_avg, overall)) = snapshot {
                        emit_progress_with_overall(
                            app,
                            job_id,
                            idx_no,
                            total,
                            &name,
                            active_avg,
                            message,
                            Some(overall),
                        );
                    }
                };

                // 单文件 panic 隔离：解码器内部 panic 只记为该文件失败，不影响其余 worker 与 job:finished 事件
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if mode == "compress" {
                        crate::engine::compress_one(
                            input,
                            &output,
                            target_bytes,
                            target,
                            bins,
                            cancel,
                            &mut progress_fn,
                        )
                    } else {
                        crate::engine::convert_one(
                            input,
                            &output,
                            target,
                            bins,
                            cancel,
                            &mut progress_fn,
                        )
                    }
                }))
                .unwrap_or_else(|_| Err("转换异常中断（文件可能已损坏或编码器内部错误）".into()));

                // 收尾：统计结果、锁内做目录差集收集新产物、发送聚合进度
                {
                    let after = snapshot_dir(output_dir);
                    let mut st = lock_shared(&shared);
                    st.processed[index] = true;
                    st.percents[index] = if result.is_ok() { 100 } else { st.percents[index] };

                    match &result {
                        Ok(_) => st.success += 1,
                        Err(reason) => {
                            if output.is_file() {
                                let _ = std::fs::remove_file(&output);
                            }
                            st.failures.push(FailureItem {
                                name: name.clone(),
                                reason: reason.clone(),
                            });
                        }
                    }

                    {
                        let mut known = lock_shared(&known_files);
                        let fresh: Vec<String> = after
                            .difference(&known)
                            .filter(|p| p.is_file())
                            .map(|p| pathutil::display(p))
                            .collect();
                        for p in &after {
                            known.insert(p.clone());
                        }
                        if result.is_ok() {
                            st.produced.extend(fresh);
                            if output.is_file() {
                                st.produced.push(pathutil::display(&output));
                            }
                        }
                    }

                    st.completed += 1;
                    st.produced.sort();
                    st.produced.dedup();

                    let sum: u64 = st.percents.iter().map(|v| *v as u64).sum();
                    let overall = if total == 0 {
                        100.0
                    } else {
                        sum as f64 / (total as f64 * 100.0) * 100.0
                    };
                    let display_idx = (st.completed + 1).min(total.max(1));
                    emit_progress_with_overall(
                        app,
                        job_id,
                        display_idx,
                        total,
                        &name,
                        0,
                        if result.is_ok() { "已完成" } else { "部分文件失败" },
                        Some(overall),
                    );
                }
            });
        }
    });

    // 取消时，未开始的文件统一记为「任务已取消」
    if cancel.load(Ordering::Relaxed) {
        let mut st = lock_shared(&shared);
        for index in 0..st.processed.len() {
            if !st.processed[index] {
                st.processed[index] = true;
                st.failures.push(FailureItem {
                    name: formats::file_name(&files[index]),
                    reason: "任务已取消".into(),
                });
            }
        }
    }

    let (success, mut failures, mut produced) = {
        let st = lock_shared(&shared);
        (
            st.success,
            st.failures.clone(),
            st.produced.clone(),
        )
    };
    produced.sort();
    produced.dedup();
    // 保持失败列表按原始输入顺序展示
    failures.sort_by_key(|f| {
        files
            .iter()
            .position(|p| formats::file_name(p) == f.name)
            .unwrap_or(usize::MAX)
    });

    let _ = app.emit(
        "job:finished",
        FinishedPayload {
            job_id,
            mode,
            total,
            success,
            failures,
            output_dir: pathutil::display(&output_dir),
            elapsed_ms: started.elapsed().as_millis() as u64,
            target_bytes: request.target_bytes,
            produced,
        },
    );
}
