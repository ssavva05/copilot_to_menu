# `copilot_to_menu`

A lightweight Windows background utility written in Rust that remaps the **Copilot** key chord (`Left Shift + Left Win + F23`) to the standard **Context Menu** key (`VK_APPS`).

Built with `#![windows_subsystem = "windows"]` and the `windows` crate, it runs quietly without a console window and triggers the context menu without writing files to disk, logging keystrokes, or making network connections.

## How It Works

* **Low-Level Keyboard Hook:** Registers a `WH_KEYBOARD_LL` hook via `SetWindowsHookExW` to watch for the `Left Shift + Left Win + F23` chord in the active user session.
* **Clean Key Injection:** Releases held modifier keys as needed and injects `VK_APPS` (`KEYEVENTF_EXTENDEDKEY`) using `SendInput`.
* **Repeat & Pointer Safety:** Uses `AtomicBool` flags and `compare_exchange` to avoid key auto-repeat races, and checks pointer alignment and nullability before reading `KBDLLHOOKSTRUCT`.
* **Zero Disk or Network I/O:** Keeps state strictly in memory with no file logging, configuration writes, or network calls.

## Build & Run

### Prerequisites
* Rust toolchain (`cargo` and `rustc`)
* Microsoft C++ Build Tools (required by the Windows MSVC toolchain)

### Build Release Binary
```powershell
cargo build --release --locked
```

The compiled executable is produced at:
```text
target\release\copilot_to_menu.exe
```

### Run & Stop
* **Start:** Run `cargo run --release` from the project directory or launch `target\release\copilot_to_menu.exe` directly.
* **Stop:** Press `Ctrl + C` in an attached terminal, or stop the background process with:
  ```powershell
  taskkill /IM copilot_to_menu.exe /F
  ```
  Alternatively, end `copilot_to_menu.exe` in **Task Manager** (`Ctrl + Shift + Esc`).

## Optional Signing & Startup Notes

* **Code Signing (Local Test or Internal PKI):** You can sign `target\release\copilot_to_menu.exe` with Authenticode using `Set-AuthenticodeSignature` in PowerShell or `signtool.exe` from the Windows SDK so the binary's signature can be verified on trusted machines.
* **Windows Startup:** Copy `copilot_to_menu.exe` to a dedicated folder you control (rather than running `cargo run` at startup), open `shell:startup` via `Win + R`, and place a shortcut to the `.exe` there if you want it to start on sign-in.

## Security & Scope Notes

* **Personal Use Focus:** Intended for personal Windows workstations. Because it installs a `WH_KEYBOARD_LL` hook and calls `SendInput`, endpoint security tools or enterprise policies on managed machines may scrutinize or restrict unsigned custom binaries that hook keyboard input.
* **Session & Elevation Limits:** Operates within the current user session and does not intercept keystrokes inside elevated (`Run as Administrator`) windows.
