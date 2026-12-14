# monsgeek-pipewire-linux 🎹🎵

**Turn your MonsGeek keyboard into a zero-latency, audio-reactive RGB visualizer on Linux.**

Tired of the official MonsGeek IOT driver being locked to Windows/macOS, leaving your keyboard lighting static on Linux? `monsgeek-pipewire-linux` is a pure-Rust, dependency-free CLI daemon that talks directly to your keyboard's raw HID interface (`/dev/hidraw`) and taps into **PipeWire** for real-time audio visualization.

### ✨ Why you'll love it

* **Zero Flash Wear & Zero Reboots:** Streams real-time RGB frames directly to the keyboard's RAM (`0x0E` / `0x15` protocol) without touching internal flash memory—no disconnects, no stuck keys while typing or gaming.
* **Dual-Stream PipeWire Sync:** Captures both desktop audio (games, Spotify, browser) and microphone/reverb chains simultaneously with ultra-low latency.
* **Custom Per-Key Themes & Hardware Remap:** Dump, restore, and apply 100% pixel-accurate per-key color layouts and write hardware key remaps natively on Linux (tested on NixOS & MonsGeek M7W).

---

## 繁體中文說明

**專為 Linux 玩家打造的純 Rust 驅動與零延遲 PipeWire 音樂律動神器！**

還在苦惱 MonsGeek 官方驅動只支援 Windows/macOS，在 Linux 下無法開啟音樂律動，甚至連自定義燈效都得開虛擬機嗎？`monsgeek-pipewire-linux` 是一款完全使用純 Rust 編寫、零外部 C 函式庫依賴的輕量級工具，直接透過 Linux 內核 `/dev/hidraw` 與鍵盤底層通訊，讓你的 MonsGeek 鍵盤在 Linux 下也能隨音樂節拍全彩躍動！

### 🌟 核心亮點

* **純 RAM 推流、零 Flash 損耗、絕不重啟：** 透過逆向破譯的純記憶體即時推流協議（`0x0E`），徹底告別頻繁寫入 Flash 導致鍵盤斷線重啟或打字卡鍵的問題，一邊聽歌、打遊戲一邊全速打字依然絲滑。
* **PipeWire 全音源 + 麥克風雙路融合：** 同時監聽系統所有軟體音效（網頁、遊戲、Spotify）與麥克風／混響效果器鏈，內建高通差分濾波器消除底噪，再小的音量也能精準捕捉鼓點。
* **100% 精準單鍵分區配色與硬體改鍵：** 支援一鍵匯出與載入網頁版畫好的自定義單鍵燈效矩陣，並可直接寫入硬體級按鍵映射（已在 NixOS + MonsGeek M7W 完整實測通過）。

---

## 🚀 Quick Start / 快速開始

### 1. Udev Permissions (NixOS)

Add the following rule to your `/etc/nixos/configuration.nix` and run `sudo nixos-rebuild switch`:

```nix
services.udev.extraRules = ''
  KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="3151", MODE="0666", TAG+="uaccess"
'';
```

### 2. Build & Run

```bash
# Start PipeWire audio-reactive rainbow visualizer
cargo run --release -- music

# Apply custom per-key color theme
cargo run --release -- theme

# Switch built-in lighting effects (e.g., wave, breath, neon, custom)
cargo run --release -- mode wave
```
