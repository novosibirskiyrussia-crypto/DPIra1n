use dpira1n_core::{VERSION, connect_vpn_profile, disconnect_vpn, import_vpn_profile, inspect_components, list_profiles, load_config, load_profile, project_root, remove_vpn_profile, save_config, test_vpn_profile, vpn_engines, vpn_external_ip, vpn_ping, vpn_proxy_status, vpn_system_proxy_on, vpn_system_proxy_off, vpn_system_proxy_status};
use std::io::{self, Write};
#[cfg(windows)]
fn enable_ansi() {
    use std::os::windows::io::AsRawHandle;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleMode(handle: *mut std::ffi::c_void, mode: *mut u32) -> i32;
        fn SetConsoleMode(handle: *mut std::ffi::c_void, mode: u32) -> i32;
    }

    let handle = std::io::stdout().as_raw_handle();
    let mut mode = 0u32;

    unsafe {
        if GetConsoleMode(handle, &mut mode) != 0 {
            let _ = SetConsoleMode(handle, mode | 0x0004);
        }
    }
}

#[cfg(not(windows))]
fn enable_ansi() {}
const LOGO: &str = r#"
██████╗ ██████╗ ██╗██████╗  █████╗ ██╗███╗   ██╗
██╔══██╗██╔══██╗██║██╔══██╗██╔══██╗██║████╗  ██║
██║  ██║██████╔╝██║██████╔╝███████║██║██╔██╗ ██║
██║  ██║██╔═══╝ ██║██╔══██╗██╔══██║██║██║╚██╗██║
██████╔╝██║     ██║██║  ██║██║  ██║██║██║ ╚████║
╚═════╝ ╚═╝     ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚═╝╚═══╝
"#;
fn banner(root: &std::path::Path, dev: bool) {
    let cyan = "\x1b[38;2;0;229;255m";
    let purple = "\x1b[38;2;168;85;247m";
    let green = "\x1b[38;2;57;255;136m";
    let yellow = "\x1b[38;2;255;209;102m";
    let white = "\x1b[1;97m";
    let dim = "\x1b[38;2;120;130;150m";
    let reset = "\x1b[0m";

    println!();
    println!("{cyan}  ╭────────────────────────────────────────────────────────────╮{reset}");
    println!("{cyan}  │{reset}  {green}●{reset} {white}SYSTEM ONLINE{reset}                         {dim}DPIra1n v{VERSION}{reset}");
    println!("{cyan}  ╰────────────────────────────────────────────────────────────╯{reset}");

    println!("{cyan}{LOGO}{reset}");
    println!("{purple}                 N E T W O R K   F R E E D O M{reset}");
    println!("{dim}                    DPI BYPASS TOOLKIT{reset}");
    println!();

    println!("{purple}  ┌─ SYSTEM STATUS ────────────────────────────────────────────┐{reset}");

    match load_config(root) {
        Ok(config) => {
            println!("{cyan}  │{reset}  {green}●{reset} CONFIGURATION  {green}READY{reset}");
            println!("{cyan}  │{reset}  {cyan}◆{reset} ACTIVE PROFILE  {}", config.active_profile);
        }
        Err(error) => {
            println!("{cyan}  │{reset}  {yellow}●{reset} CONFIGURATION  {yellow}ERROR{reset}");
            println!("{cyan}  │{reset}  {dim}{error}{reset}");
        }
    }

    println!("{cyan}  │{reset}  {yellow}○{reset} DPI BACKEND     {yellow}INACTIVE{reset}");
    println!("{cyan}  │{reset}  {cyan}◆{reset} MODE            {}{reset}",
        if dev { "DEVELOPER" } else { "STANDARD" });
    println!("{purple}  └────────────────────────────────────────────────────────────┘{reset}");

    println!();
    println!("{dim}  Type {reset}{cyan}help{reset}{dim} to list commands  •  {reset}{cyan}exit{reset}{dim} to quit{reset}");
    println!();
}
fn help(dev: bool) {
    println!("Commands:\n  help                 Show commands\n  status               Show DPIra1n status\n  profiles             List service profiles\n  profile show         Show active profile\n  profile use <id>     Select a profile\n  config               Show configuration\n  vpn import <path> [format]  Import VPN config\n  vpn list             List imported VPN profiles\n  vpn show <id>        Show VPN profile metadata\n  vpn remove <id>      Remove VPN profile\n  vpn engines          Detect Xray and sing-box\n  vpn test <id>        Validate a VPN config\n  vpn connect <id>     Start a VPN backend\n  vpn disconnect       Stop DPIra1n-managed VPN\n  vpn proxy on         Enable Windows system HTTP/HTTPS proxy\n  vpn proxy off        Restore previous Windows proxy settings\n  vpn proxy status     Show Windows system proxy state\n  vpn status           Show VPN runtime and local proxy status\n  vpn ping             Measure HTTPS latency through VPN proxy\n  vpn ip               Show external IP through VPN proxy\n  version              Show version\n  clear                Clear terminal");
    if dev { println!("  audit                Developer component audit\n  doctor               Developer diagnostics"); }
    println!("  exit                 Exit DPIra1n Shell");
}
fn status(root: &std::path::Path) {
    match load_config(root) {
        Ok(c) => {
            println!("DPIra1n {VERSION}\nActive profile: {}", c.active_profile);
            match load_profile(root, &c.active_profile) {
                Ok(p) => println!("Profile: {} — {}", p.name, p.description),
                Err(e) => println!("Profile error: {e}"),
            }
            match vpn_proxy_status(root) { Ok(v) => println!("VPN: {v}"), Err(e) => println!("VPN status: {e}") }
            println!("DPI backend: not connected; DPI bypass is not active.");
        }
        Err(e) => println!("Configuration error: {e}"),
    }
}
fn profiles(root: &std::path::Path) {
    match list_profiles(root) {
        Ok(items) => {
            println!("Available profiles:");
            for p in items { println!("  {:<14} {} — {}", p.id, p.name, p.description); }
        }
        Err(e) => println!("Profile error: {e}"),
    }
}
fn profile_show(root: &std::path::Path) {
    let c = match load_config(root) { Ok(c) => c, Err(e) => { println!("{e}"); return; } };
    match load_profile(root, &c.active_profile) {
        Ok(p) => {
            println!("{} ({})\n{}", p.name, p.id, p.description);
            for s in p.services {
                println!("\n  {}", s.name);
                for d in s.domains { println!("    - {d}"); }
            }
        }
        Err(e) => println!("{e}"),
    }
}
fn profile_use(root: &std::path::Path, id: &str) {
    if let Err(e) = load_profile(root, id) { println!("{e}"); return; }
    match load_config(root) {
        Ok(mut c) => {
            c.active_profile = id.into();
            match save_config(root, &c) { Ok(()) => println!("Selected profile: {id}"), Err(e) => println!("{e}") }
        }
        Err(e) => println!("{e}"),
    }
}
fn config(root: &std::path::Path) {
    match load_config(root) {
        Ok(c) => println!("Active profile: {}\nEngine: {}\nImported VPN profiles: {}\nDiagnostics: {}", c.active_profile, c.engine.path, c.vpn_profiles.len(), c.diagnostics.enabled),
        Err(e) => println!("{e}"),
    }
}
fn audit(root: &std::path::Path) {
    match load_config(root) {
        Ok(c) => {
            println!("Developer audit — component presence only");
            for x in inspect_components(root, &c) {
                println!("  [{}] {} — {}", if x.exists {"FOUND"} else {"MISSING"}, x.label, x.path.display());
            }
            println!("No engine launched; no network settings changed.");
        }
        Err(e) => println!("{e}"),
    }
}

fn vpn_command(root: &std::path::Path, line: &str) {
    let rest = line.trim().strip_prefix("vpn").unwrap_or("").trim();
    if let Some(args) = rest.strip_prefix("import") {
        let args = args.trim();
        let (path_text, format) = if let Some(after_quote) = args.strip_prefix('"') {
            match after_quote.find('"') {
                Some(end) => {
                    let path = &after_quote[..end];
                    let tail = after_quote[end + 1..].trim();
                    (path, if tail.is_empty() { None } else { tail.split_whitespace().next() })
                }
                None => { println!("Missing closing quote. Usage: vpn import \"<path>\" [format]"); return; }
            }
        } else {
            let mut parts = args.split_whitespace();
            let path = match parts.next() { Some(v) => v, None => { println!("Usage: vpn import \"<path>\" [format]"); return; } };
            (path, parts.next())
        };
        let path = std::path::Path::new(path_text);
        match import_vpn_profile(root, path, format) {
            Ok(p) => println!("Imported VPN profile: {} ({})\nFormat: {}\nConfig path: {}\nConfiguration contents were not copied or displayed.", p.name, p.id, p.format, p.path),
            Err(e) => println!("VPN import failed: {e}"),
        }
        return;
    }
    let mut parts = rest.split_whitespace();
    match parts.next() {
        Some("engines") => match vpn_engines(root) {
            Ok(items) => {
                println!("Detected VPN engines:");
                for (name, path) in items {
                    match path {
                        Some(path) => println!("  [FOUND] {:<10} {}", name, path.display()),
                        None => println!("  [MISSING] {}", name),
                    }
                }
                println!("  Other formats are registered but their runtime adapters are not implemented yet.");
            }
            Err(e) => println!("{e}"),
        },
        Some("test") => {
            let id = match parts.next() { Some(v) => v, None => { println!("Usage: vpn test <id>"); return; } };
            match test_vpn_profile(root, id) {
                Ok((engine, output)) => {
                    println!("Configuration OK.\nEngine: {engine}");
                    if !output.trim().is_empty() { println!("{output}"); }
                }
                Err(e) => println!("VPN test failed: {e}"),
            }
        },
        Some("connect") => {
            let id = match parts.next() { Some(v) => v, None => { println!("Usage: vpn connect <id>"); return; } };
            match connect_vpn_profile(root, id) { Ok(message) => println!("{message}"), Err(e) => println!("VPN connect failed: {e}") }
        },
        Some("disconnect") => match disconnect_vpn(root) { Ok(message) => println!("{message}"), Err(e) => println!("VPN disconnect failed: {e}") },
        Some("proxy") => match parts.next() {
            Some("on") => match vpn_system_proxy_on(root) { Ok(message) => println!("{message}"), Err(e) => println!("System proxy enable failed: {e}") },
            Some("off") | Some("restore") => match vpn_system_proxy_off(root) { Ok(message) => println!("{message}"), Err(e) => println!("System proxy restore failed: {e}") },
            Some("status") => match vpn_system_proxy_status(root) { Ok(message) => println!("{message}"), Err(e) => println!("System proxy status failed: {e}") },
            _ => println!("Usage: vpn proxy on | off | status"),
        },
        Some("status") => match vpn_proxy_status(root) { Ok(message) => println!("{message}"), Err(e) => println!("VPN status failed: {e}") },
        Some("ping") => match vpn_ping(root) { Ok(message) => println!("{message}"), Err(e) => println!("VPN ping failed: {e}") },
        Some("ip") => match vpn_external_ip(root) { Ok(message) => println!("{message}"), Err(e) => println!("VPN IP check failed: {e}") },
        Some("list") => match load_config(root) {
            Ok(c) if c.vpn_profiles.is_empty() => println!("No VPN profiles imported."),
            Ok(c) => {
                println!("Imported VPN profiles:");
                for p in c.vpn_profiles { println!("  {:<18} {:<12} {}", p.id, p.format, p.name); }
            }
            Err(e) => println!("{e}"),
        },
        Some("show") => {
            let id = match parts.next() { Some(v) => v, None => { println!("Usage: vpn show <id>"); return; } };
            match load_config(root) {
                Ok(c) => match c.vpn_profiles.iter().find(|p| p.id == id) {
                    Some(p) => println!("{} ({})\nFormat: {}\nConfig path: {}", p.name, p.id, p.format, p.path),
                    None => println!("VPN profile '{id}' not found."),
                },
                Err(e) => println!("{e}"),
            }
        }
        Some("remove") => {
            let id = match parts.next() { Some(v) => v, None => { println!("Usage: vpn remove <id>"); return; } };
            match remove_vpn_profile(root, id) { Ok(()) => println!("Removed VPN profile '{id}'."), Err(e) => println!("{e}") }
        }
        _ => println!("Usage: vpn import \"<path>\" [format] | vpn list | vpn show <id> | vpn remove <id> | vpn engines | vpn test <id> | vpn connect <id> | vpn disconnect | vpn proxy on|off|status | vpn status | vpn ping | vpn ip"),
    }
}

fn execute(root: &std::path::Path, line: &str, dev: bool) -> bool {
    let mut p = line.split_whitespace();
    let cmd = match p.next() { Some(s) => s.to_ascii_lowercase(), None => return true };
    if cmd == "vpn" { vpn_command(root, line); return true; }
    match cmd.as_str() {
        "help" | "?" => help(dev),
        "status" => status(root),
        "profiles" => profiles(root),
        "profile" => match (p.next(), p.next()) {
            (Some("show"), _) => profile_show(root),
            (Some("use"), Some(id)) => profile_use(root, id),
            _ => println!("Usage: profile show | profile use <id>"),
        },
        "config" => config(root),
        "version" => println!("DPIra1n {VERSION}"),
        "clear" | "cls" => { print!("\x1B[2J\x1B[H"); let _ = io::stdout().flush(); }
        "audit" if dev => audit(root),
        "doctor" if dev => println!("Profile parsing: available\nVPN runtime adapters: Xray and sing-box\nDPI traffic interception: inactive"),
        "audit" | "doctor" => println!("Unknown command. Type 'help'."),
        "exit" | "quit" => return false,
        _ => println!("Unknown command. Type 'help'."),
    }
    true
}
fn shell(root: &std::path::Path, dev: bool) {
    banner(root, dev);
    let stdin = io::stdin();
    loop {
        print!("\x1b[38;2;80;200;255mDPIra1n\x1b[0m{}\x1b[90m › \x1b[0m", if dev {"-dev"} else {""});
        if io::stdout().flush().is_err() { break; }
        let mut line = String::new();
        match stdin.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => if !execute(root, line.trim(), dev) { break; },
            Err(e) => { println!("Input error: {e}"); break; }
        }
    }
    println!("DPIra1n Shell closed.");
}
fn main() {
    enable_ansi();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dev = args.iter().any(|a| a == "--dev");
    let root = match project_root() { Ok(p) => p, Err(e) => { eprintln!("{e}"); std::process::exit(1); } };
    let a: Vec<&str> = args.iter().filter(|a| a.as_str() != "--dev").map(String::as_str).collect();
    if a.is_empty() { shell(&root, dev); return; }
    match a[0] {
        "vpn" => {
            let line = if args.get(1).map(String::as_str) == Some("import") && args.len() >= 3 {
                let format = args.get(3).map(|v| format!(" {v}")).unwrap_or_default();
                format!("vpn import \"{}\"" , args[2]) + &format
            } else {
                args.iter().filter(|a| a.as_str() != "--dev").cloned().collect::<Vec<_>>().join(" ")
            };
            vpn_command(&root, &line)
        },
        "status" => status(&root),
        "profiles" => profiles(&root),
        "version" => println!("DPIra1n {VERSION}"),
        "help" | "--help" | "-h" => help(dev),
        "audit" if dev => audit(&root),
        "audit" => { eprintln!("audit is available only in Developer Mode."); std::process::exit(2); }
        "profile" if a.len() >= 2 && a[1] == "show" => profile_show(&root),
        "profile" if a.len() >= 3 && a[1] == "use" => profile_use(&root, a[2]),
        _ => { eprintln!("Unknown or incomplete command. Run dpira1n.exe help."); std::process::exit(2); }
    }
}
