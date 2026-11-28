use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn collect_dist_files(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|x| x.path())).collect();
    paths.sort();

    for path in paths {
        if path.is_dir() {
            collect_dist_files(&path, base, out);
        } else if path.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
            let rel = path
                .strip_prefix(base)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if let Ok(bytes) = fs::read(&path) {
                out.push((rel, bytes));
            }
        }
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn write_frontend_manifest() {
    let dist_dir = Path::new("../frontend/dist");
    println!("cargo:rerun-if-changed={}", dist_dir.display());

    let mut files = Vec::new();
    if dist_dir.exists() {
        collect_dist_files(dist_dir, dist_dir, &mut files);
    }

    let mut manifest = String::new();
    for (rel, bytes) in &files {
        manifest.push_str(&format!("{rel}:{}:{:016x}\n", bytes.len(), fnv1a_64(bytes)));
    }
    if manifest.is_empty() {
        manifest.push_str("empty\n");
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let manifest_path = out_dir.join("frontend_dist_manifest.txt");
    let unchanged = fs::read_to_string(&manifest_path)
        .map(|existing| existing == manifest)
        .unwrap_or(false);
    if !unchanged {
        fs::write(&manifest_path, manifest).expect("failed to write frontend_dist_manifest.txt");
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=capabilities/default.json");
    println!("cargo:rerun-if-changed=../app.manifest");
    println!("cargo:rerun-if-changed=../assets/app.ico");
    write_frontend_manifest();

    let windows = tauri_build::WindowsAttributes::new()
        .window_icon_path("../assets/app.ico")
        .app_manifest(include_str!("../app.manifest"));
    let attrs = tauri_build::Attributes::new().windows_attributes(windows);
    tauri_build::try_build(attrs).expect("failed to run tauri-build for sAmavarCHiK");
}
