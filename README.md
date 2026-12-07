 <div align="center">

# DPIra1n

**A Windows CLI toolkit for DPI bypass and VPN management.**

[![Platform](https://img.shields.io/badge/platform-Windows-0078D6?logo=windows&logoColor=white)](#)
[![Language](https://img.shields.io/badge/language-Rust-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.6.0-purple)](#)

</div>

## ✨ Features

- 🖥️ **Interactive CLI** — clean command-line interface with standard and developer modes
- 🌐 **Service profiles** — predefined profiles for Discord, YouTube, Telegram and AI services
- 🔌 **VPN management** — import, validate, connect and disconnect VPN configurations
- ⚡ **Xray & sing-box** — external VPN engine integration and process management
- ⚙️ **Windows proxy** — automatic per-user HTTP/HTTPS proxy configuration and restoration
- 📡 **Network diagnostics** — VPN status, HTTPS latency and external IP checks
- 🛡️ **Process safety** — process identity verification and careful lifecycle management
- 📝 **Logging** — local runtime logs for troubleshooting

> **Note:** DPI-bypass backend integration (`winws.exe` / WinDivert) is not yet implemented in the active runtime. DPIra1n currently provides VPN management and Windows proxy functionality.

## 📸 Preview

<p align="center">
  <img src="assets/main_menu.jpeg" width="850" alt="DPIra1n main menu">
</p>

<p align="center">
  <i>DPIra1n interactive CLI</i>
</p>

## 🛠 Tech stack

| Component | Technology |
|:--|:--|
| Language | Rust 2024 |
| Serialization | Serde / JSON |
| Configuration | TOML |
| VPN engines | Xray / sing-box |
| Platform | Windows 10 / 11 |
| Build system | Cargo |

## 🔨 Build

Requirements: Windows 10/11 and Rust toolchain with Rust 2024 edition support.

```powershell
git clone https://github.com/novosibirskiyrussia-crypto/DPIra1n.git
cd DPIra1n

cargo build --release
```

### Launch

```powershell
.\dpira1n.bat
```

Developer mode:

```powershell
& ".\dpira1n (FORDEV).bat"
```

On first launch, DPIra1n can initialize its local configuration from `config.toml.example`.

## 📦 Supported formats

| Format | Import | Runtime |
|:--|:--:|:--:|
| Xray JSON | ✅ | ✅ |
| sing-box JSON | ✅ | ✅ |
| WireGuard | ✅ | Planned |
| OpenVPN | ✅ | Planned |
| Clash / Mihomo YAML | ✅ | Planned |

## 💻 Commands

```text
help                  Show available commands
status                Show application status
profiles              List service profiles
profile use <id>      Switch active profile

vpn import <path>     Import a VPN configuration
vpn list              List configurations
vpn test <id>         Validate a configuration
vpn connect <id>      Start a VPN session
vpn disconnect        Stop the current session

vpn proxy on          Enable Windows proxy
vpn proxy off         Restore previous proxy settings
vpn proxy status      Show proxy status

vpn ping              Check HTTPS latency
vpn ip                Check external IP
```

## 📜 License

DPIra1n is licensed under the **GNU General Public License v3.0 only**.

See [LICENSE](LICENSE) for details.

---

<div align="center">

**DPIra1n — Network Freedom Toolkit**

*Built with Rust. Designed for Windows.*

</div>