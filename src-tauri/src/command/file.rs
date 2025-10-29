use serde::{Serialize, Deserialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone)]
#[serde(tag = "type")]
pub enum FileSystemNode {
    File {
        name: String,
        size: u64,
    },
    Directory {
        name: String,
        items: Vec<FileSystemNode>,
    },
}


fn flash_root() -> PathBuf {
    let path = PathBuf::from("C:/mock_flash");
    if !path.exists() {
        fs::create_dir_all(&path).unwrap();
    }
    path
}

fn build_tree(path: &Path) -> FileSystemNode {
    if !path.exists() {
        println!("[Error] Path does not exist: {:?}", path);
        return FileSystemNode::Directory {
            name: "empty".into(),
            items: vec![],
        };
    }

    if path.is_dir() {
        let mut items = vec![];
        for entry in fs::read_dir(path).unwrap_or_else(|e| {
            panic!("Failed to read directory {:?}: {}", path, e);
        }) {
            let entry = entry.unwrap();
            items.push(build_tree(&entry.path()));
        }
        FileSystemNode::Directory {
            name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
            items,
        }
    } else {
        let metadata = fs::metadata(path)
            .unwrap_or_else(|_| panic!("Failed to read file metadata: {:?}", path));
        FileSystemNode::File {
            name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
            size: metadata.len(),
        }
    }
}

#[tauri::command]
pub fn get_filesystem() -> FileSystemNode {
    println!("get_filesystem");
    build_tree(&flash_root())
}

#[tauri::command]
pub fn read_file(path: String) -> String {

    let full_path = flash_root().join(path);

    fs::read_to_string(full_path).unwrap_or_default()
}


#[tauri::command]
pub fn write_file(path: String, content: String) {
    let full_path = flash_root().join(path);
    println!("完整路径:{}", full_path.display());
    println!("写入内容:{}", content);
    fs::write(full_path, content).unwrap();
}


#[tauri::command]
pub fn create_file(path: String) {
    let full_path = flash_root().join(path);
    fs::write(full_path, "").unwrap();
}


#[tauri::command]
pub fn delete_file(path: String) {
    let full_path = flash_root().join(path);
    if full_path.is_dir() {
        fs::remove_dir_all(full_path).unwrap();
    } else {
        fs::remove_file(full_path).unwrap();
    }
}

#[tauri::command]
pub fn delete_folder(_path: String) {

}

#[tauri::command]
pub fn create_folder(_path: String) {

}

#[tauri::command]
pub fn rename_file(_path: String, _new_name: String) {
    
}

