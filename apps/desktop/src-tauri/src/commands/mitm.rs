//! Concord MITM & multi-format module management commands.
//!
//! All Tauri commands here are `async fn` wrapping `*_blocking` helpers on
//! `spawn_blocking` to satisfy `commands/threading.rs`.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use crossbow_core::mitm::{infer_module_name, normalize_hostnames, MitmConfig, MitmModule};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

use crate::engine::flow::commit_config_change;
use crate::*;

const MAX_MODULE_BYTES: usize = 4 * 1024 * 1024;
const MODULE_FETCH_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MitmCaStatus {
    pub exists: bool,
    pub fingerprint: String,
    pub cert_path: String,
    pub trusted: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MitmView {
    pub config: MitmConfig,
    pub ca: MitmCaStatus,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MitmSettingsDraft {
    pub enable: bool,
    pub decrypt_tls: bool,
    pub skip_server_cert_verify: bool,
    pub h2: bool,
    pub auto_quic_block: bool,
    pub hostnames: Vec<String>,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn ca_paths(state: &AppState) -> (PathBuf, PathBuf) {
    let dir = state.data_dir.join("runtime").join("mitm");
    (dir.join("ca.crt"), dir.join("ca.key"))
}

fn pem_sha256(pem: &str) -> String {
    let mut b64 = String::new();
    let mut inside = false;
    for line in pem.lines() {
        let trimmed = line.trim();
        if trimmed == "-----BEGIN CERTIFICATE-----" {
            inside = true;
            continue;
        }
        if trimmed == "-----END CERTIFICATE-----" {
            break;
        }
        if inside {
            b64.push_str(trimmed);
        }
    }
    let Ok(der) = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()) else {
        return String::new();
    };
    let digest = Sha256::digest(&der);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(windows)]
fn windows_ca_trusted(cert_path: &Path) -> bool {
    let Ok(dump) = crate::process::command("certutil.exe")
        .arg("-dump")
        .arg(cert_path)
        .output()
    else {
        return false;
    };
    if !dump.status.success() {
        return false;
    }
    let text = String::from_utf8_lossy(&dump.stdout);
    let Some(sha1) = text
        .lines()
        .find_map(|line| {
            let trimmed = line.trim();
            trimmed
                .strip_prefix("Cert Hash(sha1):")
                .map(|rest| rest.split_whitespace().collect::<String>())
        })
        .filter(|h| h.len() == 40)
    else {
        return false;
    };
    crate::process::command("certutil.exe")
        .args(["-user", "-verifystore", "Root", &sha1])
        .output()
        .is_ok_and(|out| out.status.success())
}

#[cfg(not(windows))]
fn windows_ca_trusted(_cert_path: &Path) -> bool {
    false
}

fn inspect_ca(state: &AppState) -> MitmCaStatus {
    let (cert_path, key_path) = ca_paths(state);
    if !cert_path.is_file() || !key_path.is_file() {
        return MitmCaStatus {
            exists: false,
            fingerprint: String::new(),
            cert_path: cert_path.display().to_string(),
            trusted: false,
        };
    }
    let Ok(pem) = std::fs::read_to_string(&cert_path) else {
        return MitmCaStatus {
            exists: false,
            fingerprint: String::new(),
            cert_path: cert_path.display().to_string(),
            trusted: false,
        };
    };
    let fingerprint = pem_sha256(&pem);
    let trusted = !fingerprint.is_empty() && windows_ca_trusted(&cert_path);
    MitmCaStatus {
        exists: !fingerprint.is_empty(),
        fingerprint,
        cert_path: cert_path.display().to_string(),
        trusted,
    }
}

fn fetch_module_url(url: &str) -> Result<String, String> {
    let parsed = url::Url::parse(url.trim())
        .map_err(|_| tr_msg("无效的模块链接", "Invalid module URL").to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(tr_msg(
            "仅支持 http:// 或 https:// 模块链接",
            "Only http:// or https:// module URLs are supported",
        )
        .into());
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(MODULE_FETCH_TIMEOUT)
        .build();
    let resp = agent
        .get(parsed.as_str())
        .call()
        .map_err(|e| trf!("拉取模块失败：{e}", "Failed to fetch module: {e}"))?;
    let mut bytes = Vec::new();
    use std::io::Read as _;
    resp.into_reader()
        .take((MAX_MODULE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| trf!("读取模块内容失败：{e}", "Failed to read module response: {e}"))?;
    if bytes.len() > MAX_MODULE_BYTES {
        return Err(tr_msg(
            "模块文件超过 4 MB 上限",
            "Module exceeds the 4 MB size limit",
        )
        .into());
    }
    let text = String::from_utf8(bytes).map_err(|_| {
        tr_msg(
            "模块文件不是有效的 UTF-8 文本",
            "Module is not valid UTF-8 text",
        )
        .to_string()
    })?;
    if text.trim().is_empty() {
        return Err(tr_msg("模块内容为空", "Module content is empty").into());
    }
    Ok(text)
}

/// Validate a module using Concord CLI (`concord -t -c <temp.yaml>`) when Concord is installed.
fn validate_concord_module(
    state: &AppState,
    name: &str,
    content: &str,
) -> Result<Vec<String>, String> {
    let Some(concord_bin) = crate::engine::download::resolve_core_for(&state.data_dir, Some("concord")) else {
        return Ok(Vec::new());
    };
    let dir = tempfile::Builder::new()
        .prefix("cb-concord-mod-")
        .tempdir()
        .map_err(|e| e.to_string())?;
    let cfg_path = dir.path().join("check.yaml");

    let mut module_map = serde_yaml::Mapping::new();
    module_map.insert(serde_yaml::Value::from("name"), serde_yaml::Value::from(name));
    module_map.insert(serde_yaml::Value::from("enabled"), serde_yaml::Value::Bool(true));
    module_map.insert(serde_yaml::Value::from("text"), serde_yaml::Value::from(content));

    let mut mitm_map = serde_yaml::Mapping::new();
    mitm_map.insert(serde_yaml::Value::from("enable"), serde_yaml::Value::Bool(true));
    mitm_map.insert(
        serde_yaml::Value::from("decrypt-tls"),
        serde_yaml::Value::Bool(false),
    );
    mitm_map.insert(
        serde_yaml::Value::from("modules"),
        serde_yaml::Value::Sequence(vec![serde_yaml::Value::Mapping(module_map)]),
    );

    let mut root = serde_yaml::Mapping::new();
    root.insert(serde_yaml::Value::from("mixed-port"), serde_yaml::Value::from(0));
    root.insert(
        serde_yaml::Value::from("proxies"),
        serde_yaml::Value::Sequence(Vec::new()),
    );
    root.insert(
        serde_yaml::Value::from("rules"),
        serde_yaml::Value::Sequence(vec![serde_yaml::Value::from("MATCH,DIRECT")]),
    );
    root.insert(
        serde_yaml::Value::from("mitm"),
        serde_yaml::Value::Mapping(mitm_map),
    );
    let yaml = serde_yaml::to_string(&serde_yaml::Value::Mapping(root))
        .map_err(|e| e.to_string())?;
    std::fs::write(&cfg_path, yaml.as_bytes()).map_err(|e| e.to_string())?;

    let out = crate::process::command(&concord_bin)
        .arg("-t")
        .arg("-c")
        .arg(&cfg_path)
        .output()
        .map_err(|e| format!("concord -t failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let parsed: serde_json::Value = match serde_json::from_str(stdout.trim()) {
        Ok(v) => v,
        Err(_) => {
            if out.status.success() {
                return Ok(Vec::new());
            }
            let err_text = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if err_text.is_empty() {
                stdout.trim().to_string()
            } else {
                err_text
            });
        }
    };
    if let Some(err_msg) = parsed.get("error").and_then(|v| v.as_str()) {
        return Err(err_msg.to_string());
    }
    let warnings = parsed
        .get("warnings")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let level = item.get("level").and_then(|v| v.as_str()).unwrap_or("warning");
                    if level == "info" {
                        return None;
                    }
                    let msg = item.get("message").and_then(|v| v.as_str())?;
                    Some(msg.to_string())
                })
                .take(30)
                .collect()
        })
        .unwrap_or_default();
    Ok(warnings)
}

#[tauri::command]
pub(crate) async fn mitm_get(app: AppHandle) -> Result<MitmView, String> {
    tauri::async_runtime::spawn_blocking(move || mitm_get_blocking(&app.state::<AppState>()))
        .await
        .map_err(|e| e.to_string())
}

fn mitm_get_blocking(state: &AppState) -> MitmView {
    let config = state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .data()
        .mitm
        .clone();
    let ca = inspect_ca(state);
    MitmView { config, ca }
}

#[tauri::command]
pub(crate) async fn mitm_save_settings(
    app: AppHandle,
    settings: MitmSettingsDraft,
) -> Result<MitmView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        mitm_save_settings_blocking(&app.state::<AppState>(), settings)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn mitm_save_settings_blocking(
    state: &AppState,
    settings: MitmSettingsDraft,
) -> Result<MitmView, String> {
    let hostnames = normalize_hostnames(&settings.hostnames);
    commit_config_change(state, |data| {
        data.mitm.enable = settings.enable;
        data.mitm.decrypt_tls = settings.decrypt_tls;
        data.mitm.skip_server_cert_verify = settings.skip_server_cert_verify;
        data.mitm.h2 = settings.h2;
        data.mitm.auto_quic_block = settings.auto_quic_block;
        data.mitm.hostnames = hostnames.clone();
        Ok(())
    })?;
    Ok(mitm_get_blocking(state))
}

#[tauri::command]
pub(crate) async fn mitm_import_url(
    app: AppHandle,
    url: String,
    name: Option<String>,
) -> Result<MitmModule, String> {
    tauri::async_runtime::spawn_blocking(move || {
        mitm_import_url_blocking(&app.state::<AppState>(), url, name)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn mitm_import_url_blocking(
    state: &AppState,
    url: String,
    name: Option<String>,
) -> Result<MitmModule, String> {
    let trimmed_url = url.trim().to_string();
    let content = fetch_module_url(&trimmed_url)?;
    let url_fallback = trimmed_url
        .split(['?', '#'])
        .next()
        .and_then(|p| p.rsplit('/').next())
        .unwrap_or("module");
    let resolved_name = name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| infer_module_name(&content, url_fallback));
    let warnings = validate_concord_module(state, &resolved_name, &content)?;
    let module = MitmModule {
        id: Uuid::new_v4().to_string(),
        name: resolved_name,
        kind: "url".into(),
        url: Some(trimmed_url),
        content,
        enabled: true,
        arguments: Default::default(),
        last_updated: Some(now_secs()),
        last_error: None,
        warnings,
    };
    commit_config_change(state, |data| {
        data.mitm.modules.push(module.clone());
        Ok(())
    })?;
    Ok(module)
}

#[tauri::command]
pub(crate) async fn mitm_import_content(
    app: AppHandle,
    name: String,
    content: String,
) -> Result<MitmModule, String> {
    tauri::async_runtime::spawn_blocking(move || {
        mitm_import_content_blocking(&app.state::<AppState>(), name, content)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn mitm_import_content_blocking(
    state: &AppState,
    name: String,
    content: String,
) -> Result<MitmModule, String> {
    if content.len() > MAX_MODULE_BYTES {
        return Err(tr_msg("模块内容超过 4 MB 上限", "Module content exceeds 4 MB").into());
    }
    if content.trim().is_empty() {
        return Err(tr_msg("模块内容不能为空", "Module content cannot be empty").into());
    }
    let resolved_name = if name.trim().is_empty() {
        infer_module_name(&content, "Local Module")
    } else {
        name.trim().to_string()
    };
    let warnings = validate_concord_module(state, &resolved_name, &content)?;
    let module = MitmModule {
        id: Uuid::new_v4().to_string(),
        name: resolved_name,
        kind: "local".into(),
        url: None,
        content,
        enabled: true,
        arguments: Default::default(),
        last_updated: Some(now_secs()),
        last_error: None,
        warnings,
    };
    commit_config_change(state, |data| {
        data.mitm.modules.push(module.clone());
        Ok(())
    })?;
    Ok(module)
}

#[tauri::command]
pub(crate) async fn mitm_pick_and_import_file(
    app: AppHandle,
) -> Result<Option<MitmModule>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        mitm_pick_and_import_file_blocking(&app.state::<AppState>())
    })
    .await
    .map_err(|e| e.to_string())?
}

fn mitm_pick_and_import_file_blocking(state: &AppState) -> Result<Option<MitmModule>, String> {
    let Some(path) = rfd::FileDialog::new()
        .add_filter(
            "MITM Modules",
            &["sgmodule", "plugin", "lpx", "conf", "stoverride", "yaml", "yml", "txt"],
        )
        .pick_file()
    else {
        return Ok(None);
    };
    let meta = std::fs::metadata(&path).map_err(|e| e.to_string())?;
    if meta.len() as usize > MAX_MODULE_BYTES {
        return Err(tr_msg("模块文件超过 4 MB 上限", "Module file exceeds 4 MB").into());
    }
    let content = std::fs::read_to_string(&path).map_err(|e| {
        trf!("读取模块文件失败：{e}", "Failed to read module file: {e}")
    })?;
    let fallback = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Local Module");
    let name = infer_module_name(&content, fallback);
    mitm_import_content_blocking(state, name, content).map(Some)
}

#[tauri::command]
pub(crate) async fn mitm_toggle_module(
    app: AppHandle,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        mitm_toggle_module_blocking(&app.state::<AppState>(), id, enabled)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn mitm_toggle_module_blocking(state: &AppState, id: String, enabled: bool) -> Result<(), String> {
    commit_config_change(state, |data| {
        let Some(m) = data.mitm.modules.iter_mut().find(|m| m.id == id) else {
            return Err(tr_msg("模块不存在", "Module not found").into());
        };
        m.enabled = enabled;
        Ok(())
    })
}

#[tauri::command]
pub(crate) async fn mitm_update_module(app: AppHandle, id: String) -> Result<MitmModule, String> {
    tauri::async_runtime::spawn_blocking(move || {
        mitm_update_module_blocking(&app.state::<AppState>(), id)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn mitm_update_module_blocking(state: &AppState, id: String) -> Result<MitmModule, String> {
    let url = {
        let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
        store
            .data()
            .mitm
            .modules
            .iter()
            .find(|m| m.id == id)
            .and_then(|m| m.url.clone())
            .ok_or_else(|| tr_msg("仅远程 URL 模块支持更新", "Only URL modules can be updated"))?
    };
    let content = match fetch_module_url(&url) {
        Ok(c) => c,
        Err(err) => {
            let mut store = state.store.lock().unwrap_or_else(|e| e.into_inner());
            let _ = store.transaction(|data| {
                if let Some(m) = data.mitm.modules.iter_mut().find(|m| m.id == id) {
                    m.last_error = Some(err.clone());
                }
                Ok(())
            });
            return Err(err);
        }
    };
    let url_fallback = url
        .split(['?', '#'])
        .next()
        .and_then(|p| p.rsplit('/').next())
        .unwrap_or("module");
    let inferred = infer_module_name(&content, url_fallback);
    let warnings = validate_concord_module(state, &inferred, &content)?;
    let updated_at = now_secs();
    commit_config_change(state, |data| {
        let Some(m) = data.mitm.modules.iter_mut().find(|m| m.id == id) else {
            return Err(tr_msg("模块不存在", "Module not found").into());
        };
        m.name = inferred.clone();
        m.content = content.clone();
        m.last_updated = Some(updated_at);
        m.last_error = None;
        m.warnings = warnings.clone();
        Ok(())
    })?;
    let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
    store
        .data()
        .mitm
        .modules
        .iter()
        .find(|m| m.id == id)
        .cloned()
        .ok_or_else(|| "module missing".into())
}

#[tauri::command]
pub(crate) async fn mitm_update_module_content(
    app: AppHandle,
    id: String,
    name: String,
    content: String,
) -> Result<MitmModule, String> {
    tauri::async_runtime::spawn_blocking(move || {
        mitm_update_module_content_blocking(&app.state::<AppState>(), id, name, content)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn mitm_update_module_content_blocking(
    state: &AppState,
    id: String,
    name: String,
    content: String,
) -> Result<MitmModule, String> {
    if content.len() > MAX_MODULE_BYTES {
        return Err(tr_msg("模块内容超过 4 MB 上限", "Module content exceeds 4 MB").into());
    }
    if content.trim().is_empty() {
        return Err(tr_msg("模块内容不能为空", "Module content cannot be empty").into());
    }
    let resolved_name = if name.trim().is_empty() {
        infer_module_name(&content, "Module")
    } else {
        name.trim().to_string()
    };
    let warnings = validate_concord_module(state, &resolved_name, &content)?;
    let updated_at = now_secs();
    commit_config_change(state, |data| {
        let Some(m) = data.mitm.modules.iter_mut().find(|m| m.id == id) else {
            return Err(tr_msg("模块不存在", "Module not found").into());
        };
        m.name = resolved_name.clone();
        m.content = content.clone();
        m.last_updated = Some(updated_at);
        m.last_error = None;
        m.warnings = warnings.clone();
        Ok(())
    })?;
    let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
    store
        .data()
        .mitm
        .modules
        .iter()
        .find(|m| m.id == id)
        .cloned()
        .ok_or_else(|| "module missing".into())
}

#[tauri::command]
pub(crate) async fn mitm_remove_module(app: AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        mitm_remove_module_blocking(&app.state::<AppState>(), id)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn mitm_remove_module_blocking(state: &AppState, id: String) -> Result<(), String> {
    commit_config_change(state, |data| {
        let before = data.mitm.modules.len();
        data.mitm.modules.retain(|m| m.id != id);
        if data.mitm.modules.len() == before {
            return Err(tr_msg("模块不存在", "Module not found").into());
        }
        Ok(())
    })
}

#[tauri::command]
pub(crate) async fn mitm_generate_ca(app: AppHandle) -> Result<MitmCaStatus, String> {
    tauri::async_runtime::spawn_blocking(move || mitm_generate_ca_blocking(&app.state::<AppState>()))
        .await
        .map_err(|e| e.to_string())?
}

fn mitm_generate_ca_blocking(state: &AppState) -> Result<MitmCaStatus, String> {
    let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256)
        .map_err(|e| format!("generate CA key: {e}"))?;
    let suffix = &Uuid::new_v4().simple().to_string()[..8].to_ascii_uppercase();
    let now = time::OffsetDateTime::now_utc();
    let mut params = rcgen::CertificateParams::default();
    params.not_before = now - time::Duration::hours(1);
    params.not_after = now + time::Duration::days(10 * 365);
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Constrained(0));
    params.key_usages = vec![
        rcgen::KeyUsagePurpose::KeyCertSign,
        rcgen::KeyUsagePurpose::CrlSign,
        rcgen::KeyUsagePurpose::DigitalSignature,
    ];
    params.distinguished_name = rcgen::DistinguishedName::new();
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, format!("X-Pilot Crossbow CA {suffix}"));
    params
        .distinguished_name
        .push(rcgen::DnType::OrganizationName, "X-Pilot Crossbow");

    let cert = params
        .self_signed(&key)
        .map_err(|e| format!("sign CA cert: {e}"))?;
    let cert_pem = cert.pem();
    let key_pem = key.serialize_pem();

    let (cert_path, key_path) = ca_paths(state);
    if let Some(dir) = cert_path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    crate::platform::fs_perms::write_private(&key_path, key_pem.as_bytes())
        .map_err(|e| format!("write ca.key: {e}"))?;
    crate::platform::fs_perms::write_private(&cert_path, cert_pem.as_bytes())
        .map_err(|e| format!("write ca.crt: {e}"))?;

    // If Concord is running with MITM enabled, trigger a reload so it picks up the new CA.
    let should_reload = {
        let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
        store.data().engine.engine == crossbow_core::Engine::Concord
            && store.data().mitm.enable
            && state.core().status() == CoreStatus::Running
    };
    if should_reload {
        let _ = commit_config_change(state, |_| Ok(()));
    }

    Ok(inspect_ca(state))
}

#[tauri::command]
pub(crate) async fn mitm_export_ca(app: AppHandle) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || mitm_export_ca_blocking(&app.state::<AppState>()))
        .await
        .map_err(|e| e.to_string())?
}

fn mitm_export_ca_blocking(state: &AppState) -> Result<bool, String> {
    let (cert_path, _) = ca_paths(state);
    if !cert_path.is_file() {
        return Err(tr_msg("请先生成 MITM 根证书", "Generate the MITM CA certificate first").into());
    }
    let Some(dest) = rfd::FileDialog::new()
        .set_file_name("x-pilot-crossbow-ca.crt")
        .add_filter("Certificate", &["crt", "pem"])
        .save_file()
    else {
        return Ok(false);
    };
    std::fs::copy(&cert_path, &dest)
        .map_err(|e| trf!("导出证书失败：{e}", "Failed to export certificate: {e}"))?;
    Ok(true)
}

#[tauri::command]
pub(crate) async fn mitm_trust_ca(app: AppHandle) -> Result<MitmCaStatus, String> {
    tauri::async_runtime::spawn_blocking(move || mitm_trust_ca_blocking(&app.state::<AppState>()))
        .await
        .map_err(|e| e.to_string())?
}

fn mitm_trust_ca_blocking(state: &AppState) -> Result<MitmCaStatus, String> {
    let (cert_path, _) = ca_paths(state);
    if !cert_path.is_file() {
        return Err(tr_msg("请先生成 MITM 根证书", "Generate the MITM CA certificate first").into());
    }
    #[cfg(windows)]
    {
        let out = crate::process::command("certutil.exe")
            .args(["-user", "-addstore", "Root"])
            .arg(&cert_path)
            .output()
            .map_err(|e| trf!("调用证书安装工具失败：{e}", "Failed to launch certutil: {e}"))?;
        if !out.status.success() {
            let detail = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let msg = if !detail.is_empty() { detail } else { stdout };
            return Err(if msg.is_empty() {
                tr_msg(
                    "证书未安装，请在系统弹窗中确认信任",
                    "Certificate was not installed; confirm trust in the Windows prompt",
                )
                .into()
            } else {
                msg
            });
        }
        return Ok(inspect_ca(state));
    }
    #[cfg(not(windows))]
    {
        Err(tr_msg(
            "请导出证书后在系统钥匙串/证书管理器中手动信任",
            "Export the certificate and trust it in your system certificate store",
        )
        .into())
    }
}
