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

### 1. Udev Permissions / 設定 USB 權限

#### NixOS
Add the following rule to `/etc/nixos/configuration.nix` and run `sudo nixos-rebuild switch`:
```nix
services.udev.extraRules = ''
  KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="3151", MODE="0666", TAG+="uaccess"
'';
```

#### Arch / Ubuntu / Other Distros
Create `/etc/udev/rules.d/99-monsgeek.rules` and reload rules (`sudo udevadm control --reload-rules && sudo udevadm trigger`):
```udev
KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="3151", MODE="0666", TAG+="uaccess"
```

---

## 🎮 Commands & Usage / 完整指令說明

Run commands via `cargo run --release -- <COMMAND>` (or directly via `monsgeek-pipewire-linux <COMMAND>` after `cargo install --path .`):

| Command / 指令格式 | Description / 功能說明 | Example / 範例 |
| :--- | :--- | :--- |
| `music` | Start zero-latency PipeWire audio-reactive rainbow visualizer (Desktop + Mic/Reverb).<br>啟動零重啟全彩音樂律動（同時監聽桌面音訊與麥克風／混響）。 | `cargo run --release -- music` |
| `theme` | Load your 100% pixel-accurate custom per-key RGB color layout.<br>一鍵載入預設的單鍵獨立分區撞色主題。 | `cargo run --release -- theme` |
| `color <R> <G> <B>` | Set all keys to a solid static RGB color (`0`–`255`).<br>設定全鍵常亮純色（RGB 範圍 `0`～`255`）。 | `cargo run --release -- color 0 255 200` |
| `mode <name\|hex> [R] [G] [B]` | Switch between 20 built-in hardware lighting effects (supports English, Chinese, or Hex ID).<br>切換 20 種內建硬體燈效（支援英文、繁/簡中文或 16 進位編號，可選填 RGB 顏色）。 | `cargo run --release -- mode wave`<br>`cargo run --release -- mode 踏雪無痕 255 0 128` |
| `remap <idx> <mod> <hid>` | Write hardware-level key remapping directly into the keyboard.<br>寫入硬體底層按鍵映射（例如將 `CapsLock` 改為 `Esc`）。 | `cargo run --release -- remap 3 0 0x29` |

---

## 🌈 Built-in Lighting Modes / 支援的 20 種內建燈效

Use either the **English name**, **Chinese name**, or **Hex ID** with the `mode` command:

| Hex ID | English Name | 中文名稱 | Command Example / 指令範例 |
| :---: | :--- | :--- | :--- |
| `0x00` | `off` | 關閉 / 熄滅 | `mode off` |
| `0x01` | `steady` | 常亮 | `mode steady 255 255 255` |
| `0x02` | `breath` | 呼吸 | `mode breath 0 200 255` |
| `0x03` | `neon` | 霓虹 | `mode neon` |
| `0x04` | `wave` | 光波 | `mode wave` |
| `0x05` | `ripple` | 漣漪 | `mode ripple` |
| `0x06` | `stars` | 繁星點點 | `mode stars` |
| `0x07` | `flow` | 川流不息 | `mode flow` |
| `0x08` | `shadow` | 如影隨形 | `mode shadow` |
| `0x09` | `converge` | 聚合 | `mode converge` |
| `0x0a` | `sine` | 正弦波 | `mode sine` |
| `0x0b` | `spring` | 彩泉湧動 | `mode spring` |
| `0x0c` | `flowers` | 百花爭豔 | `mode flowers` |
| `0x0d` | `custom` | 自定義 | `mode custom` |
| `0x0e` | `birds` | 一石二鳥 | `mode birds` |
| `0x0f` | `zigzag` | 峰迴路轉 | `mode zigzag` |
| `0x10` | `drizzle` | 斜風細雨 | `mode drizzle` |
| `0x11` | `raindrop` | 雨滴 | `mode raindrop` |
| `0x12` | `meteor` | 流星 | `mode meteor` |
| `0x13` | `snow` | 踏雪無痕 | `mode snow` |

---

## 🎛️ Audio Visualizer Tuning / 音樂律動參數微調

You can customize the visualizer behavior at the top of the `"music"` block in `src/main.rs`:

* **`base_hue_speed` / `volume_hue_speed`:** Control passive rainbow rotation speed and beat-triggered color jump intensity. / 控制基礎彩虹流動速度與音量觸發的變色加速幅度。
* **`min_brightness` / `max_brightness`:** Set ambient idle brightness floor (`0.0`–`1.0`) and peak beat brightness. / 設定安靜時的最低微光亮度與重拍時的最高峰值亮度。
* **`sink_sensitivity` / `mic_sensitivity`:** Adjust gain multipliers for desktop audio and microphone/reverb inputs. / 調整系統音訊與麥克風／混響輸入的靈敏度倍率。
* **`volume_curve_exp`:** Non-linear response curve (`0.45` boosts quiet audio details; `1.0` for linear). / 音量響應曲線指數（`0.45` 可放大極小音量細節，`1.0` 為線性）。
* **`falloff_smooth`:** Decay smoothing factor (`0.0`–`0.98`) for softer fade-out tails. / 燈光回落平滑度，數值越大暗下去越柔和。

