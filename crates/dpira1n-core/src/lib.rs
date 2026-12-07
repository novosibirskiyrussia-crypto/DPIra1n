use serde::{Deserialize, Serialize};
use std::{fs, net::ToSocketAddrs, path::{Path, PathBuf}};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub engine: EngineConfig,
    pub interface: InterfaceConfig,
    pub diagnostics: DiagnosticsConfig,
    pub active_profile: String,
    #[serde(default)]
    pub vpn_profiles: Vec<VpnProfile>,
    #[serde(default)]
    pub vpn_engines: VpnEngineConfig,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EngineConfig { pub path: String, pub windivert_dll: String, pub windivert_driver: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InterfaceConfig { pub default: String, pub developer_mode: bool }
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DiagnosticsConfig { pub enabled: bool }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VpnEngineConfig {
    pub xray_path: String,
    pub sing_box_path: String,
}
impl Default for VpnEngineConfig {
    fn default() -> Self { Self { xray_path: String::new(), sing_box_path: String::new() } }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VpnProfile {
    pub id: String,
    pub name: String,
    pub format: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub services: Vec<Service>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Service {
    pub name: String,
    #[serde(default)]
    pub domains: Vec<String>,
}
pub struct ComponentStatus { pub label: &'static str, pub path: PathBuf, pub exists: bool }

impl Default for Config {
    fn default() -> Self {
        Self { engine: EngineConfig::default(), interface: InterfaceConfig::default(),
            diagnostics: DiagnosticsConfig::default(), active_profile: "general".into(), vpn_profiles: Vec::new(), vpn_engines: VpnEngineConfig::default() }
    }
}
impl Default for EngineConfig {
    fn default() -> Self {
        Self { path: "engine/winws.exe".into(), windivert_dll: "engine/WinDivert.dll".into(),
            windivert_driver: "engine/WinDivert64.sys".into() }
    }
}
impl Default for InterfaceConfig {
    fn default() -> Self { Self { default: "shell".into(), developer_mode: false } }
}
impl Default for DiagnosticsConfig {
    fn default() -> Self { Self { enabled: true } }
}

pub fn project_root() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;

    let mut candidates = Vec::new();

    if let Some(dir) = exe.parent() {
        candidates.extend(dir.ancestors().map(Path::to_path_buf));
    }

    candidates.extend(cwd.ancestors().map(Path::to_path_buf));

    for candidate in candidates {
        if candidate.join("config.toml").is_file() {
            return Ok(candidate);
        }

        let example = candidate.join("config.toml.example");
        let config = candidate.join("config.toml");

        if example.is_file() && candidate.join("profiles").is_dir() {
            fs::copy(&example, &config)
                .map_err(|e| format!("Cannot create config.toml from config.toml.example: {e}"))?;

            return Ok(candidate);
        }
    }

    Err("Cannot find project root: config.toml and config.toml.example are missing.".into())
}
pub fn load_config(root: &Path) -> Result<Config, String> {
    let path = root.join("config.toml");
    let source = fs::read_to_string(&path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
    toml::from_str(&source).map_err(|e| format!("Invalid {}: {e}", path.display()))
}
pub fn save_config(root: &Path, config: &Config) -> Result<(), String> {
    let path = root.join("config.toml");
    let source = toml::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(&path, source).map_err(|e| format!("Cannot save {}: {e}", path.display()))
}
pub fn list_profiles(root: &Path) -> Result<Vec<Profile>, String> {
    let dir = root.join("profiles");
    let entries = fs::read_dir(&dir).map_err(|e| format!("Cannot read {}: {e}", dir.display()))?;
    let mut profiles = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|v| v.to_str()) != Some("toml") { continue; }
        let source = fs::read_to_string(&path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
        profiles.push(toml::from_str(&source).map_err(|e| format!("Invalid profile {}: {e}", path.display()))?);
    }
    profiles.sort_by(|a: &Profile, b| a.id.cmp(&b.id));
    Ok(profiles)
}
pub fn load_profile(root: &Path, id: &str) -> Result<Profile, String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("Invalid profile ID.".into());
    }
    let path = root.join("profiles").join(format!("{id}.toml"));
    let source = fs::read_to_string(&path).map_err(|_| format!("Profile '{id}' not found."))?;
    let profile: Profile = toml::from_str(&source).map_err(|e| format!("Invalid profile: {e}"))?;
    if profile.id != id { return Err("Profile ID does not match its filename.".into()); }
    Ok(profile)
}
pub fn inspect_components(root: &Path, config: &Config) -> Vec<ComponentStatus> {
    [("Engine (winws.exe)", &config.engine.path), ("WinDivert DLL", &config.engine.windivert_dll),
     ("WinDivert driver", &config.engine.windivert_driver)]
    .iter().map(|(label, value)| {
        let p = PathBuf::from(value);
        let path = if p.is_absolute() { p } else { root.join(p) };
        ComponentStatus { label, exists: path.is_file(), path }
    }).collect()
}


/// Detects a supported VPN configuration format without executing its backend.
/// Ambiguous JSON is intentionally rejected instead of guessed.
pub fn detect_vpn_format(path: &Path, content: &str) -> Result<String, String> {
    let ext = path.extension().and_then(|v| v.to_str()).unwrap_or("").to_ascii_lowercase();
    let trimmed = content.trim_start();
    match ext.as_str() {
        "ovpn" => return Ok("openvpn".into()),
        "conf" => {
            if content.contains("[Interface]") && content.contains("[Peer]") {
                return Ok("wireguard".into());
            }
            return Err("Unknown .conf format. Expected WireGuard [Interface] and [Peer] sections.".into());
        }
        "yaml" | "yml" => {
            if content.contains("proxies:") && (content.contains("proxy-groups:") || content.contains("rules:")) {
                return Ok("clash/mihomo".into());
            }
            return Err("YAML file does not look like a Clash/Mihomo configuration.".into());
        }
        "json" => {
            if !trimmed.starts_with('{') && !trimmed.starts_with('[') {
                return Err("The file extension is JSON, but its content is not JSON.".into());
            }
            let has_sing = ["\"route\"", "\"experimental\"", "\"dns\"", "\"inbounds\"", "\"outbounds\""]
                .iter().filter(|k| content.contains(**k)).count();
            let has_xray = ["\"routing\"", "\"policy\"", "\"stats\"", "\"api\"", "\"inbounds\"", "\"outbounds\""]
                .iter().filter(|k| content.contains(**k)).count();
            // The common inbounds/outbounds keys are not enough to distinguish the formats.
            let sing_unique = content.contains("\"route\"") || content.contains("\"experimental\"");
            let xray_unique = content.contains("\"routing\"") || content.contains("\"policy\"") || content.contains("\"stats\"");
            return match (sing_unique, xray_unique) {
                (true, false) => Ok("sing-box".into()),
                (false, true) => Ok("xray".into()),
                _ => Err(format!("JSON format is ambiguous (sing-box markers: {has_sing}, Xray markers: {has_xray}). Import with an explicit format: sing-box or xray.")),
            };
        }
        _ => Err("Unsupported file extension. Supported: .json, .yaml, .yml, .conf, .ovpn.".into()),
    }
}

pub fn normalize_vpn_format(value: &str) -> Result<String, String> {
    match value.to_ascii_lowercase().as_str() {
        "sing-box" | "singbox" => Ok("sing-box".into()),
        "xray" | "xray-core" => Ok("xray".into()),
        "wireguard" | "wg" => Ok("wireguard".into()),
        "openvpn" | "ovpn" => Ok("openvpn".into()),
        "clash" | "mihomo" | "clash/mihomo" => Ok("clash/mihomo".into()),
        _ => Err("Unknown format. Use sing-box, xray, wireguard, openvpn, or clash/mihomo.".into()),
    }
}

pub fn import_vpn_profile(root: &Path, file: &Path, explicit_format: Option<&str>) -> Result<VpnProfile, String> {
    let canonical = file.canonicalize().map_err(|e| format!("Cannot access config file: {e}"))?;
    if !canonical.is_file() { return Err("Selected path is not a file.".into()); }
    let metadata = fs::metadata(&canonical).map_err(|e| e.to_string())?;
    if metadata.len() > 5 * 1024 * 1024 {
        return Err("Configuration file is larger than 5 MiB; import was cancelled.".into());
    }
    let content = fs::read_to_string(&canonical)
        .map_err(|e| format!("Cannot read configuration as UTF-8 text: {e}"))?;
    let format = match explicit_format {
        Some(value) => normalize_vpn_format(value)?,
        None => detect_vpn_format(&canonical, &content)?,
    };
    // Do not copy or print configuration contents: they may contain credentials or private keys.
    let stem = canonical.file_stem().and_then(|v| v.to_str()).unwrap_or("vpn");
    let base: String = stem.to_ascii_lowercase().chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let base = base.trim_matches('-');
    let base = if base.is_empty() { "vpn" } else { base };
    let mut config = load_config(root)?;
    let mut id = base.to_string();
    let mut suffix = 2;
    while config.vpn_profiles.iter().any(|p| p.id == id) {
        id = format!("{base}-{suffix}");
        suffix += 1;
    }
    let profile = VpnProfile {
        id,
        name: stem.to_string(),
        format,
        path: canonical.to_string_lossy().into_owned(),
    };
    config.vpn_profiles.push(profile.clone());
    save_config(root, &config)?;
    Ok(profile)
}

pub fn remove_vpn_profile(root: &Path, id: &str) -> Result<(), String> {
    let mut config = load_config(root)?;
    let before = config.vpn_profiles.len();
    config.vpn_profiles.retain(|p| p.id != id);
    if config.vpn_profiles.len() == before {
        return Err(format!("VPN profile '{id}' not found."));
    }
    save_config(root, &config)
}


#[derive(Debug, Clone, Serialize, Deserialize)]
struct VpnSession {
    id: String,
    format: String,
    pid: u32,
    executable: String,
    config_path: String,
    log_path: String,
    #[serde(default)]
    started_at_unix_ms: i64,
}

fn vpn_session_path(root: &Path) -> PathBuf { root.join("runtime").join("vpn-session.toml") }
fn load_vpn_session(root: &Path) -> Result<Option<VpnSession>, String> {
    let path = vpn_session_path(root);
    if !path.exists() { return Ok(None); }
    let source = fs::read_to_string(&path).map_err(|e| format!("Cannot read VPN session state: {e}"))?;
    let session = toml::from_str(&source).map_err(|e| format!("Invalid VPN session state: {e}"))?;
    Ok(Some(session))
}
fn save_vpn_session(root: &Path, session: &VpnSession) -> Result<(), String> {
    let path = vpn_session_path(root);
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| format!("Cannot create runtime directory: {e}"))?;
    let source = toml::to_string_pretty(session).map_err(|e| e.to_string())?;
    fs::write(path, source).map_err(|e| format!("Cannot save VPN session: {e}"))
}
fn clear_vpn_session(root: &Path) -> Result<(), String> {
    let path = vpn_session_path(root);
    if path.exists() { fs::remove_file(path).map_err(|e| format!("Cannot clear VPN session: {e}"))?; }
    Ok(())
}


#[derive(Debug, Clone, Serialize, Deserialize)]
struct WindowsProxyState {
    #[serde(default)] proxy_enable_exists: bool,
    #[serde(default)] proxy_enable: u32,
    #[serde(default)] proxy_server_exists: bool,
    #[serde(default)] proxy_server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProxySession {
    previous: WindowsProxyState,
    applied_proxy_server: String,
}

fn proxy_session_path(root: &Path) -> PathBuf { root.join("runtime").join("system-proxy-session.toml") }
fn load_proxy_session(root: &Path) -> Result<Option<ProxySession>, String> {
    let path = proxy_session_path(root);
    if !path.exists() { return Ok(None); }
    let source = fs::read_to_string(&path).map_err(|e| format!("Cannot read system proxy recovery state: {e}"))?;
    toml::from_str(&source).map(Some).map_err(|e| format!("Invalid system proxy recovery state: {e}"))
}
fn save_proxy_session(root: &Path, session: &ProxySession) -> Result<(), String> {
    let path = proxy_session_path(root);
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| format!("Cannot create runtime directory: {e}"))?;
    let source = toml::to_string_pretty(session).map_err(|e| e.to_string())?;
    fs::write(path, source).map_err(|e| format!("Cannot save system proxy recovery state: {e}"))
}
fn clear_proxy_session(root: &Path) -> Result<(), String> {
    let path = proxy_session_path(root);
    if path.exists() { fs::remove_file(path).map_err(|e| format!("Cannot clear system proxy recovery state: {e}"))?; }
    Ok(())
}

#[cfg(windows)]
fn windows_proxy_read() -> Result<WindowsProxyState, String> {
    let script = r#"$ErrorActionPreference='Stop'; $p='HKCU:\Software\Microsoft\Windows\CurrentVersion\Internet Settings'; $k=Get-Item -LiteralPath $p; $n=$k.GetValueNames(); $e=$n -contains 'ProxyEnable'; $s=$n -contains 'ProxyServer'; $o=[ordered]@{proxy_enable_exists=$e;proxy_enable=0;proxy_server_exists=$s;proxy_server=''}; if($e){$o.proxy_enable=[uint32]$k.GetValue('ProxyEnable')}; if($s){$o.proxy_server=[string]$k.GetValue('ProxyServer')}; $o | ConvertTo-Json -Compress"#;
    let output = std::process::Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", script]).output()
        .map_err(|e| format!("Cannot read Windows proxy settings: {e}"))?;
    if !output.status.success() { return Err(format!("Cannot read Windows proxy settings: {}", String::from_utf8_lossy(&output.stderr).trim())); }
    serde_json::from_slice(&output.stdout).map_err(|e| format!("Cannot parse Windows proxy settings: {e}"))
}


#[cfg(windows)]
fn windows_proxy_apply(server: Option<&str>, previous: &WindowsProxyState) -> Result<(), String> {
    let server_literal = server
        .map(|v| format!("'{}'", ps_quote(v)))
        .unwrap_or_else(|| "$null".into());

    // PowerShell requires $true / $false, not Rust's true / false.
    let restore_server = if server.is_none() { "$true" } else { "$false" };
    let restore_enable = if server.is_none() { "$true" } else { "$false" };
    let prev_server_exists = if previous.proxy_server_exists { "$true" } else { "$false" };
    let prev_enable_exists = if previous.proxy_enable_exists { "$true" } else { "$false" };

    let script = format!(
        r#"$ErrorActionPreference='Stop'; $p='HKCU:\Software\Microsoft\Windows\CurrentVersion\Internet Settings';
if ({restore_server}) {{ if ({prev_server_exists}) {{ New-ItemProperty -LiteralPath $p -Name ProxyServer -Value '{prev_server}' -PropertyType String -Force | Out-Null }} else {{ Remove-ItemProperty -LiteralPath $p -Name ProxyServer -ErrorAction SilentlyContinue }} }} else {{ New-ItemProperty -LiteralPath $p -Name ProxyServer -Value {server_literal} -PropertyType String -Force | Out-Null }}
if ({restore_enable}) {{ if ({prev_enable_exists}) {{ New-ItemProperty -LiteralPath $p -Name ProxyEnable -Value {prev_enable} -PropertyType DWord -Force | Out-Null }} else {{ Remove-ItemProperty -LiteralPath $p -Name ProxyEnable -ErrorAction SilentlyContinue }} }} else {{ New-ItemProperty -LiteralPath $p -Name ProxyEnable -Value 1 -PropertyType DWord -Force | Out-Null }}
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class Dpira1nWinInet {{ [DllImport("wininet.dll", SetLastError=true)] public static extern bool InternetSetOption(IntPtr h, int o, IntPtr b, int l); }}'; [void][Dpira1nWinInet]::InternetSetOption([IntPtr]::Zero,39,[IntPtr]::Zero,0); [void][Dpira1nWinInet]::InternetSetOption([IntPtr]::Zero,37,[IntPtr]::Zero,0); 'OK'"#,
        restore_server = restore_server,
        prev_server_exists = prev_server_exists,
        prev_server = ps_quote(&previous.proxy_server),
        server_literal = server_literal,
        restore_enable = restore_enable,
        prev_enable_exists = prev_enable_exists,
        prev_enable = previous.proxy_enable
    );

    let output = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .output()
        .map_err(|e| format!("Cannot update Windows proxy settings: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "Cannot update Windows proxy settings: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    Ok(())
}


#[cfg(not(windows))]
fn windows_proxy_read() -> Result<WindowsProxyState, String> { Err("System proxy integration is currently available on Windows only.".into()) }
#[cfg(not(windows))]
fn windows_proxy_apply(_server: Option<&str>, _previous: &WindowsProxyState) -> Result<(), String> { Err("System proxy integration is currently available on Windows only.".into()) }

fn windows_proxy_matches(state: &WindowsProxyState, enabled: bool, server: &str) -> bool {
    state.proxy_enable == if enabled { 1 } else { 0 } && (!enabled || state.proxy_server.eq_ignore_ascii_case(server))
}

pub fn vpn_system_proxy_on(root: &Path) -> Result<String, String> {
    let session = load_vpn_session(root)?.ok_or_else(|| "Start a VPN first with 'vpn connect <id>'.".to_string())?;
    if !session_process_state(&session, false)? { return Err("The managed VPN engine is not running.".into()); }
    let endpoint = http_proxy_endpoint_from_config(Path::new(&session.config_path))?;
    let host = endpoint.host.trim_matches(|c| c == '[' || c == ']');
    if !(host.eq_ignore_ascii_case("127.0.0.1") || host.eq_ignore_ascii_case("localhost") || host == "::1") {
        return Err(format!("Refusing to expose a non-loopback proxy as the Windows system proxy: {}", endpoint.host));
    }
    let socket = (host, endpoint.port).to_socket_addrs().map_err(|e| format!("Cannot resolve local HTTP proxy: {e}"))?.next().ok_or_else(|| "Local HTTP proxy address did not resolve.".to_string())?;
    std::net::TcpStream::connect_timeout(&socket, std::time::Duration::from_secs(2)).map_err(|e| format!("Local HTTP proxy is not reachable at {}:{}: {e}", host, endpoint.port))?;
    let formatted_host = if host.contains(':') { format!("[{host}]") } else { host.to_string() };
    let server = format!("http={formatted_host}:{};https={formatted_host}:{}", endpoint.port, endpoint.port);

    if let Some(existing) = load_proxy_session(root)? {
        let current = windows_proxy_read()?;
        if existing.applied_proxy_server == server && windows_proxy_matches(&current, true, &existing.applied_proxy_server) {
            return Ok(format!("Windows system proxy is already enabled by DPIra1n: {server}"));
        }
        return Err("A previous DPIra1n proxy session needs recovery, but Windows proxy settings have changed. Run 'vpn proxy off' to resolve it safely before enabling again.".into());
    }
    let previous = windows_proxy_read()?;
    let backup = ProxySession { previous: previous.clone(), applied_proxy_server: server.clone() };
    // Persist recovery data before touching the registry so a crash cannot lose the previous settings.
    save_proxy_session(root, &backup)?;
    if let Err(error) = windows_proxy_apply(Some(&server), &previous) {
        let _ = windows_proxy_apply(None, &previous);
        return Err(format!("Could not enable system proxy. A recovery record was kept: {error}"));
    }
    let applied = windows_proxy_read()?;
    if !windows_proxy_matches(&applied, true, &server) {
        let _ = windows_proxy_apply(None, &previous);
        return Err("Windows did not retain the requested proxy settings. Previous settings were restored.".into());
    }
    Ok(format!("Windows system proxy enabled: {server}\nHTTP and HTTPS traffic from apps that honor the Windows proxy setting will use the VPN. This is not full-device TUN routing."))
}

pub fn vpn_system_proxy_off(root: &Path) -> Result<String, String> {
    let Some(session) = load_proxy_session(root)? else { return Ok("No DPIra1n-managed Windows system proxy is active.".into()); };
    let current = windows_proxy_read()?;
    if !windows_proxy_matches(&current, true, &session.applied_proxy_server) {
        clear_proxy_session(root)?;
        return Ok("Windows proxy settings were changed outside DPIra1n. They were left untouched; the old recovery record was cleared.".into());
    }
    windows_proxy_apply(None, &session.previous)?;
    clear_proxy_session(root)?;
    Ok("Previous Windows system proxy settings restored.".into())
}

pub fn vpn_system_proxy_status(root: &Path) -> Result<String, String> {
    let Some(session) = load_proxy_session(root)? else {
        let current = windows_proxy_read()?;
        return Ok(if current.proxy_enable != 0 { format!("Windows system proxy is enabled externally: {}", current.proxy_server) } else { "Windows system proxy is disabled (not managed by DPIra1n).".into() });
    };
    let current = windows_proxy_read()?;
    if windows_proxy_matches(&current, true, &session.applied_proxy_server) {
        Ok(format!("Windows system proxy enabled by DPIra1n: {}", session.applied_proxy_server))
    } else {
        Ok("A DPIra1n proxy recovery record exists, but Windows settings no longer match. 'vpn proxy off' will leave the external settings untouched and clear the old record.".into())
    }
}
fn ps_quote(value: &str) -> String { value.replace('\'', "''") }

#[cfg(windows)]
fn session_process_state(session: &VpnSession, stop: bool) -> Result<bool, String> {
    let exe = ps_quote(&session.executable);
    let action = if stop {
        format!("Stop-Process -Id {} -Force -ErrorAction Stop; 'STOPPED'", session.pid)
    } else { "'RUNNING'".to_string() };
    // Windows may expose a canonical Rust path with the \\?\ prefix, while
    // WMI returns a normal DOS path. Compare normalized paths instead.
    // Do not require CommandLine to contain the config path: some Windows
    // launch contexts expose only the image path through WMI.
    let script = format!(
        "$p=Get-CimInstance Win32_Process -Filter 'ProcessId={}'; if (-not $p) {{ 'NOT_OURS' }} else {{ $actual=[string]$p.ExecutablePath; $expected='{}'; if ($actual.StartsWith('\\\\?\\')) {{ $actual=$actual.Substring(4) }}; if ($expected.StartsWith('\\\\?\\')) {{ $expected=$expected.Substring(4) }}; $samePath=([IO.Path]::GetFullPath($actual) -ieq [IO.Path]::GetFullPath($expected)); if (-not $samePath) {{ 'NOT_OURS' }} else {{ try {{ $gp=Get-Process -Id {} -ErrorAction Stop; if ({} -gt 0) {{ $created=([DateTimeOffset]($gp.StartTime.ToUniversalTime())).ToUnixTimeMilliseconds(); $sameStart=([Math]::Abs($created - {}) -le 15000) }} else {{ $sameStart=$true }}; if ($sameStart) {{ {} }} else {{ 'NOT_OURS' }} }} catch {{ 'NOT_VERIFIED' }} }} }}",
        session.pid, exe, session.pid, session.started_at_unix_ms, session.started_at_unix_ms, action
    );
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output().map_err(|e| format!("Cannot query process state: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !output.status.success() { return Err("Windows could not verify the VPN process. It was not stopped.".into()); }
    if stop {
        if stdout == "STOPPED" { Ok(true) }
        else if stdout == "NOT_OURS" { Ok(false) }
        else { Err("VPN process identity could not be verified; refusing to stop it.".into()) }
    } else if stdout == "RUNNING" { Ok(true) }
    else if stdout == "NOT_OURS" { Ok(false) }
    else { Err("VPN process identity could not be verified; refusing to treat it as running.".into()) }
}

#[cfg(not(windows))]
fn session_process_state(_session: &VpnSession, _stop: bool) -> Result<bool, String> {
    Err("VPN runtime process management is currently implemented for Windows only.".into())
}

fn resolve_engine(root: &Path, config: &Config, format: &str) -> Result<PathBuf, String> {
    let configured = match format {
        "xray" => config.vpn_engines.xray_path.trim(),
        "sing-box" => config.vpn_engines.sing_box_path.trim(),
        _ => return Err(format!("Runtime for '{}' is not implemented yet. Supported now: xray, sing-box.", format)),
    };
    if !configured.is_empty() {
        let path = PathBuf::from(configured);
        let path = if path.is_absolute() { path } else { root.join(path) };
        if path.is_file() { return path.canonicalize().map_err(|e| e.to_string()); }
        return Err(format!("Configured {} engine was not found: {}", format, path.display()));
    }
    let candidates: Vec<PathBuf> = match format {
        "xray" => vec![root.join("engine/xray.exe"), PathBuf::from(r"D:\Happ\core\xray.exe")],
        "sing-box" => vec![root.join("engine/sing-box.exe"), PathBuf::from(r"D:\Happ\tun\sing-box.exe")],
        _ => Vec::new(),
    };
    for path in candidates { if path.is_file() { return path.canonicalize().map_err(|e| e.to_string()); } }
    let binary = if format == "xray" { "xray.exe" } else { "sing-box.exe" };
    #[cfg(windows)]
    {
        if let Ok(output) = std::process::Command::new("where.exe").arg(binary).output() {
            if output.status.success() {
                if let Some(line) = String::from_utf8_lossy(&output.stdout).lines().next() {
                    let path = PathBuf::from(line.trim());
                    if path.is_file() { return path.canonicalize().map_err(|e| e.to_string()); }
                }
            }
        }
    }
    Err(format!("{} engine not found. Set its path in config.toml or install it. Searched Happ's default location and PATH.", format))
}

fn find_vpn_profile(root: &Path, id: &str) -> Result<VpnProfile, String> {
    let config = load_config(root)?;
    config.vpn_profiles.into_iter().find(|p| p.id == id)
        .ok_or_else(|| format!("VPN profile '{}' not found.", id))
}


fn find_xray_asset_dir(root: &Path, engine: &Path) -> Option<PathBuf> {
    let mut candidates = vec![root.join("engine")];

    if let Some(parent) = engine.parent() {
        candidates.push(parent.to_path_buf());
    }

    if let Some(path) = std::env::var_os("XRAY_LOCATION_ASSET") {
        candidates.push(PathBuf::from(path));
    }

    candidates.into_iter().find(|dir| {
        dir.join("geoip.dat").is_file()
            && dir.join("geosite.dat").is_file()
    })
}
fn run_backend_check(root: &Path, engine: &Path, format: &str, config_path: &Path) -> Result<String, String> {
    let mut command = std::process::Command::new(engine);

    match format {
        "xray" => {
            command.args(["run", "-test", "-c"]).arg(config_path);

            if let Some(asset_dir) = find_xray_asset_dir(root, engine) {
                command.env("XRAY_LOCATION_ASSET", asset_dir);
            }
        }
        "sing-box" => {
            command.args(["check", "-c"]).arg(config_path);
        }
        _ => return Err(format!("Validation for '{}' is not implemented yet.", format)),
    }

    let output = command.output()
        .map_err(|e| format!("Could not start {}: {e}", format))?;

    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&output.stderr));

    if output.status.success() {
        Ok(text)
    } else {
        Err(if text.trim().is_empty() {
            format!("{} rejected the configuration (exit {}).", format, output.status)
        } else {
            text
        })
    }
}

pub fn vpn_engines(root: &Path) -> Result<Vec<(String, Option<PathBuf>)>, String> {
    let config = load_config(root)?;
    let mut found = Vec::new();
    for format in ["xray", "sing-box"] {
        let path = resolve_engine(root, &config, format).ok();
        found.push((format.to_string(), path));
    }
    Ok(found)
}

pub fn test_vpn_profile(root: &Path, id: &str) -> Result<(String, String), String> {
    let profile = find_vpn_profile(root, id)?;
    let config = load_config(root)?;
    let engine = resolve_engine(root, &config, &profile.format)?;
    let config_path = PathBuf::from(&profile.path);
    if !config_path.is_file() { return Err(format!("VPN config file is missing: {}", config_path.display())); }
    let output = run_backend_check(root, &engine, &profile.format, &config_path)?;
    Ok((engine.display().to_string(), output))
}

pub fn connect_vpn_profile(root: &Path, id: &str) -> Result<String, String> {
    let profile = find_vpn_profile(root, id)?;
    let config = load_config(root)?;
    let engine = resolve_engine(root, &config, &profile.format)?;
    let config_path = PathBuf::from(&profile.path);
    if !config_path.is_file() { return Err(format!("VPN config file is missing: {}", config_path.display())); }
    run_backend_check(root, &engine, &profile.format, &config_path)
        .map_err(|e| format!("Configuration validation failed; VPN was not started. {e}"))?;

    if let Some(active) = load_vpn_session(root)? {
        if session_process_state(&active, false)? {
            return Err(format!("VPN '{}' is already running (PID {}). Disconnect it before starting another VPN.", active.id, active.pid));
        }
        clear_vpn_session(root)?;
    }

    let runtime = root.join("runtime");
    let logs = runtime.join("logs");
    fs::create_dir_all(&logs).map_err(|e| format!("Cannot create runtime log directory: {e}"))?;
    let safe_id: String = profile.id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
    let log_path = logs.join(format!("vpn-{safe_id}.log"));
    let log_file = fs::File::create(&log_path).map_err(|e| format!("Cannot create VPN log: {e}"))?;
    let log_err = log_file.try_clone().map_err(|e| e.to_string())?;
    let mut command = std::process::Command::new(&engine);
    match profile.format.as_str() {
        "xray" => { command.args(["run", "-c"]).arg(&config_path); }
        "sing-box" => { command.args(["run", "-c"]).arg(&config_path); }
        _ => return Err(format!("Runtime for '{}' is not implemented yet.", profile.format)),
    }
    if profile.format == "xray" {
        if let Some(asset_dir) = find_xray_asset_dir(root, &engine) {
            command.env("XRAY_LOCATION_ASSET", asset_dir);
        }
    }

    let child = command.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::from(log_file))
        .stderr(std::process::Stdio::from(log_err))
        .spawn().map_err(|e| format!("Could not launch {}: {e}", profile.format))?;
    let started_at_unix_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("System clock error: {e}"))?
        .as_millis() as i64;
    let session = VpnSession {
        id: profile.id.clone(), format: profile.format.clone(), pid: child.id(),
        executable: engine.to_string_lossy().into_owned(),
        config_path: config_path.canonicalize().unwrap_or(config_path).to_string_lossy().into_owned(),
        log_path: log_path.to_string_lossy().into_owned(),
        started_at_unix_ms,
    };
    if let Err(error) = save_vpn_session(root, &session) {
        let mut child = child;
        let _ = child.kill();
        return Err(error);
    }
    std::thread::sleep(std::time::Duration::from_millis(800));
    if !session_process_state(&session, false)? {
        let _ = clear_vpn_session(root);
        return Err(format!("{} exited immediately. Check its local log: {}", profile.format, log_path.display()));
    }
    Ok(format!("VPN engine started. Profile: {}\nEngine: {}\nPID: {}\nLog: {}\nNote: traffic routing depends on the imported config (proxy inbound or TUN).", profile.id, engine.display(), child.id(), log_path.display()))
}

pub fn vpn_runtime_status(root: &Path) -> Result<String, String> {
    match load_vpn_session(root)? {
        None => Ok("No DPIra1n-managed VPN session.".into()),
        Some(session) => {
            if session_process_state(&session, false)? {
                Ok(format!("VPN running\nProfile: {}\nEngine: {}\nPID: {}", session.id, session.format, session.pid))
            } else {
                clear_vpn_session(root)?;
                Ok(format!("VPN process is not running. Stale session for '{}' was cleared.", session.id))
            }
        }
    }
}

pub fn disconnect_vpn(root: &Path) -> Result<String, String> {
    let proxy_result = vpn_system_proxy_off(root)?;
    let Some(session) = load_vpn_session(root)? else { return Ok(format!("{}\nNo DPIra1n-managed VPN session.", proxy_result)); };
    let stopped = session_process_state(&session, true)?;
    clear_vpn_session(root)?;
    let stop_message = if stopped { format!("Stopped DPIra1n-managed VPN '{}' (PID {}).", session.id, session.pid) }
        else { format!("VPN '{}' was already stopped; stale session cleared.", session.id) };
    Ok(format!("{}\n{}", proxy_result, stop_message))
}


#[derive(Debug, Clone)]
struct ProxyEndpoint {
    scheme: &'static str,
    host: String,
    port: u16,
}

fn proxy_endpoint_from_config(config_path: &Path) -> Result<ProxyEndpoint, String> {
    let source = fs::read_to_string(config_path)
        .map_err(|e| format!("Cannot read VPN config for proxy detection: {e}"))?;
    let json: serde_json::Value = serde_json::from_str(&source)
        .map_err(|e| format!("Cannot inspect JSON proxy inbounds: {e}"))?;
    let inbounds = json.get("inbounds").and_then(serde_json::Value::as_array)
        .ok_or_else(|| "No inbounds array found; this profile may use TUN instead of a local proxy.".to_string())?;

    // Prefer SOCKS because it supports remote DNS with socks5h; fall back to HTTP.
    for wanted in ["socks", "http"] {
        for inbound in inbounds {
            let kind = inbound.get("protocol").or_else(|| inbound.get("type"))
                .and_then(serde_json::Value::as_str).unwrap_or("").to_ascii_lowercase();
            if kind != wanted { continue; }
            let host = inbound.get("listen").and_then(serde_json::Value::as_str)
                .unwrap_or("127.0.0.1").to_string();
            let port_value = inbound.get("port").or_else(|| inbound.get("listen_port"))
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| format!("The {wanted} inbound has no valid port."))?;
            let port = u16::try_from(port_value)
                .map_err(|_| format!("The {wanted} inbound port is outside the valid range."))?;
            if port == 0 { return Err(format!("The {wanted} inbound uses port 0.")); }
            return Ok(ProxyEndpoint { scheme: if wanted == "socks" { "socks5h" } else { "http" }, host, port });
        }
    }
    Err("No SOCKS or HTTP inbound was found. This profile may use TUN; proxy-based ping/IP checks are unavailable.".into())
}

fn http_proxy_endpoint_from_config(config_path: &Path) -> Result<ProxyEndpoint, String> {
    let source = fs::read_to_string(config_path).map_err(|e| format!("Cannot read VPN config for HTTP proxy detection: {e}"))?;
    let json: serde_json::Value = serde_json::from_str(&source).map_err(|e| format!("Cannot inspect JSON HTTP proxy inbounds: {e}"))?;
    let inbounds = json.get("inbounds").and_then(serde_json::Value::as_array).ok_or_else(|| "No inbounds array found; this profile may use TUN instead of a local HTTP proxy.".to_string())?;
    for inbound in inbounds {
        let kind = inbound.get("protocol").or_else(|| inbound.get("type")).and_then(serde_json::Value::as_str).unwrap_or("").to_ascii_lowercase();
        if kind != "http" { continue; }
        let host = inbound.get("listen").and_then(serde_json::Value::as_str).unwrap_or("127.0.0.1").to_string();
        let port_value = inbound.get("port").or_else(|| inbound.get("listen_port")).and_then(serde_json::Value::as_u64).ok_or_else(|| "The HTTP inbound has no valid port.".to_string())?;
        let port = u16::try_from(port_value).map_err(|_| "The HTTP inbound port is outside the valid range.".to_string())?;
        if port == 0 { return Err("The HTTP inbound uses port 0.".into()); }
        return Ok(ProxyEndpoint { scheme: "http", host, port });
    }
    Err("No HTTP inbound found. Add an HTTP inbound to this Xray/sing-box profile; SOCKS-only profiles cannot be applied as the Windows system proxy by this version.".into())
}

fn active_session_and_proxy(root: &Path) -> Result<(VpnSession, ProxyEndpoint), String> {
    let session = load_vpn_session(root)?.ok_or_else(|| "No DPIra1n-managed VPN session. Run 'vpn connect <id>' first.".to_string())?;
    if !session_process_state(&session, false)? {
        let _ = clear_vpn_session(root);
        return Err("The managed VPN engine is not running; stale session state was cleared.".into());
    }
    let endpoint = proxy_endpoint_from_config(Path::new(&session.config_path))?;
    Ok((session, endpoint))
}

fn proxy_url(endpoint: &ProxyEndpoint) -> String {
    let host = if endpoint.host.contains(':') && !endpoint.host.starts_with('[') {
        format!("[{}]", endpoint.host)
    } else { endpoint.host.clone() };
    format!("{}://{}:{}", endpoint.scheme, host, endpoint.port)
}

#[cfg(windows)]
fn curl_program() -> &'static str { "curl.exe" }
#[cfg(not(windows))]
fn curl_program() -> &'static str { "curl" }

pub fn vpn_proxy_status(root: &Path) -> Result<String, String> {
    let (session, endpoint) = active_session_and_proxy(root)?;
    let address = format!("{}:{}", endpoint.host, endpoint.port);
    let socket = (endpoint.host.as_str(), endpoint.port).to_socket_addrs()
        .map_err(|e| format!("Cannot resolve local proxy listen address: {e}"))?
        .next().ok_or_else(|| "Local proxy listen address did not resolve.".to_string())?;
    match std::net::TcpStream::connect_timeout(&socket, std::time::Duration::from_secs(2)) {
        Ok(_) => Ok(format!("VPN engine running\nProfile: {}\nEngine: {}\nPID: {}\nLocal {} proxy: {} (reachable)\nInternet connectivity: not tested; use 'vpn ping'.", session.id, session.format, session.pid, if endpoint.scheme == "socks5h" { "SOCKS5" } else { "HTTP" }, address)),
        Err(e) => Ok(format!("VPN engine running, but local proxy is not reachable\nProfile: {}\nProxy: {}\nReason: {}", session.id, address, e)),
    }
}

pub fn vpn_ping(root: &Path) -> Result<String, String> {
    let (_session, endpoint) = active_session_and_proxy(root)?;
    let proxy = proxy_url(&endpoint);
    let started = std::time::Instant::now();
    let output = std::process::Command::new(curl_program())
        .args(["--silent", "--show-error", "--output", if cfg!(windows) { "NUL" } else { "/dev/null" },
            "--write-out", "%{http_code}", "--proxy", &proxy, "--connect-timeout", "8", "--max-time", "15",
            "https://www.gstatic.com/generate_204"])
        .output().map_err(|e| format!("Could not start curl for proxy latency test: {e}"))?;
    let elapsed = started.elapsed().as_millis();
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("VPN request failed after {elapsed} ms. {}", if detail.is_empty() { format!("curl exit code {}", output.status) } else { detail }));
    }
    let code = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(format!("Proxy request successful\nHTTP status: {}\nRound-trip time: {} ms\nNote: this is HTTPS request latency through the proxy, not ICMP ping.", if code.is_empty() { "unknown" } else { &code }, elapsed))
}

pub fn vpn_external_ip(root: &Path) -> Result<String, String> {
    let (_session, endpoint) = active_session_and_proxy(root)?;
    let proxy = proxy_url(&endpoint);
    let output = std::process::Command::new(curl_program())
        .args(["--fail", "--silent", "--show-error", "--proxy", &proxy,
            "--connect-timeout", "8", "--max-time", "15", "https://api.ipify.org"])
        .output().map_err(|e| format!("Could not start curl for external IP check: {e}"))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if detail.is_empty() { format!("External IP request failed (curl {}).", output.status) } else { detail });
    }
    let ip = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if ip.is_empty() { return Err("External IP service returned an empty response.".into()); }
    Ok(format!("External IP through VPN proxy: {ip}"))
}

