use crate::types::{CoreEvent, CoreMessage, RpcError};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct CorePaths {
    pub app_root: PathBuf,
    pub node_exe: PathBuf,
    pub stdio_js: PathBuf,
}

pub fn resolve_core_paths() -> Result<CorePaths, String> {
    let exe_path = std::env::current_exe().map_err(|e| format!("无法获取可执行文件路径: {e}"))?;
    let exe_dir = exe_path
        .parent()
        .ok_or_else(|| "无法解析程序所在目录".to_string())?
        .to_path_buf();

    // Check CLI --app-root first
    let args: Vec<String> = std::env::args().collect();
    let cli_app_root = args
        .iter()
        .position(|a| a == "--app-root")
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from);

    let env_app_root = std::env::var("AGENT98_APP_ROOT").ok().map(PathBuf::from);

    // Portable layout: <exe_dir>/runtime/node.exe & <exe_dir>/resources/core/dist/stdio.js
    let portable_node = exe_dir.join("runtime").join("node.exe");
    let portable_stdio = exe_dir.join("resources").join("core").join("dist").join("stdio.js");

    if portable_node.exists() && portable_stdio.exists() {
        let app_root = cli_app_root.or(env_app_root).unwrap_or(exe_dir);
        return Ok(CorePaths {
            app_root,
            node_exe: portable_node,
            stdio_js: portable_stdio,
        });
    }

    // Dev layout: walk up from exe_dir or cwd to find dist/stdio.js
    let mut candidates = Vec::new();
    let mut cur = Some(exe_dir.as_path());
    while let Some(dir) = cur {
        candidates.push(dir.to_path_buf());
        cur = dir.parent();
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd);
    }

    for dir in candidates {
        let stdio = dir.join("dist").join("stdio.js");
        if stdio.exists() {
            let app_root = cli_app_root.or(env_app_root).unwrap_or(dir);
            return Ok(CorePaths {
                app_root,
                node_exe: PathBuf::from("node"),
                stdio_js: stdio,
            });
        }
    }

    Err("找不到核心入口 dist/stdio.js，请先执行 npm run build:core 或检查便携包完整性。".to_string())
}

pub fn check_data_writable(app_root: &Path) -> Result<PathBuf, String> {
    let data_root = app_root.join("data");
    std::fs::create_dir_all(&data_root).map_err(|e| {
        format!(
            "无法在程序目录创建数据目录：\n{}\n\n原因：{e}\n\nOLD agent 采用便携数据模式，不会静默回退到用户目录。请将程序移动到可写文件夹后重试。",
            data_root.display()
        )
    })?;
    let probe = data_root.join(format!(".write-check-{}", std::process::id()));
    std::fs::write(&probe, b"ok").map_err(|e| {
        format!(
            "程序数据目录不可写：\n{}\n\n原因：{e}\n\nOLD agent 采用便携数据模式，不会静默回退到用户目录。请将程序移动到可写文件夹后重试。",
            data_root.display()
        )
    })?;
    let _ = std::fs::remove_file(&probe);
    Ok(data_root)
}

pub struct CoreClient {
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    child: Arc<Mutex<Option<Child>>>,
    rx: Receiver<CoreMessage>,
    next_id: AtomicU64,
    repaint_ctx: Arc<Mutex<Option<egui::Context>>>,
}

impl CoreClient {
    pub fn spawn(paths: &CorePaths) -> Result<Self, String> {
        let mut cmd = Command::new(&paths.node_exe);
        cmd.arg(&paths.stdio_js)
            .arg("--app-root")
            .arg(&paths.app_root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("无法启动核心进程 ({}): {e}", paths.node_exe.display()))?;

        let stdin = child.stdin.take().ok_or("无法获取核心进程 stdin")?;
        let stdout = child.stdout.take().ok_or("无法获取核心进程 stdout")?;
        let stderr = child.stderr.take();

        let (tx, rx): (Sender<CoreMessage>, Receiver<CoreMessage>) = mpsc::channel();
        let repaint_ctx: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
        let repaint_clone = Arc::clone(&repaint_ctx);

        // Drain stderr so the pipe never blocks; keep last lines for error reporting
        let last_stderr = Arc::new(Mutex::new(String::new()));
        if let Some(err_stream) = stderr {
            let err_buf = Arc::clone(&last_stderr);
            thread::spawn(move || {
                let reader = BufReader::new(err_stream);
                for line in reader.lines().map_while(Result::ok) {
                    if let Ok(mut guard) = err_buf.lock() {
                        if guard.len() > 2048 {
                            guard.clear();
                        }
                        if !guard.is_empty() {
                            guard.push('\n');
                        }
                        guard.push_str(&line);
                    }
                }
            });
        }

        // Read JSON Lines from stdout
        let err_for_close = Arc::clone(&last_stderr);
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
                    if let Some(ev_val) = val.get("event") {
                        if let Ok(ev) = serde_json::from_value::<CoreEvent>(ev_val.clone()) {
                            let _ = tx.send(CoreMessage::Event(ev));
                        }
                    } else if let Some(id) = val.get("id").and_then(|v| v.as_u64()) {
                        if let Some(err_val) = val.get("error") {
                            let err = serde_json::from_value::<RpcError>(err_val.clone()).unwrap_or(RpcError {
                                code: "UNKNOWN".into(),
                                message: err_val.to_string(),
                            });
                            let _ = tx.send(CoreMessage::Response { id, result: Err(err) });
                        } else {
                            let res = val.get("result").cloned().unwrap_or(Value::Null);
                            let _ = tx.send(CoreMessage::Response { id, result: Ok(res) });
                        }
                    }
                    if let Ok(guard) = repaint_clone.lock() {
                        if let Some(ctx) = guard.as_ref() {
                            ctx.request_repaint();
                        }
                    }
                }
            }
            let detail = err_for_close
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            let _ = tx.send(CoreMessage::Disconnected(detail));
            if let Ok(guard) = repaint_clone.lock() {
                if let Some(ctx) = guard.as_ref() {
                    ctx.request_repaint();
                }
            }
        });

        Ok(Self {
            stdin: Arc::new(Mutex::new(Some(stdin))),
            child: Arc::new(Mutex::new(Some(child))),
            rx,
            next_id: AtomicU64::new(1),
            repaint_ctx,
        })
    }

    pub fn set_repaint_ctx(&self, ctx: egui::Context) {
        if let Ok(mut guard) = self.repaint_ctx.lock() {
            *guard = Some(ctx);
        }
    }

    pub fn send_request(&self, method: &str, params: Value) -> Result<u64, String> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let payload = json!({ "id": id, "method": method, "params": params });
        let mut line = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        line.push('\n');
        let mut guard = self.stdin.lock().map_err(|_| "stdin 锁异常".to_string())?;
        let stdin = guard.as_mut().ok_or("核心连接已关闭")?;
        stdin.write_all(line.as_bytes()).map_err(|e| format!("写入核心请求失败: {e}"))?;
        stdin.flush().map_err(|e| format!("刷新核心请求失败: {e}"))?;
        Ok(id)
    }

    /// Blocking request helper for CLI smoke-test mode
    pub fn request_blocking(&self, method: &str, params: Value) -> Result<Value, String> {
        let target_id = self.send_request(method, params)?;
        loop {
            match self.rx.recv() {
                Ok(CoreMessage::Response { id, result }) if id == target_id => {
                    return result.map_err(|e| format!("{}: {}", e.code, e.message));
                }
                Ok(CoreMessage::Disconnected(detail)) => {
                    return Err(format!("核心进程已退出: {detail}"));
                }
                Ok(_) => continue,
                Err(_) => return Err("核心通道意外关闭".to_string()),
            }
        }
    }

    pub fn try_recv(&self) -> Option<CoreMessage> {
        self.rx.try_recv().ok()
    }

    pub fn shutdown(&self) {
        // Closing stdin signals dist/stdio.js to run core.close() and release locks cleanly
        if let Ok(mut guard) = self.stdin.lock() {
            let _ = guard.take();
        }
        if let Ok(mut guard) = self.child.lock() {
            if let Some(mut child) = guard.take() {
                for _ in 0..40 {
                    if let Ok(Some(_)) = child.try_wait() {
                        return;
                    }
                    thread::sleep(std::time::Duration::from_millis(50));
                }
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

impl Drop for CoreClient {
    fn drop(&mut self) {
        self.shutdown();
    }
}
