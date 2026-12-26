# ⚡ SYSWATCH

\<h3 align="center">Monitor Your System. Understand Your Machine.\</h3>

\<p align="center">   A real-time system monitoring dashboard built with Rust.   \<br/>   Lightweight, fast, and designed for developers. \</p>

\<p align="center">   \<img src="[https://img.shields.io/badge/Rust-2021-orange?style=for-the-badge&logo=rust](https://img.shields.io/badge/Rust-2021-orange?style=for-the-badge\&logo=rust)" />   \<img src="[https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-blue?style=for-the-badge](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-blue?style=for-the-badge)" />   \<img src="[https://img.shields.io/badge/Interface-Terminal-green?style=for-the-badge](https://img.shields.io/badge/Interface-Terminal-green?style=for-the-badge)" />   \<img src="[https://img.shields.io/badge/Version-1.0.0-purple?style=for-the-badge](https://img.shields.io/badge/Version-1.0.0-purple?style=for-the-badge)" /> \</p>

---

## 🖥️ Overview

**SYSWATCH** is a lightweight real-time system monitoring application built with Rust.

It provides essential information about your computer, including CPU usage, memory consumption, disk storage, running processes, and operating system details through an interactive terminal dashboard.

Designed for developers, students, and system enthusiasts who want to understand their machine's performance.

## ✨ Features

| Feature               | Description                          |
| --------------------- | ------------------------------------ |
| CPU Monitoring        | Real-time CPU usage                  |
| RAM Monitoring        | Used and total memory                |
| Swap Monitoring       | Virtual memory information           |
| Disk Monitoring       | Storage capacity and available space |
| Process Monitoring    | Top 10 processes by CPU usage        |
| System Information    | Hostname and OS information          |
| System Uptime         | Computer running duration            |
| Auto Refresh          | Automatic data updates               |
| Interactive Dashboard | Terminal-based user interface        |

## 🛠️ Tech Stack

- **Rust** — Core programming language.
- **sysinfo** — System information monitoring.
- **Ratatui** — Terminal user interface.
- **Crossterm** — Terminal interaction and keyboard handling.

## 📸 Dashboard Preview

> Add your actual SYSWATCH screenshot here after running the application.

```text
SYSWATCH | REAL-TIME SYSTEM MONITOR

SYSTEM INFORMATION
Host: YOUR-PC
OS: Windows
Uptime: 2d 5h 30m

CPU USAGE             RAM USAGE
[========      ]     [==========  ]
     65%                  72%

DISK MONITOR
Mount     Total    Used     Available
C:\       256 GB   120 GB   136 GB

TOP PROCESSES
PID      PROCESS       CPU       MEMORY
1234     explorer      12.5%     250 MB
5678     chrome         8.2%     850 MB

Q: Quit | R: Refresh
```

## 📦 Installation

### Requirements

- Rust stable toolchain.
- Cargo package manager.
- Windows, Linux, or macOS.
- On Windows MSVC: Visual Studio C++ Build Tools and Windows SDK.

### Clone Repository

```bash
git clone https://github.com/USERNAME/syswatch.git
```

### Enter Directory

```bash
cd syswatch
```

### Download Dependencies

```bash
cargo fetch
```

### Run Application

```bash
cargo run
```

### Build Release

```bash
cargo build --release
```

## 🎮 Keyboard Controls

| Key | Action                     |
| --- | -------------------------- |
| Q   | Exit application           |
| ESC | Exit application           |
| R   | Refresh system information |

## 📁 Project Structure

```text
syswatch/
│
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── system.rs
│   └── ui.rs
│
├── Cargo.toml
├── Cargo.lock
├── README.md
└── .gitignore
```

## 📚 Learning Objectives

This project explores:

- Rust modules and code organization.
- Structs and implementations.
- System resource monitoring.
- Memory and CPU information.
- Process management information.
- Terminal user interfaces.
- Keyboard event handling.
- External Rust libraries.
- Error handling.

## 🗺️ Roadmap 2026

- [x] CPU monitoring.
- [x] RAM monitoring.
- [x] Disk monitoring.
- [x] Process monitoring.
- [x] System information.
- [x] Automatic refresh.
- [ ] CPU usage history graph.
- [ ] Network monitoring.
- [ ] Process search.
- [ ] Process sorting.
- [ ] GPU monitoring.
- [ ] Modern desktop GUI.
- [ ] System alerts.

## 🤝 Contributing

Contributions, suggestions, and improvements are welcome!

1. Fork the repository.
2. Create a feature branch.
3. Commit your changes.
4. Open a Pull Request.

## 👨‍💻 Author

**Iki Kahfi**

GitHub: [@USERNAME](https://github.com/hunters0245)

## 📄 License

This project is intended for educational and personal development purposes.

---

\<p align="center">
&#x20; \<b>⚡ SYSWATCH\</b>
&#x20; \<br/>
&#x20; Built with ❤️ and Rust.
&#x20; \<br/>
&#x20; Monitor Your System. Understand Your Machine.
\</p>
