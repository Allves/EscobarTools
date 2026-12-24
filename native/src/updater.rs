use crate::config::{
    app_base_dir, ClientDto, APP_NAME, APP_VERSION, GITHUB_LINK, LATEST_RELEASE_API_URL,
};
use serde_json::Value;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetTimeouts, URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
    WINHTTP_FLAG_SECURE, WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE,
};

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub tag_name: String,
    pub release_notes: String,
    pub html_url: String,
    pub download_url: String,
    pub asset_name: String,
    pub asset_size: u64,
}

#[derive(Debug, Clone)]
pub struct UpdateProgress {
    pub percent: f32,
    pub status: String,
}

/// Removes leftover `.old` files and staging folders from a prior auto-update.
pub fn cleanup_old_files() {
    let dir = app_base_dir();
    for legacy in ["EscobarTools_old.exe", "4RTools_old.exe"] {
        let _ = fs::remove_file(dir.join(legacy));
    }
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("old"))
                .unwrap_or(false)
            {
                let _ = fs::remove_file(p);
            }
        }
    }
    let staging = std::env::temp_dir().join(format!("{}_Update", APP_NAME));
    let _ = fs::remove_dir_all(staging);
}

pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32, u32)> {
    let s = raw.trim().trim_start_matches(['v', 'V']);
    let s = s.split(['-', '+']).next()?;
    let parts: Vec<u32> = s
        .split('.')
        .map(|p| p.parse::<u32>().ok())
        .collect::<Option<Vec<_>>>()?;
    if parts.len() < 2 || parts.len() > 4 {
        return None;
    }
    Some((
        parts[0],
        *parts.get(1).unwrap_or(&0),
        *parts.get(2).unwrap_or(&0),
        *parts.get(3).unwrap_or(&0),
    ))
}

pub fn check_for_update() -> Option<UpdateInfo> {
    let current = parse_semver(APP_VERSION)?;
    let bytes = winhttp_get_bytes(LATEST_RELEASE_API_URL, 6_000, None, None).ok()?;
    let json: Value = serde_json::from_slice(&bytes).ok()?;

    if json.get("draft").and_then(|v| v.as_bool()) == Some(true)
        || json.get("prerelease").and_then(|v| v.as_bool()) == Some(true)
    {
        return None;
    }

    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .or_else(|| json.get("name").and_then(|v| v.as_str()))?
        .to_string();

    let remote = parse_semver(&tag)?;
    if remote <= current {
        return None;
    }

    let assets = json.get("assets")?.as_array()?;
    let asset = assets
        .iter()
        .find(|a| {
            a.get("name")
                .and_then(|n| n.as_str())
                .map(|n| n.to_ascii_lowercase().ends_with(".zip"))
                .unwrap_or(false)
        })
        .or_else(|| {
            assets.iter().find(|a| {
                a.get("name")
                    .and_then(|n| n.as_str())
                    .map(|n| n.to_ascii_lowercase().ends_with(".exe"))
                    .unwrap_or(false)
            })
        })?;

    let download_url = asset.get("browser_download_url")?.as_str()?.to_string();
    let asset_name = asset.get("name")?.as_str()?.to_string();
    let asset_size = asset.get("size").and_then(|s| s.as_u64()).unwrap_or(0);

    Some(UpdateInfo {
        tag_name: tag,
        release_notes: json
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        html_url: json
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or(GITHUB_LINK)
            .to_string(),
        download_url,
        asset_name,
        asset_size,
    })
}

pub fn download_and_apply_update(
    info: &UpdateInfo,
    cancel: Arc<AtomicBool>,
    on_progress: impl Fn(UpdateProgress),
) -> Result<PathBuf, String> {
    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let app_dir = current_exe
        .parent()
        .ok_or("Diretório do executável inválido")?
        .to_path_buf();

    let staging = std::env::temp_dir()
        .join(format!("{}_Update", APP_NAME))
        .join(format!("run_{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;

    let res = (|| -> Result<PathBuf, String> {
        on_progress(UpdateProgress {
            percent: 0.02,
            status: "Baixando atualização...".to_string(),
        });

        let data = winhttp_get_bytes(
            &info.download_url,
            120_000,
            Some(&cancel),
            Some(&|received, total| {
                let eff_total = if total > 0 { total } else { info.asset_size };
                let pct = if eff_total > 0 {
                    (received as f32 / eff_total as f32).min(1.0) * 0.88
                } else {
                    0.45
                };
                on_progress(UpdateProgress {
                    percent: pct,
                    status: format!(
                        "Baixando... {:.2} MB / {:.2} MB",
                        received as f64 / (1024.0 * 1024.0),
                        eff_total as f64 / (1024.0 * 1024.0)
                    ),
                });
            }),
        )?;

        if cancel.load(Ordering::Relaxed) {
            return Err("Atualização cancelada.".to_string());
        }

        let download_path = staging.join(&info.asset_name);
        fs::write(&download_path, &data).map_err(|e| e.to_string())?;

        on_progress(UpdateProgress {
            percent: 0.91,
            status: "Extraindo arquivos...".to_string(),
        });

        let extract_dir = staging.join("extracted");
        fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;

        if info.asset_name.to_ascii_lowercase().ends_with(".zip") {
            let file = File::open(&download_path).map_err(|e| e.to_string())?;
            let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
            for i in 0..archive.len() {
                let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
                let Some(enclosed) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                    continue;
                };
                let out_path = extract_dir.join(enclosed);
                if entry.is_dir() {
                    fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
                } else {
                    if let Some(parent) = out_path.parent() {
                        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                    }
                    let mut out = File::create(&out_path).map_err(|e| e.to_string())?;
                    let mut buf = Vec::new();
                    entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                    out.write_all(&buf).map_err(|e| e.to_string())?;
                }
            }
        } else {
            let exe_name = current_exe.file_name().unwrap_or_else(|| OsStr::new("EscobarTools.exe"));
            fs::copy(&download_path, extract_dir.join(exe_name)).map_err(|e| e.to_string())?;
        }

        on_progress(UpdateProgress {
            percent: 0.96,
            status: "Aplicando atualização...".to_string(),
        });

        let content_root = resolve_extracted_root(&extract_dir);
        apply_extracted_files(&content_root, &app_dir, &current_exe)?;

        on_progress(UpdateProgress {
            percent: 1.0,
            status: "Concluído! Reiniciando...".to_string(),
        });

        Ok(current_exe)
    })();

    let _ = fs::remove_dir_all(&staging);
    res
}

fn resolve_extracted_root(dir: &Path) -> PathBuf {
    if let Ok(entries) = fs::read_dir(dir) {
        let items: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        if items.len() == 1 && items[0].is_dir() {
            return items[0].clone();
        }
    }
    dir.to_path_buf()
}

fn apply_extracted_files(src_root: &Path, target_dir: &Path, current_exe: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    collect_files_recursive(src_root, &mut files)?;

    let cur_name = current_exe
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("EscobarTools.exe");

    let packaged_exe = files
        .iter()
        .find(|f| {
            f.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.eq_ignore_ascii_case(cur_name))
                .unwrap_or(false)
        })
        .or_else(|| {
            files.iter().find(|f| {
                f.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.eq_ignore_ascii_case("EscobarTools.exe"))
                    .unwrap_or(false)
            })
        })
        .cloned()
        .ok_or("O pacote baixado não contém o executável EscobarTools.exe.")?;

    let mut backups: Vec<(PathBuf, PathBuf)> = Vec::new();

    let apply_res = (|| -> Result<(), String> {
        for src in &files {
            let rel = src.strip_prefix(src_root).unwrap_or(src);
            let rel_str = rel.to_string_lossy().replace('\\', "/");

            // Never overwrite user profiles
            if rel_str.to_ascii_lowercase().starts_with("profile/") {
                let dest = target_dir.join(rel);
                if !dest.exists() {
                    if let Some(p) = dest.parent() {
                        fs::create_dir_all(p).map_err(|e| e.to_string())?;
                    }
                    fs::copy(src, &dest).map_err(|e| e.to_string())?;
                }
                continue;
            }

            // Merge supported_servers.json preserving custom user servers
            if rel_str.eq_ignore_ascii_case("supported_servers.json") {
                merge_supported_servers(src, &target_dir.join(rel));
                continue;
            }

            let dest = if src == &packaged_exe {
                current_exe.to_path_buf()
            } else {
                target_dir.join(rel)
            };

            if let Some(p) = dest.parent() {
                fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }

            if dest.exists() {
                let backup = PathBuf::from(format!("{}.old", dest.display()));
                let _ = fs::remove_file(&backup);
                fs::rename(&dest, &backup).map_err(|e| e.to_string())?;
                backups.push((dest.clone(), backup));
            }
            fs::copy(src, &dest).map_err(|e| e.to_string())?;
        }
        Ok(())
    })();

    if apply_res.is_err() {
        for (orig, backup) in backups.into_iter().rev() {
            let _ = fs::remove_file(&orig);
            let _ = fs::rename(&backup, &orig);
        }
    }

    apply_res
}

fn collect_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_files_recursive(&p, out)?;
        } else {
            out.push(p);
        }
    }
    Ok(())
}

fn merge_supported_servers(incoming_path: &Path, existing_path: &Path) {
    let Ok(incoming_text) = fs::read_to_string(incoming_path) else {
        return;
    };
    if !existing_path.exists() {
        let _ = fs::write(existing_path, incoming_text);
        return;
    }
    let incoming: Result<Vec<ClientDto>, _> = serde_json::from_str(&incoming_text);
    let existing: Result<Vec<ClientDto>, _> = fs::read_to_string(existing_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .ok_or(());
    if let (Ok(mut merged), Ok(old_list)) = (incoming, existing) {
        for old in old_list {
            if !merged
                .iter()
                .any(|c| c.name.eq_ignore_ascii_case(&old.name))
            {
                merged.push(old);
            }
        }
        if let Ok(pretty) = serde_json::to_string_pretty(&merged) {
            let _ = fs::write(existing_path, pretty);
        }
    } else {
        let _ = fs::copy(incoming_path, existing_path);
    }
}

pub fn launch_and_exit(exe_path: &Path) {
    let dir = exe_path.parent().unwrap_or_else(|| Path::new("."));
    let _ = Command::new(exe_path).current_dir(dir).spawn();
    std::process::exit(0);
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

pub const HTTP_TIMEOUT: &str = "O servidor demorou demais para responder.";

/// Pure Win32 WinHTTP HTTPS GET (uses Windows native TLS 1.2/1.3 & system proxy — zero OpenSSL/ring!).
pub fn winhttp_get_bytes(
    url: &str,
    timeout_ms: i32,
    cancel: Option<&AtomicBool>,
    progress: Option<&dyn Fn(u64, u64)>,
) -> Result<Vec<u8>, String> {
    unsafe {
        let wide_url = to_wide(url);
        let mut host_buf = vec![0u16; 256];
        let mut path_buf = vec![0u16; 2048];
        let mut comps: URL_COMPONENTS = std::mem::zeroed();
        comps.dwStructSize = std::mem::size_of::<URL_COMPONENTS>() as u32;
        comps.lpszHostName = host_buf.as_mut_ptr();
        comps.dwHostNameLength = host_buf.len() as u32;
        comps.lpszUrlPath = path_buf.as_mut_ptr();
        comps.dwUrlPathLength = path_buf.len() as u32;

        if WinHttpCrackUrl(wide_url.as_ptr(), 0, 0, &mut comps) == 0 {
            return Err("URL inválida.".to_string());
        }

        let ua = to_wide(&format!("{}/{}", APP_NAME, APP_VERSION));
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("Falha ao inicializar WinHTTP.".to_string());
        }

        WinHttpSetTimeouts(session, timeout_ms, timeout_ms, timeout_ms, timeout_ms);

        let connect = WinHttpConnect(session, comps.lpszHostName, comps.nPort, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return Err("Falha ao conectar ao servidor.".to_string());
        }

        let verb = to_wide("GET");
        let flags = if comps.nScheme == 2 {
            WINHTTP_FLAG_SECURE
        } else {
            0
        };
        let request = WinHttpOpenRequest(
            connect,
            verb.as_ptr(),
            comps.lpszUrlPath,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            flags,
        );
        if request.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("Falha ao abrir requisição HTTP.".to_string());
        }

        let headers = to_wide(if url.starts_with("https://api.github.com/") {
            "Accept: application/vnd.github+json\r\n"
        } else {
            "Accept: */*\r\n"
        });
        let sent = WinHttpSendRequest(
            request,
            headers.as_ptr(),
            u32::MAX,
            std::ptr::null(),
            0,
            0,
            0,
        );

        let result = if sent != 0 && WinHttpReceiveResponse(request, std::ptr::null_mut()) != 0 {
            let mut status_code: u32 = 0;
            let mut status_len: u32 = std::mem::size_of::<u32>() as u32;
            WinHttpQueryHeaders(
                request,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                std::ptr::null(),
                &mut status_code as *mut _ as *mut _,
                &mut status_len,
                std::ptr::null_mut(),
            );

            if !(200..300).contains(&status_code) {
                Err(format!("HTTP {}", status_code))
            } else {
                let mut content_len: u32 = 0;
                let mut cl_size: u32 = std::mem::size_of::<u32>() as u32;
                WinHttpQueryHeaders(
                    request,
                    WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
                    std::ptr::null(),
                    &mut content_len as *mut _ as *mut _,
                    &mut cl_size,
                    std::ptr::null_mut(),
                );

                let mut out = Vec::with_capacity(content_len as usize);
                let mut chunk = vec![0u8; 32768];
                loop {
                    if let Some(c) = cancel {
                        if c.load(Ordering::Relaxed) {
                            break;
                        }
                    }
                    let mut avail: u32 = 0;
                    if WinHttpQueryDataAvailable(request, &mut avail) == 0 || avail == 0 {
                        break;
                    }
                    let to_read = (avail as usize).min(chunk.len()) as u32;
                    let mut read: u32 = 0;
                    if WinHttpReadData(
                        request,
                        chunk.as_mut_ptr() as *mut _,
                        to_read,
                        &mut read,
                    ) == 0
                        || read == 0
                    {
                        break;
                    }
                    out.extend_from_slice(&chunk[..read as usize]);
                    if let Some(cb) = progress {
                        cb(out.len() as u64, content_len as u64);
                    }
                }
                Ok(out)
            }
        } else {
            const ERROR_WINHTTP_TIMEOUT: u32 = 12002;
            Err(if windows_sys::Win32::Foundation::GetLastError() == ERROR_WINHTTP_TIMEOUT {
                HTTP_TIMEOUT.to_string()
            } else {
                "Falha ao receber resposta do servidor.".to_string()
            })
        };

        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);
        result
    }
}
