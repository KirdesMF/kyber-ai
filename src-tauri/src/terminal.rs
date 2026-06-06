use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    io::{Read, Write},
    path::PathBuf,
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter};

pub const TERMINAL_BUFFER_MAX_BYTES: usize = 256 * 1024;
const OUTPUT_FLUSH_MS: u64 = 16;

#[derive(Default)]
pub struct BoundedBuffer {
    bytes: VecDeque<u8>,
    len: usize,
    max: usize,
}
impl BoundedBuffer {
    pub fn new(max: usize) -> Self {
        Self {
            bytes: VecDeque::new(),
            len: 0,
            max,
        }
    }
    pub fn push(&mut self, data: &[u8]) {
        for b in data {
            self.bytes.push_back(*b);
            self.len += 1;
        }
        while self.len > self.max {
            self.bytes.pop_front();
            self.len -= 1;
        }
    }
    pub fn snapshot(&self) -> String {
        String::from_utf8_lossy(&self.bytes.iter().copied().collect::<Vec<_>>()).to_string()
    }
    pub fn len(&self) -> usize {
        self.len
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalStatus {
    pub session_id: String,
    pub cwd: String,
    pub alive: bool,
    pub attached: usize,
    pub buffer_bytes: usize,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalOutputEvent {
    pub session_id: String,
    pub chunk: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalExitEvent {
    pub session_id: String,
}

#[derive(Deserialize)]
pub struct TerminalCreateOptions {
    pub cwd: String,
    pub cols: Option<u16>,
    pub rows: Option<u16>,
}

pub struct TerminalSession {
    id: String,
    cwd: PathBuf,
    master: Box<dyn portable_pty::MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    buffer: Arc<Mutex<BoundedBuffer>>,
    alive: Arc<Mutex<bool>>,
    attached: Arc<Mutex<usize>>,
}

#[derive(Default)]
pub struct TerminalManager {
    sessions: Mutex<HashMap<String, TerminalSession>>,
}

impl TerminalManager {
    pub fn create(
        &self,
        app: AppHandle,
        opts: TerminalCreateOptions,
    ) -> Result<TerminalStatus, String> {
        let cwd = validate_cwd(&opts.cwd)?;
        let id = uuid::Uuid::new_v4().to_string();
        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows: opts.rows.unwrap_or(24),
                cols: opts.cols.unwrap_or(80),
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| e.to_string())?;
        let mut cmd = default_shell_command();
        cmd.cwd(cwd.clone());
        let child = pair.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
        drop(pair.slave);
        let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
        let mut reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
        let buffer = Arc::new(Mutex::new(BoundedBuffer::new(TERMINAL_BUFFER_MAX_BYTES)));
        let alive = Arc::new(Mutex::new(true));
        let attached = Arc::new(Mutex::new(0usize));
        let tid = id.clone();
        let tbuf = Arc::clone(&buffer);
        let talive = Arc::clone(&alive);
        let tattached = Arc::clone(&attached);
        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            let mut read_buf = [0u8; 8192];
            loop {
                match reader.read(&mut read_buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if tx.send(read_buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        thread::spawn(move || {
            let mut pending = Vec::new();

            loop {
                match rx.recv_timeout(Duration::from_millis(OUTPUT_FLUSH_MS)) {
                    Ok(chunk) => {
                        tbuf.lock().unwrap().push(&chunk);
                        pending.extend_from_slice(&chunk);
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        flush(&app, &tid, &tattached, &mut pending)
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }

            flush(&app, &tid, &tattached, &mut pending);
            *talive.lock().unwrap() = false;
            let _ = app.emit("terminal://exit", TerminalExitEvent { session_id: tid });
        });
        let session = TerminalSession {
            id: id.clone(),
            cwd,
            master: pair.master,
            writer,
            child,
            buffer,
            alive,
            attached,
        };
        let status = session.status();
        self.sessions.lock().unwrap().insert(id, session);
        Ok(status)
    }
    pub fn write(&self, id: &str, data: String) -> Result<(), String> {
        let mut map = self.sessions.lock().unwrap();
        let s = map.get_mut(id).ok_or("Terminal session not found")?;
        s.writer
            .write_all(data.as_bytes())
            .map_err(|e| e.to_string())
    }
    pub fn resize(&self, id: &str, cols: u16, rows: u16) -> Result<(), String> {
        let map = self.sessions.lock().unwrap();
        let s = map.get(id).ok_or("Terminal session not found")?;
        s.master
            .resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| e.to_string())
    }
    pub fn kill(&self, id: &str) -> Result<(), String> {
        let mut map = self.sessions.lock().unwrap();
        let mut s = map.remove(id).ok_or("Terminal session not found")?;
        let _ = s.child.kill();
        *s.alive.lock().unwrap() = false;
        Ok(())
    }
    pub fn snapshot(&self, id: &str) -> Result<String, String> {
        let map = self.sessions.lock().unwrap();
        let s = map.get(id).ok_or("Terminal session not found")?;
        let snapshot = s.buffer.lock().unwrap().snapshot();
        Ok(snapshot)
    }
    pub fn list(&self) -> Vec<TerminalStatus> {
        self.sessions
            .lock()
            .unwrap()
            .values()
            .map(|s| s.status())
            .collect()
    }
    pub fn attach(&self, id: &str) -> Result<(), String> {
        let map = self.sessions.lock().unwrap();
        let s = map.get(id).ok_or("Terminal session not found")?;
        *s.attached.lock().unwrap() += 1;
        Ok(())
    }
    pub fn detach(&self, id: &str) -> Result<(), String> {
        let map = self.sessions.lock().unwrap();
        let s = map.get(id).ok_or("Terminal session not found")?;
        let mut a = s.attached.lock().unwrap();
        *a = a.saturating_sub(1);
        Ok(())
    }
}
impl TerminalSession {
    fn status(&self) -> TerminalStatus {
        TerminalStatus {
            session_id: self.id.clone(),
            cwd: self.cwd.to_string_lossy().to_string(),
            alive: *self.alive.lock().unwrap(),
            attached: *self.attached.lock().unwrap(),
            buffer_bytes: self.buffer.lock().unwrap().len(),
        }
    }
}
fn flush(app: &AppHandle, id: &str, attached: &Arc<Mutex<usize>>, pending: &mut Vec<u8>) {
    if pending.is_empty() {
        return;
    }
    if *attached.lock().unwrap() > 0 {
        let chunk = String::from_utf8_lossy(pending).to_string();
        let _ = app.emit(
            "terminal://output",
            TerminalOutputEvent {
                session_id: id.to_string(),
                chunk,
            },
        );
    }
    pending.clear();
}
fn validate_cwd(cwd: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(cwd);
    if path.is_dir() {
        Ok(path)
    } else {
        Err(format!("Not a directory: {cwd}"))
    }
}
fn default_shell_command() -> CommandBuilder {
    #[cfg(windows)]
    {
        let shell = std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".into());
        CommandBuilder::new(shell)
    }
    #[cfg(not(windows))]
    {
        CommandBuilder::new(std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buffer_truncates() {
        let mut b = BoundedBuffer::new(5);
        b.push(b"hello");
        b.push(b" world");
        assert_eq!(b.len(), 5);
        assert_eq!(b.snapshot(), "world");
    }
    #[test]
    fn invalid_cwd_rejected() {
        assert!(validate_cwd("/path/that/should/not/exist/kyber-ai").is_err());
    }
    #[test]
    fn missing_session_errors() {
        let m = TerminalManager::default();
        assert!(m.write("missing", "x".into()).is_err());
        assert!(m.resize("missing", 80, 24).is_err());
        assert!(m.kill("missing").is_err());
        assert!(m.snapshot("missing").is_err());
        assert!(m.list().is_empty());
    }
    #[test]
    #[ignore = "performance smoke; run manually on target machines"]
    fn bounded_buffer_perf_smoke() {
        let start = Instant::now();
        let mut b = BoundedBuffer::new(TERMINAL_BUFFER_MAX_BYTES);
        for _ in 0..2000 {
            b.push(&[b'x'; 4096]);
        }
        assert!(b.len() <= TERMINAL_BUFFER_MAX_BYTES);
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
