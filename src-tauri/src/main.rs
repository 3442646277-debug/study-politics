#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::Engine as _;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// 数据目录：优先放在程序所在文件夹的 data\ 子目录（绿色、跟程序同目录）
/// 如果该目录不可写（例如装在 Program Files），退回 %APPDATA%\com.suyi.kaoyan
fn writable(dir: &PathBuf) -> bool {
    let f = dir.join(".write_test");
    match fs::write(&f, b"1") {
        Ok(_) => {
            let _ = fs::remove_file(&f);
            true
        }
        Err(_) => false,
    }
}

fn data_root(app: &AppHandle) -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            // 1) 直接认安装包自带的 resources\data（不复制、不删除，只有一份）
            let res = dir.join("resources").join("data");
            if res.is_dir() && writable(&res) {
                return res;
            }
            // 2) 其次是程序同级的 data\
            let p = dir.join("data");
            let _ = fs::create_dir_all(&p);
            if writable(&p) {
                return p;
            }
        }
    }
    let base = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = fs::create_dir_all(&base);
    base
}

#[allow(dead_code)]
fn legacy_root(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}

/// 随安装包一起带的默认数据可能落在这几个位置，逐个找
fn seed_dirs(app: &AppHandle) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(res) = app.path().resource_dir() {
        out.push(res.join("resources").join("data"));
        out.push(res.join("data"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push(dir.join("resources").join("data"));
            out.push(dir.join("data"));
        }
    }
    out
}

#[allow(dead_code)]
fn copy_missing(src: &PathBuf, dst: &PathBuf) {
    if let Ok(entries) = fs::read_dir(src) {
        for e in entries.flatten() {
            let p = e.path();
            let name = match p.file_name() {
                Some(n) => n.to_os_string(),
                None => continue,
            };
            let target = dst.join(&name);
            if p.is_dir() {
                let _ = fs::create_dir_all(&target);
                copy_missing(&p, &target);
            } else if !target.exists() {
                let _ = fs::copy(&p, &target);
            }
        }
    }
}

fn ver_of(dir: &PathBuf) -> String {
    fs::read_to_string(dir.join("版本.txt"))
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// 老版本把数据复制到 exe\data，现在直接认 resources\data：
/// 把用户自己产生的文件（批注、做题记录、我的题库）搬回来，重复的静态文件删掉
fn migrate_old_data(app: &AppHandle) {
    let root = data_root(app);
    let exe_dir = match std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        Some(d) => d,
        None => return,
    };
    let old = exe_dir.join("data");
    if old == root || !old.is_dir() {
        return;
    }
    if !old.join("讲义-考点图谱.json").exists() && !old.join("批注.json").exists() {
        return;
    }
    // 用户的文件：目标没有才搬，绝不覆盖
    for name in ["批注.json", "做题记录.json", "我的题库", "错题本.json"] {
        let src = old.join(name);
        let dst = root.join(name);
        if src.exists() && !dst.exists() {
            let _ = move_into(&src, &dst, false);
        }
    }
    // 剩下的静态内容（页面图、题库 json）与 resources 里是同一份，直接去掉
    let have_new = fs::read_dir(root.join("页面")).map(|m| m.flatten().count()).unwrap_or(0);
    if have_new >= 141 {
        let _ = fs::remove_dir_all(old.join("页面"));
    }
    for name in ["讲义-考点图谱.json", "题库-全部.json", "页面索引.json", "版本.txt", "题目模板.csv"] {
        let p = old.join(name);
        if p.exists() {
            let _ = fs::remove_file(&p);
        }
    }
    let _ = fs::remove_dir(old.join("我的题库"));
    let _ = fs::remove_dir(&old);
}

fn ensure_seed(app: &AppHandle) {
    let root = data_root(app);
    let _ = fs::create_dir_all(root.join("我的题库"));
    migrate_old_data(app);
}

/// 页面图数量自检：不够时把老 data\ 或别处的页面搬过来
fn heal_pages(app: &AppHandle, root: &PathBuf) {
    let dst = root.join("页面");
    let have = fs::read_dir(&dst).map(|m| m.flatten().count()).unwrap_or(0);
    if have >= 141 {
        return;
    }
    for seed in seed_dirs(app) {
        if &seed == root {
            continue;
        }
        let src = seed.join("页面");
        if src.is_dir() {
            let _ = fs::create_dir_all(&dst);
            move_into(&src, &dst, false);
            if fs::read_dir(&dst).map(|m| m.flatten().count()).unwrap_or(0) >= 141 {
                break;
            }
        }
    }
}

/// 把 src 里的东西搬进 dst（同盘 rename，秒完成）
fn move_into(src: &PathBuf, dst: &PathBuf, overwrite: bool) {
    if let Ok(entries) = fs::read_dir(src) {
        for e in entries.flatten() {
            let p = e.path();
            let name = match p.file_name() {
                Some(n) => n.to_os_string(),
                None => continue,
            };
            let target = dst.join(&name);
            if p.is_dir() {
                let _ = fs::create_dir_all(&target);
                move_into(&p, &target, overwrite);
                let _ = fs::remove_dir(&p);
            } else {
                let same = match (fs::metadata(&p), fs::metadata(&target)) {
                    (Ok(a), Ok(b)) => a.len() == b.len(),
                    _ => false,
                };
                if same && !overwrite {
                    let _ = fs::remove_file(&p);
                    continue;
                }
                if target.exists() {
                    let _ = fs::remove_file(&target);
                }
                if fs::rename(&p, &target).is_err() {
                    let _ = fs::copy(&p, &target);
                    let _ = fs::remove_file(&p);
                }
            }
        }
    }
}

/// 母本目录（安装包自带的那份）当前在哪，没有就返回空串——给设置面板显示用
#[tauri::command]
fn res_dir(app: AppHandle) -> String {
    for seed in seed_dirs(&app) {
        if seed.join("讲义-考点图谱.json").exists() {
            return seed.to_string_lossy().to_string();
        }
    }
    String::new()
}

/// 数据目录里页面图有多少张、是否有 json
#[tauri::command]
fn data_stats(app: AppHandle) -> String {
    let root = data_root(&app);
    let pages = fs::read_dir(root.join("页面"))
        .map(|m| m.flatten().filter(|e| e.path().is_file()).count())
        .unwrap_or(0);
    let ok = root.join("讲义-考点图谱.json").exists() && root.join("题库-全部.json").exists();
    format!("{{\"pages\":{},\"ok\":{},\"ver\":\"{}\"}}", pages, ok, ver_of(&root))
}

#[tauri::command]
fn data_dir(app: AppHandle) -> String {
    data_root(&app).to_string_lossy().to_string()
}

#[tauri::command]
fn read_data(app: AppHandle, name: String) -> Result<String, String> {
    let mut p = data_root(&app).join(&name);
    if !p.exists() {
        ensure_seed(&app);
        p = data_root(&app).join(&name);
    }
    fs::read_to_string(&p).map_err(|e| format!("读不到 {}（{}）", p.to_string_lossy(), e))
}

#[tauri::command]
fn write_data(app: AppHandle, name: String, content: String) -> Result<(), String> {
    let p = data_root(&app).join(&name);
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    fs::write(&p, content).map_err(|e| format!("写入 {} 失败：{}", name, e))
}

#[tauri::command]
fn list_dir(app: AppHandle, name: String) -> Result<Vec<String>, String> {
    let p = data_root(&app).join(&name);
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(&p) {
        for e in entries.flatten() {
            out.push(e.file_name().to_string_lossy().to_string());
        }
    }
    out.sort();
    Ok(out)
}

/// 兜底：直接把页面图片读成 base64 返回（不依赖资源协议权限）
#[tauri::command]
fn read_page(app: AppHandle, name: String) -> Result<String, String> {
    let p = data_root(&app).join(&name);
    let bytes = fs::read(&p).map_err(|e| format!("读不到 {}（{}）", p.to_string_lossy(), e))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

#[tauri::command]
fn open_data_dir(app: AppHandle) -> Result<(), String> {
    let p = data_root(&app);
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(&p).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(&p).spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(&p).spawn();
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            ensure_seed(app.handle());
            let root = data_root(app.handle());
            heal_pages(app.handle(), &root);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            data_dir,
            read_data,
            write_data,
            list_dir,
            read_page,
            open_data_dir,
            res_dir,
            data_stats
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
