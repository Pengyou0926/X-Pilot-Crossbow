use serde::Deserialize;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
use winreg::RegKey;
use zip::ZipArchive;

pub const APP_NAME: &str = "X-Pilot Crossbow";
pub const LEGACY_APP_NAMES: [&str; 3] = ["X-Pliot Crossbow", "X-Pliot Clash", "Crossbow"];
pub const APP_VERSION: &str = "1.1.0";
pub const BUNDLE_ID: &str = "com.richard.crossbow";
pub const SERVICE_NAME: &str = "CrossbowService";
pub const SERVICE_DISPLAY_NAME: &str = "X-Pilot Crossbow Service";
pub const MAIN_EXE: &str = "crossbow-desktop.exe";
pub const PAYLOAD_FILES: [&str; 7] = [
    "crossbow-desktop.exe",
    "crossbow-service.exe",
    "concord.exe",
    "wintun.dll",
    "LICENSE",
    "THIRD-PARTY-NOTICES.md",
    "LICENSE-GPL-3.0.txt",
];
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallOptions {
    pub install_dir: String,
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
    pub auto_start: bool,
    pub auto_start_core: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitialState {
    pub mode: String,
    pub install_dir: String,
    pub auto_start: bool,
    pub auto_start_core: bool,
}

pub fn default_install_dir() -> String {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    for sub in [
        r"Software\richard\X-Pilot Crossbow",
        r"Software\richard\X-Pliot Crossbow",
        r"Software\richard\X-Pliot Clash",
        r"Software\richard\Crossbow",
    ] {
        if let Ok(key) = hklm.open_subkey_with_flags(sub, KEY_READ) {
            if let Ok(val) = key.get_value::<String, _>("") {
                if !val.trim().is_empty() {
                    return val;
                }
            }
        }
    }
    for sub in [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\X-Pilot Crossbow",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\X-Pliot Crossbow",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\X-Pliot Clash",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Crossbow",
    ] {
        if let Ok(key) = hklm.open_subkey_with_flags(sub, KEY_READ) {
            if let Ok(val) = key.get_value::<String, _>("InstallLocation") {
                if !val.trim().is_empty() {
                    return val;
                }
            }
        }
    }
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
    PathBuf::from(pf).join(APP_NAME).to_string_lossy().into()
}

pub fn detect_initial_state(uninstall_mode: bool) -> InitialState {
    let install_dir = if uninstall_mode {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_string_lossy().into_owned()))
            .unwrap_or_else(default_install_dir)
    } else {
        default_install_dir()
    };

    let has_autostart_in_hive = |root: winreg::HKEY| {
        RegKey::predef(root)
            .open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Run", KEY_READ)
            .ok()
            .is_some_and(|run| {
                run.get_value::<String, _>(APP_NAME).is_ok()
                    || LEGACY_APP_NAMES
                        .iter()
                        .any(|name| run.get_value::<String, _>(name).is_ok())
            })
    };
    let auto_start =
        has_autostart_in_hive(HKEY_CURRENT_USER) || has_autostart_in_hive(HKEY_LOCAL_MACHINE);

    let auto_start_core = app_data_dir()
        .and_then(|dir| fs::read_to_string(dir.join("store.json")).ok())
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .and_then(|v| v.get("ui")?.get("auto_start_core")?.as_bool())
        .unwrap_or(false);

    InitialState {
        mode: if uninstall_mode {
            "uninstall".into()
        } else {
            "install".into()
        },
        install_dir,
        auto_start,
        auto_start_core,
    }
}

pub fn app_data_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join(BUNDLE_ID))
}

fn run_hidden(program: &str, args: &[&str], envs: &[(&str, &str)]) -> io::Result<Output> {
    let mut cmd = Command::new(program);
    cmd.args(args).creation_flags(CREATE_NO_WINDOW);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output()
}

fn encode_utf16le_base64(script: &str) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut raw = Vec::with_capacity(script.len() * 2);
    for unit in script.encode_utf16() {
        raw.extend_from_slice(&unit.to_le_bytes());
    }
    let mut out = String::with_capacity(raw.len().div_ceil(3) * 4);
    for chunk in raw.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn run_ps(script: &str, envs: &[(&str, &str)]) -> io::Result<Output> {
    let encoded = encode_utf16le_base64(script);
    run_hidden(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ],
        envs,
    )
}

fn output_msg(out: &Output) -> String {
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !stderr.is_empty() {
        stderr
    } else if !stdout.is_empty() {
        stdout
    } else {
        format!("退出码 {}", out.status.code().unwrap_or(-1))
    }
}

pub fn parse_stub_len_from_comment(comment: &[u8]) -> Option<u64> {
    let text = std::str::from_utf8(comment).ok()?;
    for token in text.split_whitespace() {
        if let Some(rest) = token.strip_prefix("stub_len=") {
            if let Ok(val) = rest.parse::<u64>() {
                if val > 0 {
                    return Some(val);
                }
            }
        }
    }
    None
}

pub fn verify_self_payload() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("无法获取自身路径: {e}"))?;
    let file = File::open(&exe).map_err(|e| format!("无法打开安装包文件: {e}"))?;
    let archive = ZipArchive::new(file).map_err(|e| format!("无法解析内置安装载荷: {e}"))?;
    let stub_len = parse_stub_len_from_comment(archive.comment())
        .ok_or_else(|| "安装包载荷缺少 stub_len 标记".to_string())?;
    let mut names = Vec::new();
    for required in PAYLOAD_FILES {
        let entry = archive
            .file_names()
            .find(|n| *n == required)
            .ok_or_else(|| format!("安装包载荷缺少必需文件: {required}"))?;
        names.push(entry.to_string());
    }
    Ok(format!(
        "payload_ok stub_len={stub_len} files={}",
        names.join(",")
    ))
}

pub fn extract_payload_and_stub<F>(
    exe_path: &Path,
    install_dir: &Path,
    mut on_file: F,
) -> Result<(), String>
where
    F: FnMut(&str, usize, usize),
{
    let mut file = File::open(exe_path).map_err(|e| format!("打开安装包失败: {e}"))?;
    let mut archive =
        ZipArchive::new(&mut file).map_err(|e| format!("读取内置安装包数据失败: {e}"))?;
    let stub_len = parse_stub_len_from_comment(archive.comment())
        .ok_or_else(|| "安装包缺少有效的卸载器存根信息".to_string())?;

    let total = PAYLOAD_FILES.len();
    for (idx, name) in PAYLOAD_FILES.iter().enumerate() {
        on_file(name, idx, total);
        let mut entry = archive
            .by_name(name)
            .map_err(|e| format!("内置文件缺失 ({name}): {e}"))?;
        let dest = install_dir.join(name);
        let mut out = File::create(&dest).map_err(|e| format!("写入文件失败 ({name}): {e}"))?;
        io::copy(&mut entry, &mut out).map_err(|e| format!("解压文件失败 ({name}): {e}"))?;
        out.flush()
            .map_err(|e| format!("刷新文件失败 ({name}): {e}"))?;
    }
    drop(archive);

    // 仅复制原始安装器存根（前 stub_len 字节）作为 uninstall.exe，避免携带完整安装载荷
    file.seek(SeekFrom::Start(0))
        .map_err(|e| format!("定位安装器存根失败: {e}"))?;
    let mut stub_reader = file.take(stub_len);
    let uninstall_path = install_dir.join("uninstall.exe");
    let mut uninstall_out =
        File::create(&uninstall_path).map_err(|e| format!("生成卸载程序失败: {e}"))?;
    let copied = io::copy(&mut stub_reader, &mut uninstall_out)
        .map_err(|e| format!("写入卸载程序失败: {e}"))?;
    if copied != stub_len {
        return Err(format!(
            "卸载程序写入不完整（期望 {stub_len} 字节，实际 {copied} 字节）"
        ));
    }
    uninstall_out
        .flush()
        .map_err(|e| format!("刷新卸载程序失败: {e}"))?;
    Ok(())
}

fn stop_service_and_owned_processes(
    install_dir: &Path,
    include_appdata: bool,
) -> Result<(), String> {
    let dir_str = install_dir.to_string_lossy().to_string();
    let appdata_str = if include_appdata {
        app_data_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default()
    } else {
        String::new()
    };

    let script = r#"
$ErrorActionPreference = 'Stop'
try {
    $svc = Get-Service -ErrorAction SilentlyContinue | Where-Object { $_.Name -eq 'CrossbowService' } | Select-Object -First 1
    if ($svc) {
        $svc.Refresh()
        $timeout = [TimeSpan]::FromSeconds(30)
        if ($svc.Status -eq 'StartPending') { $svc.WaitForStatus('Running', $timeout); $svc.Refresh() }
        if ($svc.Status -eq 'StopPending') { $svc.WaitForStatus('Stopped', $timeout); $svc.Refresh() }
        if ($svc.Status -eq 'Running') {
            $svc.Stop()
            $svc.WaitForStatus('Stopped', $timeout)
        }
    }
    $prefixes = @()
    if ($env:XP_DIR) { $prefixes += ([IO.Path]::GetFullPath($env:XP_DIR).TrimEnd('\') + '\') }
    if ($env:XP_APPDATA) { $prefixes += ([IO.Path]::GetFullPath($env:XP_APPDATA).TrimEnd('\') + '\') }
    $names = @('crossbow-desktop','crossbow-service','concord','concord-x86_64-pc-windows-msvc','mihomo','mihomo-x86_64-pc-windows-msvc','sing-box','sing-box-x86_64-pc-windows-msvc')
    Get-Process -ErrorAction SilentlyContinue | Where-Object { $names -contains $_.ProcessName } | ForEach-Object {
        $p = $null
        try { $p = $_.Path } catch {}
        if ($p) {
            foreach ($pre in $prefixes) {
                if ($p.StartsWith($pre, [StringComparison]::OrdinalIgnoreCase)) {
                    Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
                    break
                }
            }
        }
    }
    exit 0
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
}
"#;
    let out = run_ps(
        script,
        &[("XP_DIR", &dir_str), ("XP_APPDATA", &appdata_str)],
    )
    .map_err(|e| format!("停止旧进程与服务失败: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "停止 CrossbowService 或占用进程失败：{}",
            output_msg(&out)
        ));
    }
    Ok(())
}

fn wait_files_writable(install_dir: &Path, timeout: Duration) -> Result<(), String> {
    let check_names = [
        "crossbow-desktop.exe",
        "crossbow-service.exe",
        "concord.exe",
        "concord-x86_64-pc-windows-msvc.exe",
        "mihomo.exe",
        "sing-box.exe",
        "mihomo-x86_64-pc-windows-msvc.exe",
        "sing-box-x86_64-pc-windows-msvc.exe",
        "wintun.dll",
    ];
    let deadline = Instant::now() + timeout;
    loop {
        let mut locked: Option<(String, io::Error)> = None;
        for name in check_names {
            let p = install_dir.join(name);
            if p.exists() {
                if let Err(err) = OpenOptions::new().read(true).write(true).open(&p) {
                    locked = Some((p.display().to_string(), err));
                    break;
                }
            }
        }
        match locked {
            None => return Ok(()),
            Some((path, err)) if Instant::now() >= deadline => {
                return Err(format!(
                    "文件仍被占用或无法写入（{path}）：{err}。请关闭占用程序后重试。"
                ));
            }
            Some(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

fn harden_ntfs_acl(install_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(install_dir)
        .map_err(|e| format!("无法创建安装目录 {}: {e}", install_dir.display()))?;
    let dir_str = install_dir.to_string_lossy().to_string();
    let _ = run_hidden("icacls.exe", &[&dir_str, "/reset", "/T", "/Q", "/C"], &[]);
    let out = run_hidden(
        "icacls.exe",
        &[
            &dir_str,
            "/inheritance:r",
            "/grant:r",
            "*S-1-5-18:(OI)(CI)F",
            "*S-1-5-32-544:(OI)(CI)F",
            "*S-1-5-32-545:(OI)(CI)RX",
        ],
        &[],
    )
    .map_err(|e| format!("执行目录权限加固失败: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "安装路径必须位于支持 NTFS 权限的磁盘分区（icacls 失败：{}）。请更换安装路径。",
            output_msg(&out)
        ));
    }
    Ok(())
}

fn install_service(install_dir: &Path) -> Result<(), String> {
    let svc_exe = install_dir.join("crossbow-service.exe");
    let bin_path_val = format!("\"{}\"", svc_exe.display());

    let out = run_hidden(
        "sc.exe",
        &[
            "create",
            SERVICE_NAME,
            "binPath=",
            &bin_path_val,
            "start=",
            "auto",
            "obj=",
            "LocalSystem",
            "DisplayName=",
            SERVICE_DISPLAY_NAME,
        ],
        &[],
    )
    .map_err(|e| format!("注册系统服务失败: {e}"))?;
    let code = out.status.code().unwrap_or(-1);
    if !out.status.success() && code != 1073 {
        return Err(format!(
            "注册系统服务失败（错误码 {code}）：{}",
            output_msg(&out)
        ));
    }

    let out_cfg = run_hidden(
        "sc.exe",
        &[
            "config",
            SERVICE_NAME,
            "binPath=",
            &bin_path_val,
            "start=",
            "auto",
            "obj=",
            "LocalSystem",
            "DisplayName=",
            SERVICE_DISPLAY_NAME,
        ],
        &[],
    )
    .map_err(|e| format!("配置系统服务失败: {e}"))?;
    if !out_cfg.status.success() {
        return Err(format!("配置系统服务失败：{}", output_msg(&out_cfg)));
    }

    let out_start = run_hidden("sc.exe", &["start", SERVICE_NAME], &[])
        .map_err(|e| format!("启动系统服务失败: {e}"))?;
    let start_code = out_start.status.code().unwrap_or(-1);
    if !out_start.status.success() && start_code != 1056 {
        return Err(format!(
            "启动系统服务失败（错误码 {start_code}）：{}",
            output_msg(&out_start)
        ));
    }
    Ok(())
}

fn create_shortcut(lnk_path: &Path, target: &Path, workdir: &Path) -> Result<(), String> {
    if let Some(parent) = lnk_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建快捷方式目录失败: {e}"))?;
    }
    let script = r#"
$ErrorActionPreference = 'Stop'
try {
    $ws = New-Object -ComObject WScript.Shell
    $sc = $ws.CreateShortcut($env:XP_LNK)
    $sc.TargetPath = $env:XP_TARGET
    $sc.WorkingDirectory = $env:XP_WORKDIR
    $sc.IconLocation = "$env:XP_TARGET,0"
    $sc.Save()
    exit 0
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
}
"#;
    let out = run_ps(
        script,
        &[
            ("XP_LNK", &lnk_path.to_string_lossy()),
            ("XP_TARGET", &target.to_string_lossy()),
            ("XP_WORKDIR", &workdir.to_string_lossy()),
        ],
    )
    .map_err(|e| format!("创建快捷方式失败: {e}"))?;
    if !out.status.success() {
        return Err(format!("创建快捷方式失败：{}", output_msg(&out)));
    }
    Ok(())
}

fn write_registry_metadata(install_dir: &Path) -> Result<(), String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let main_exe_path = install_dir.join(MAIN_EXE);
    let uninstall_exe_path = install_dir.join("uninstall.exe");

    // 1) crossbow:// 深链协议
    let (proto, _) = hklm
        .create_subkey(r"Software\Classes\crossbow")
        .map_err(|e| format!("写入协议注册表失败: {e}"))?;
    let _ = proto.set_value("URL Protocol", &"");
    let _ = proto.set_value("", &format!("URL:{BUNDLE_ID} protocol"));
    if let Ok((ico, _)) = proto.create_subkey("DefaultIcon") {
        let _ = ico.set_value("", &format!("\"{}\",0", main_exe_path.display()));
    }
    if let Ok((cmd, _)) = proto.create_subkey(r"shell\open\command") {
        let _ = cmd.set_value("", &format!("\"{}\" \"%1\"", main_exe_path.display()));
    }

    // 清理旧版注册表残留，避免「应用与功能」出现重复条目
    for legacy in LEGACY_APP_NAMES {
        let _ = hklm.delete_subkey_all(format!(r"Software\richard\{legacy}"));
        let _ = hklm.delete_subkey_all(format!(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{legacy}"
        ));
    }

    // 2) 安装目录记录
    let (manu, _) = hklm
        .create_subkey(format!(r"Software\richard\{APP_NAME}"))
        .map_err(|e| format!("写入安装路径注册表失败: {e}"))?;
    let _ = manu.set_value("", &install_dir.to_string_lossy().as_ref());

    // 3) 应用与功能（Uninstall）入口
    let (uninst, _) = hklm
        .create_subkey(format!(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{APP_NAME}"
        ))
        .map_err(|e| format!("写入卸载注册表失败: {e}"))?;
    uninst
        .set_value("DisplayName", &APP_NAME)
        .map_err(|e| e.to_string())?;
    let _ = uninst.set_value("DisplayVersion", &APP_VERSION);
    let _ = uninst.set_value("Publisher", &APP_NAME);
    let _ = uninst.set_value("DisplayIcon", &format!("{},0", main_exe_path.display()));
    let _ = uninst.set_value("InstallLocation", &install_dir.to_string_lossy().as_ref());
    let _ = uninst.set_value(
        "UninstallString",
        &format!("\"{}\" --uninstall", uninstall_exe_path.display()),
    );
    let _ = uninst.set_value("MainBinaryName", &MAIN_EXE);
    let _ = uninst.set_value("NoModify", &1u32);
    let _ = uninst.set_value("NoRepair", &1u32);
    let _ = uninst.set_value("EstimatedSize", &95_000u32);
    Ok(())
}

fn set_autostart_registry(install_dir: &Path, enable: bool) -> Result<(), String> {
    if let Ok(hklm_run) = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Run", KEY_WRITE)
    {
        let _ = hklm_run.delete_value(APP_NAME);
        for legacy in LEGACY_APP_NAMES {
            let _ = hklm_run.delete_value(legacy);
        }
    }

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (run, _) = hkcu
        .create_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_READ | KEY_WRITE,
        )
        .map_err(|e| format!("打开开机启动注册表失败: {e}"))?;
    for legacy in LEGACY_APP_NAMES {
        let _ = run.delete_value(legacy);
    }
    if enable {
        let value = format!("\"{}\" --autostart", install_dir.join(MAIN_EXE).display());
        run.set_value(APP_NAME, &value)
            .map_err(|e| format!("写入开机启动项失败: {e}"))?;
    } else {
        let _ = run.delete_value(APP_NAME);
    }
    Ok(())
}

pub fn set_auto_start_core_in_store(app_data: &Path, enabled: bool) -> Result<(), String> {
    fs::create_dir_all(app_data)
        .map_err(|e| format!("创建配置目录失败 ({}): {e}", app_data.display()))?;
    let store_path = app_data.join("store.json");
    let mut root: serde_json::Value = if store_path.exists() {
        let raw =
            fs::read_to_string(&store_path).map_err(|e| format!("读取 store.json 失败: {e}"))?;
        serde_json::from_str(&raw).map_err(|e| format!("解析 store.json 失败: {e}"))?
    } else {
        serde_json::json!({
            "schema_version": 2,
            "profiles": [],
            "overrides": [],
        })
    };

    let obj = root
        .as_object_mut()
        .ok_or_else(|| "store.json 顶层格式无效".to_string())?;
    let ui_entry = obj.entry("ui").or_insert_with(|| serde_json::json!({}));
    if !ui_entry.is_object() {
        *ui_entry = serde_json::json!({});
    }
    if let Some(ui_obj) = ui_entry.as_object_mut() {
        ui_obj.insert("auto_start_core".into(), serde_json::Value::Bool(enabled));
    }
    let formatted =
        serde_json::to_string_pretty(&root).map_err(|e| format!("序列化 store.json 失败: {e}"))?;
    fs::write(&store_path, formatted).map_err(|e| format!("保存 store.json 失败: {e}"))?;
    Ok(())
}

fn desktop_shortcut_path() -> Option<PathBuf> {
    std::env::var_os("PUBLIC")
        .map(|p| {
            PathBuf::from(p)
                .join("Desktop")
                .join(format!("{APP_NAME}.lnk"))
        })
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|p| {
                PathBuf::from(p)
                    .join("Desktop")
                    .join(format!("{APP_NAME}.lnk"))
            })
        })
}

fn start_menu_shortcut_path() -> Option<PathBuf> {
    std::env::var_os("ProgramData").map(|p| {
        PathBuf::from(p)
            .join(r"Microsoft\Windows\Start Menu\Programs")
            .join(APP_NAME)
            .join(format!("{APP_NAME}.lnk"))
    })
}

pub fn run_install<F>(opts: InstallOptions, mut progress: F) -> Result<(), String>
where
    F: FnMut(u8, &str),
{
    let raw_dir = opts.install_dir.trim();
    if raw_dir.is_empty() {
        return Err("安装位置不能为空。".into());
    }
    let install_dir = PathBuf::from(raw_dir);

    progress(8, "正在停止旧版服务与残留进程...");
    stop_service_and_owned_processes(&install_dir, false)?;
    if let Some(data_dir) = app_data_dir() {
        let _ = fs::remove_file(data_dir.join("app.pid"));
    }

    progress(16, "正在检查文件占用状态...");
    wait_files_writable(&install_dir, Duration::from_secs(12))?;

    progress(24, "正在准备安装目录与安全权限...");
    harden_ntfs_acl(&install_dir)?;

    let current_exe = std::env::current_exe().map_err(|e| format!("读取安装包路径失败: {e}"))?;
    extract_payload_and_stub(&current_exe, &install_dir, |name, idx, total| {
        let pct = 30 + ((idx * 38) / total.max(1)) as u8;
        progress(pct, &format!("正在写入组件 {name}..."));
    })?;

    progress(74, "正在注册并启动系统服务...");
    install_service(&install_dir)?;

    progress(86, "正在写入注册表与协议关联...");
    write_registry_metadata(&install_dir)?;

    let main_exe = install_dir.join(MAIN_EXE);
    if opts.desktop_shortcut {
        progress(90, "正在创建桌面快捷方式...");
        if let Some(lnk) = desktop_shortcut_path() {
            if let Some(parent) = lnk.parent() {
                for legacy in LEGACY_APP_NAMES {
                    let _ = fs::remove_file(parent.join(format!("{legacy}.lnk")));
                }
            }
            create_shortcut(&lnk, &main_exe, &install_dir)?;
        }
    }
    if opts.start_menu_shortcut {
        progress(93, "正在创建开始菜单快捷方式...");
        if let Some(pd) = std::env::var_os("ProgramData") {
            let programs = PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs");
            for legacy in LEGACY_APP_NAMES {
                let _ = fs::remove_dir_all(programs.join(legacy));
            }
        }
        if let Some(lnk) = start_menu_shortcut_path() {
            create_shortcut(&lnk, &main_exe, &install_dir)?;
        }
    }

    progress(96, "正在应用开机启动与内核选项...");
    set_autostart_registry(&install_dir, opts.auto_start)?;
    if let Some(data_dir) = app_data_dir() {
        set_auto_start_core_in_store(&data_dir, opts.auto_start_core)?;
    }

    progress(100, "安装完成");
    Ok(())
}

pub fn run_uninstall<F>(
    install_dir: &Path,
    delete_app_data: bool,
    mut progress: F,
) -> Result<(), String>
where
    F: FnMut(u8, &str),
{
    progress(15, "正在停止服务与运行中的进程...");
    stop_service_and_owned_processes(install_dir, true)?;

    progress(35, "正在移除系统服务...");
    let _ = run_hidden("sc.exe", &["delete", SERVICE_NAME], &[]);

    progress(55, "正在清理快捷方式与注册表...");
    if let Some(lnk) = desktop_shortcut_path() {
        let _ = fs::remove_file(&lnk);
        if let Some(parent) = lnk.parent() {
            for legacy in LEGACY_APP_NAMES {
                let _ = fs::remove_file(parent.join(format!("{legacy}.lnk")));
            }
        }
    }
    if let Some(lnk) = start_menu_shortcut_path() {
        if let Some(dir) = lnk.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }
    if let Some(pd) = std::env::var_os("ProgramData") {
        let programs = PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs");
        for legacy in LEGACY_APP_NAMES {
            let _ = fs::remove_dir_all(programs.join(legacy));
        }
    }

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let _ = hklm.delete_subkey_all(format!(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{APP_NAME}"
    ));
    let _ = hklm.delete_subkey_all(format!(r"Software\richard\{APP_NAME}"));
    for legacy in LEGACY_APP_NAMES {
        let _ = hklm.delete_subkey_all(format!(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{legacy}"
        ));
        let _ = hklm.delete_subkey_all(format!(r"Software\richard\{legacy}"));
    }
    let _ = hklm.delete_subkey_all(r"Software\Classes\crossbow");
    for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        if let Ok(run) = RegKey::predef(root)
            .open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Run", KEY_WRITE)
        {
            let _ = run.delete_value(APP_NAME);
            for legacy in LEGACY_APP_NAMES {
                let _ = run.delete_value(legacy);
            }
        }
    }

    progress(75, "正在删除程序文件...");
    for name in [
        "crossbow-desktop.exe",
        "crossbow-service.exe",
        "concord.exe",
        "concord-x86_64-pc-windows-msvc.exe",
        "mihomo.exe",
        "sing-box.exe",
        "mihomo-x86_64-pc-windows-msvc.exe",
        "sing-box-x86_64-pc-windows-msvc.exe",
        "wintun.dll",
        "LICENSE",
        "THIRD-PARTY-NOTICES.md",
        "LICENSE-GPL-3.0.txt",
    ] {
        let _ = fs::remove_file(install_dir.join(name));
    }
    let _ = fs::remove_dir_all(install_dir.join("service-runtime"));

    if delete_app_data {
        progress(90, "正在删除订阅与应用配置数据...");
        if let Some(data_dir) = app_data_dir() {
            let _ = fs::remove_dir_all(data_dir);
        }
    }

    // 卸载器自身在进程退出后通过后台延迟命令自删并清理空目录
    if let Ok(self_exe) = std::env::current_exe() {
        let raw_cmd = format!(
            "/C ping 127.0.0.1 -n 2 >NUL & del /F /Q \"{}\" & rmdir \"{}\"",
            self_exe.display(),
            install_dir.display()
        );
        let _ = Command::new("cmd.exe")
            .raw_arg(&raw_cmd)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }

    progress(100, "卸载完成");
    Ok(())
}

pub fn launch_installed_app(install_dir: &Path) -> Result<(), String> {
    let exe = install_dir.join(MAIN_EXE);
    if !exe.exists() {
        return Err(format!("找不到主程序：{}", exe.display()));
    }
    Command::new("explorer.exe")
        .arg(&exe)
        .spawn()
        .map_err(|e| format!("启动应用失败: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::write::SimpleFileOptions;
    use zip::CompressionMethod;

    #[test]
    fn parse_stub_len_reads_valid_comment_and_rejects_missing() {
        assert_eq!(
            parse_stub_len_from_comment(b"stub_len=123456"),
            Some(123456)
        );
        assert_eq!(
            parse_stub_len_from_comment(b"v=1.0.0 stub_len=42 foo=bar"),
            Some(42)
        );
        assert_eq!(parse_stub_len_from_comment(b"stub_len=0"), None);
        assert_eq!(parse_stub_len_from_comment(b"no_stub_len"), None);
    }

    #[test]
    fn extract_payload_and_stub_unpacks_all_files_and_stub_prefix() {
        let temp = tempfile_dir("extract_test");
        let stub_bytes = b"MZ-FAKE-STUB-HEADER-1234567890";
        let packed_path = temp.join("setup.exe");
        let install_dir = temp.join("installed");
        fs::create_dir_all(&install_dir).unwrap();

        let zip_buf = {
            let mut cursor = io::Cursor::new(Vec::new());
            let mut writer = zip::ZipWriter::new(&mut cursor);
            writer.set_comment(format!("stub_len={}", stub_bytes.len()));
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for name in PAYLOAD_FILES {
                writer.start_file(name, opts).unwrap();
                writer
                    .write_all(format!("content-of-{name}").as_bytes())
                    .unwrap();
            }
            writer.finish().unwrap();
            cursor.into_inner()
        };

        let mut full = Vec::new();
        full.extend_from_slice(stub_bytes);
        full.extend_from_slice(&zip_buf);
        fs::write(&packed_path, &full).unwrap();

        let mut seen = Vec::new();
        extract_payload_and_stub(&packed_path, &install_dir, |name, _, _| {
            seen.push(name.to_string());
        })
        .unwrap();

        assert_eq!(seen.len(), PAYLOAD_FILES.len());
        for name in PAYLOAD_FILES {
            assert_eq!(
                fs::read_to_string(install_dir.join(name)).unwrap(),
                format!("content-of-{name}")
            );
        }
        assert_eq!(
            fs::read(install_dir.join("uninstall.exe")).unwrap(),
            stub_bytes
        );
        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn auto_start_core_store_update_preserves_existing_data_and_creates_new() {
        let temp = tempfile_dir("store_test");
        // 新建
        set_auto_start_core_in_store(&temp, true).unwrap();
        let created: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(temp.join("store.json")).unwrap()).unwrap();
        assert_eq!(created["schema_version"], 2);
        assert_eq!(created["ui"]["auto_start_core"], true);

        // 保留既有字段
        fs::write(
            temp.join("store.json"),
            r#"{"schema_version":2,"profiles":[{"id":"p1"}],"overrides":[],"ui":{"theme":"dark","lang":"zh"}}"#,
        )
        .unwrap();
        set_auto_start_core_in_store(&temp, true).unwrap();
        let updated: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(temp.join("store.json")).unwrap()).unwrap();
        assert_eq!(updated["profiles"][0]["id"], "p1");
        assert_eq!(updated["ui"]["theme"], "dark");
        assert_eq!(updated["ui"]["lang"], "zh");
        assert_eq!(updated["ui"]["auto_start_core"], true);

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn encode_utf16le_base64_matches_known_vector() {
        assert_eq!(encode_utf16le_base64("abc"), "YQBiAGMA");
        assert_eq!(encode_utf16le_base64("exit 0"), "ZQB4AGkAdAAgADAA");
    }

    #[test]
    fn stop_service_and_owned_processes_succeeds_for_empty_temp_dir() {
        let temp = tempfile_dir("stop_proc_test").join("X-Pilot Crossbow");
        fs::create_dir_all(&temp).unwrap();
        stop_service_and_owned_processes(&temp, false).unwrap();
        let _ = fs::remove_dir_all(temp.parent().unwrap());
    }

    #[test]
    fn create_shortcut_writes_lnk_file_with_spaces_in_path() {
        let temp = tempfile_dir("lnk_test");
        let workdir = temp.join("X-Pilot Crossbow");
        fs::create_dir_all(&workdir).unwrap();
        let target = workdir.join("crossbow-desktop.exe");
        fs::write(&target, b"stub").unwrap();
        let lnk = temp.join("shortcuts").join("X-Pilot Crossbow.lnk");

        create_shortcut(&lnk, &target, &workdir).unwrap();
        assert!(lnk.is_file());
        assert!(fs::metadata(&lnk).unwrap().len() > 0);

        let _ = fs::remove_dir_all(&temp);
    }

    fn tempfile_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xpilot_installer_{label}_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }
}
