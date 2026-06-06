mod terminal;

use serde::Serialize;
use std::{fs, path::Path, process::Command};
use tauri::State;
use terminal::{TerminalCreateOptions, TerminalManager, TerminalStatus};

#[derive(Serialize)]
struct FolderNode {
    id: String,
    name: String,
    #[serde(rename = "type")]
    node_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    children: Option<Vec<FolderNode>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GitStatus {
    is_repo: bool,
    branch: String,
    is_dirty: bool,
    changed_files: Vec<GitChangedFile>,
}

#[derive(Serialize)]
struct GitChangedFile {
    path: String,
    status: String,
}

#[tauri::command]
fn read_folder_tree(path: String) -> Result<Vec<FolderNode>, String> {
    let root = Path::new(&path);

    if !root.is_dir() {
        return Err(format!("Not a directory: {path}"));
    }

    read_dir_nodes(root).map_err(|error| format!("Failed to read {path}: {error}"))
}

#[tauri::command]
fn read_git_status(path: String) -> Result<GitStatus, String> {
    if !Path::new(&path).is_dir() {
        return Err(format!("Not a directory: {path}"));
    }

    let inside_repo = Command::new("git")
        .args(["-C", &path, "rev-parse", "--is-inside-work-tree"])
        .output()
        .map_err(|error| format!("Failed to run git: {error}"))?;

    if !inside_repo.status.success() {
        return Ok(GitStatus {
            is_repo: false,
            branch: String::new(),
            is_dirty: false,
            changed_files: Vec::new(),
        });
    }

    let branch_output = Command::new("git")
        .args(["-C", &path, "branch", "--show-current"])
        .output()
        .map_err(|error| format!("Failed to read git branch: {error}"))?;
    let branch = String::from_utf8_lossy(&branch_output.stdout)
        .trim()
        .to_string();

    let status_output = Command::new("git")
        .args(["-C", &path, "status", "--porcelain"])
        .output()
        .map_err(|error| format!("Failed to read git status: {error}"))?;

    if !status_output.status.success() {
        return Err(String::from_utf8_lossy(&status_output.stderr)
            .trim()
            .to_string());
    }

    let changed_files = String::from_utf8_lossy(&status_output.stdout)
        .lines()
        .filter_map(parse_git_status_line)
        .collect::<Vec<_>>();

    Ok(GitStatus {
        is_repo: true,
        branch,
        is_dirty: !changed_files.is_empty(),
        changed_files,
    })
}

fn parse_git_status_line(line: &str) -> Option<GitChangedFile> {
    if line.len() < 4 {
        return None;
    }

    Some(GitChangedFile {
        status: line.get(0..2)?.trim().to_string(),
        path: line.get(3..)?.to_string(),
    })
}

fn read_dir_nodes(path: &Path) -> std::io::Result<Vec<FolderNode>> {
    let mut entries = fs::read_dir(path)?.collect::<Result<Vec<_>, _>>()?;

    entries.sort_by(|left, right| {
        let left_is_dir = left
            .file_type()
            .map(|file_type| file_type.is_dir())
            .unwrap_or(false);
        let right_is_dir = right
            .file_type()
            .map(|file_type| file_type.is_dir())
            .unwrap_or(false);

        right_is_dir.cmp(&left_is_dir).then_with(|| {
            left.file_name()
                .to_string_lossy()
                .to_lowercase()
                .cmp(&right.file_name().to_string_lossy().to_lowercase())
        })
    });

    let mut nodes = Vec::new();

    for entry in entries {
        let file_type = entry.file_type()?;
        let entry_path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        nodes.push(FolderNode {
            id: entry_path.to_string_lossy().to_string(),
            name,
            node_type: if file_type.is_dir() { "folder" } else { "file" }.to_string(),
            children: None,
        });
    }

    Ok(nodes)
}

#[tauri::command]
fn terminal_create(
    app: tauri::AppHandle,
    manager: State<TerminalManager>,
    options: TerminalCreateOptions,
) -> Result<TerminalStatus, String> {
    manager.create(app, options)
}

#[tauri::command]
fn terminal_write(
    manager: State<TerminalManager>,
    session_id: String,
    data: String,
) -> Result<(), String> {
    manager.write(&session_id, data)
}

#[tauri::command]
fn terminal_resize(
    manager: State<TerminalManager>,
    session_id: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    manager.resize(&session_id, cols, rows)
}

#[tauri::command]
fn terminal_kill(manager: State<TerminalManager>, session_id: String) -> Result<(), String> {
    manager.kill(&session_id)
}

#[tauri::command]
fn terminal_snapshot(
    manager: State<TerminalManager>,
    session_id: String,
) -> Result<String, String> {
    manager.snapshot(&session_id)
}

#[tauri::command]
fn terminal_list(manager: State<TerminalManager>) -> Vec<TerminalStatus> {
    manager.list()
}

#[tauri::command]
fn terminal_attach(manager: State<TerminalManager>, session_id: String) -> Result<(), String> {
    manager.attach(&session_id)
}

#[tauri::command]
fn terminal_detach(manager: State<TerminalManager>, session_id: String) -> Result<(), String> {
    manager.detach(&session_id)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(TerminalManager::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            read_folder_tree,
            read_git_status,
            terminal_create,
            terminal_write,
            terminal_resize,
            terminal_kill,
            terminal_snapshot,
            terminal_list,
            terminal_attach,
            terminal_detach
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
