# FexPlayer — Minimal Native Rust Music Player for Windows

A lightweight, native Windows 10/11 desktop music player written purely in Rust (zero Electron, zero WebView, zero external runtime codecs).

## Architecture
- **GUI Framework**: `eframe` / `egui` (`glow` GPU backend, custom borderless window, Windows Segoe UI / Tahoma Unicode & Persian font fallback)
- **Audio Engine**: `rodio` + `symphonia` (MP3, WAV, FLAC, OGG, M4A/AAC), custom lock-free `MeteredSource` for live L/R peak metering, Mono summing, and Channel 1/2 toggles
- **Waveform Engine**: Background-threaded `symphonia` stereo peak extraction for interactive scrubbable waveforms
- **Metadata & Cover Art**: `lofty` + `image` with automatic dominant accent-color extraction
- **Native Windows Integration**: `rfd` native File Explorer dialogs, drag-and-drop, `winresource` embedded `.ico`

## Building the Standalone Windows `.exe` (Release Mode)

### Prerequisites (Windows 10 / 11)
1. Install Rust via [rustup.rs](https://rustup.rs/) (MSVC toolchain `x86_64-pc-windows-msvc`).
2. Install **Visual Studio Build Tools** with the **Desktop development with C++** workload (required by MSVC linker).

### Build Command
```powershell
cargo build --release
```

The standalone, LTO-optimized, stripped executable will be generated at:
```text
target\release\fex_player.exe
```

No extra DLLs or runtime installers are required on standard Windows 10/11 systems.
