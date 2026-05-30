use serde::Serialize;
use std::{fs, path::Path};

#[derive(Serialize)]
struct FolderNode {
    id: String,
    name: String,
    #[serde(rename = "type")]
    node_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    children: Option<Vec<FolderNode>>,
}

#[tauri::command]
fn read_folder_tree(path: String) -> Result<Vec<FolderNode>, String> {
    let root = Path::new(&path);

    if !root.is_dir() {
        return Err(format!("Not a directory: {path}"));
    }

    read_dir_nodes(root).map_err(|error| format!("Failed to read {path}: {error}"))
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![read_folder_tree])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
