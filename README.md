# DPIra1n

**DPIra1n** is a Windows CLI toolkit for managing DPI bypass and VPN backends.

The project provides an interactive command-line shell, service profiles, VPN engine management, and Windows system proxy integration.

> **Development status:** VPN management is implemented for Xray and sing-box. The DPI bypass backend (winws.exe / WinDivert) is not yet integrated into the active runtime.

## Features

- Interactive CLI shell with standard and developer modes.
- Service profiles for managing groups of services and domains.
- VPN configuration import and profile management.
- Xray and sing-box engine discovery, validation, launch, and shutdown.
- Windows per-user HTTP/HTTPS system proxy management.
- VPN proxy status, HTTPS latency checks, and external IP lookup.
- Process identity checks before terminating managed VPN processes.
- Local runtime logs for engine diagnostics.

## Supported VPN formats

DPIra1n can import and register:

| Format | Import | Runtime |
|---|---:|---:|
| Xray JSON | Yes | Yes |
| sing-box JSON | Yes | Yes |
| WireGuard | Yes | Not implemented |
| OpenVPN | Yes | Not implemented |
| Clash / Mihomo YAML | Yes | Not implemented |

Only Xray and sing-box currently have runtime adapters.

## Commands

### General

```text
help
status
profiles
profile show
profile use <id>
config
version
clear
exit
```

### VPN management

```text
vpn import "<path>" [format]
vpn list
vpn show <id>
vpn remove <id>
vpn engines
vpn test <id>
vpn connect <id>
vpn disconnect
```

### VPN proxy and diagnostics

```text
vpn proxy on
vpn proxy off
vpn proxy status
vpn status
vpn ping
vpn ip
```

### Developer mode

```text
audit
doctor
```

Developer commands are available only in Developer Mode.

## Important behavior and limitations

### VPN connections

- `vpn test` validates a configuration using the selected engine. It does not establish a connection.
- `vpn connect` launches the selected Xray or sing-box engine.
- DPIra1n manages one VPN session at a time.
- Existing VPN processes are not automatically adopted or terminated.

### Windows system proxy

- `vpn proxy on` enables the Windows per-user HTTP/HTTPS proxy when a compatible local HTTP inbound is available.
- This affects applications that respect Windows proxy settings.
- It is not full-device VPN routing, does not provide TUN routing, and does not guarantee that all applications or UDP traffic use the VPN.
- DPIra1n saves the previous proxy settings and attempts to restore them on disconnect.
- If another application changes proxy settings while DPIra1n owns them, DPIra1n avoids overwriting those external changes.

### Process safety

Before stopping a managed VPN process, DPIra1n verifies its recorded PID, executable path, and process start time when available.

It does not use broad process-name termination commands such as `taskkill /IM`.

### DPI bypass status

The `winws.exe` / WinDivert integration is not active in this version. DPIra1n does not currently perform DPI traffic interception or bypass on its own.

### Logs and sensitive data

- Engine output is stored under `runtime/logs/`.
- VPN configuration contents are not intentionally printed by DPIra1n.
- Runtime logs may contain diagnostic information from third-party engines. Review them before sharing.
- Keep your personal `config.toml`, VPN configurations, and credentials private.

## Installation and build

### Requirements

- Windows
- Rust toolchain with Rust 2024 edition support

Clone the repository and build:

```powershell
cargo build --release
```

Copy the executable to the project root if needed:

```powershell
Copy-Item .\target\release\dpira1n.exe .\dpira1n.exe -Force
```

### First launch

```powershell
.\dpira1n.bat
```

Developer Mode:

```powershell
& ".\dpira1n (FORDEV).bat"
```

On first launch, DPIra1n can initialize `config.toml` from `config.toml.example` when the project profiles directory is present.

## Project structure

```text
DPIra1n/
├── crates/
│   ├── dpira1n-core/
│   └── dpira1n-cli/
├── profiles/
├── config.toml.example
├── dpira1n.bat
├── dpira1n (FORDEV).bat
├── Cargo.toml
├── Cargo.lock
└── LICENSE
```

Local configuration, engine binaries, runtime data, logs, and build artifacts are excluded from version control.

## License

DPIra1n is licensed under the **GNU General Public License v3.0 only**.

See [LICENSE](LICENSE).