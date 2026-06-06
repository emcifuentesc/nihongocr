use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

pub struct SidecarManager {
    request_tx: mpsc::UnboundedSender<serde_json::Value>,
}

impl SidecarManager {
    pub async fn spawn(app: &AppHandle) -> Result<Self, String> {
        let sidecar_path = resolve_sidecar_path(app)?;

        let mut child = Command::new(sidecar_path)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to spawn sidecar: {}", e))?;

        let stdin = child.stdin.take().ok_or("Failed to get stdin")?;
        let stdout = child.stdout.take().ok_or("Failed to get stdout")?;
        let stderr = child.stderr.take().ok_or("Failed to get stderr")?;

        let (tx, mut rx) = mpsc::unbounded_channel::<serde_json::Value>();

        // Stdin writer task
        tokio::spawn(async move {
            let mut stdin = stdin;
            while let Some(request) = rx.recv().await {
                if let Ok(line) = serde_json::to_string(&request) {
                    let _ = stdin.write_all((line + "\n").as_bytes()).await;
                    let _ = stdin.flush().await;
                }
            }
        });

        // Stdout reader task → emits Tauri events
        let app_handle = app.clone();
        tokio::spawn(async move {
            let reader = BufReader::new(stdout);
            let mut lines = reader.lines();
            while let Ok(Some(line)) = lines.next_line().await {
                match serde_json::from_str::<serde_json::Value>(&line) {
                    Ok(json) => {
                        let _ = app_handle.emit("sidecar-message", json);
                    }
                    Err(e) => {
                        log::warn!("Sidecar stdout parse error: {} | line: {}", e, line);
                    }
                }
            }
            log::warn!("Sidecar stdout closed");
            let _ = app_handle.emit("sidecar-status", serde_json::json!({"status": "disconnected"}));
        });

        // Stderr reader task
        tokio::spawn(async move {
            let reader = BufReader::new(stderr);
            let mut lines = reader.lines();
            while let Ok(Some(line)) = lines.next_line().await {
                log::error!("[sidecar stderr] {}", line);
            }
        });

        Ok(Self { request_tx: tx })
    }

    pub fn send(&self, request: serde_json::Value) -> Result<(), String> {
        self.request_tx
            .send(request)
            .map_err(|e| format!("Failed to send request: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::process::Command;

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Runtime::new().unwrap()
    }

    #[test]
    fn test_ndjson_ping_pong() {
        rt().block_on(async {
            let mut child = Command::new("bash")
                .arg("-c")
                .arg(r#"while read line; do echo '{"type":"pong"}'; done"#)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap();

            let mut stdin = child.stdin.take().unwrap();
            let stdout = child.stdout.take().unwrap();

            let request = serde_json::json!({"type": "ping"});
            let line = serde_json::to_string(&request).unwrap() + "\n";
            stdin.write_all(line.as_bytes()).await.unwrap();
            stdin.flush().await.unwrap();

            let mut reader = BufReader::new(stdout).lines();
            let response_line = reader.next_line().await.unwrap().unwrap();
            let response: serde_json::Value = serde_json::from_str(&response_line).unwrap();

            assert_eq!(response["type"], "pong");
        });
    }

    #[test]
    fn test_ndjson_status_sequence() {
        rt().block_on(async {
            let mut child = Command::new("bash")
                .arg("-c")
                .arg(r#"echo '{"type":"status","status":"loading"}'; echo '{"type":"status","status":"ready"}'; while read line; do echo '{"type":"ok"}'; done"#)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap();

            let stdin = child.stdin.take().unwrap();
            let stdout = child.stdout.take().unwrap();

            let mut reader = BufReader::new(stdout).lines();
            let line1 = reader.next_line().await.unwrap().unwrap();
            let json1: serde_json::Value = serde_json::from_str(&line1).unwrap();
            assert_eq!(json1["status"], "loading");

            let line2 = reader.next_line().await.unwrap().unwrap();
            let json2: serde_json::Value = serde_json::from_str(&line2).unwrap();
            assert_eq!(json2["status"], "ready");

            drop(stdin);
        });
    }
}

fn resolve_sidecar_path(app: &AppHandle) -> Result<PathBuf, String> {
    let resource_dir = app
        .path()
        .resource_dir()
        .map_err(|e| format!("Failed to get resource dir: {}", e))?;

    let sidecar_path = resource_dir.join("binaries/python-worker");

    if sidecar_path.exists() {
        return Ok(sidecar_path);
    }

    // Fallback for development: try relative to project root
    if cfg!(debug_assertions) {
        let fallback = resource_dir.join("../binaries/python-worker");
        if fallback.exists() {
            return Ok(fallback);
        }
    }

    Err(format!(
        "Sidecar binary not found at: {}",
        sidecar_path.display()
    ))
}
