use nix::ioctl_readwrite_buf;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::os::unix::io::AsRawFd;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

ioctl_readwrite_buf!(hid_send_feature_report, b'H', 0x06, u8);
ioctl_readwrite_buf!(hid_get_feature_report, b'H', 0x07, u8);

/// 100% 精準對位的 7 頁專屬分區配色顯存
const CUSTOM_THEME: [[u8; 56]; 7] = [
    [
        0xff, 0xf7, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff,
        0x11, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xf7, 0x00, 0x00, 0xff, 0xff, 0xaa, 0x03, 0x1c,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xf7, 0x00, 0xaa, 0x03, 0x1c,
        0xaa, 0x03, 0x1c, 0x00, 0xff, 0xff, 0x11, 0xff, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0xff, 0xf7, 0x00, 0x00, 0xff, 0xff, 0xaa, 0x03, 0x1c, 0x00, 0xff, 0xff, 0x11, 0xff,
        0x00, 0x00, 0x00, 0x00, 0xff, 0xf7, 0x00, 0x00, 0xff, 0xff, 0x00, 0xff, 0xff, 0x00, 0xff,
        0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xf7, 0x00, 0x00, 0x40, 0xff, 0x00, 0x40,
        0xff, 0x00, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff,
    ],
    [
        0xf7, 0x00, 0x00, 0x40, 0xff, 0x00, 0x40, 0xff, 0x00, 0x40, 0xff, 0x11, 0xff, 0x00, 0x00,
        0x00, 0x00, 0xff, 0xf7, 0x00, 0x00, 0x40, 0xff, 0x11, 0xff, 0x00, 0x00, 0x40, 0xff, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xf7, 0x00, 0x11, 0xff, 0x00, 0x11, 0xff, 0x00, 0x00,
        0x40, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xf7, 0x00,
    ],
    [
        0x00, 0x40, 0xff, 0x11, 0xff, 0x00, 0x00, 0x40, 0xff, 0x11, 0xff, 0x00, 0x00, 0x00, 0x00,
        0xff, 0xf7, 0x00, 0x00, 0x40, 0xff, 0x00, 0x40, 0xff, 0x00, 0x40, 0xff, 0x11, 0xff, 0x00,
        0x00, 0x00, 0x00, 0xff, 0xf7, 0x00, 0x00, 0x40, 0xff, 0x00, 0x40, 0xff, 0x00, 0x40, 0xff,
        0x11, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xf7, 0x00, 0x00, 0x40,
    ],
    [
        0xff, 0x00, 0x00, 0x00, 0x00, 0x40, 0xff, 0xf5, 0x9c, 0x59, 0xf5, 0x9c, 0x59, 0xff, 0xf7,
        0x00, 0x00, 0x40, 0xff, 0x00, 0x40, 0xff, 0xf5, 0x9c, 0x59, 0xf5, 0x9c, 0x59, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0xf5, 0x9c, 0x59, 0xf5, 0x9c, 0x59, 0x00, 0x00, 0x00, 0xf5, 0x9c,
        0x59, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ],
];

fn find_m7w_vendor_hidraw() -> Option<String> {
    let entries = fs::read_dir("/sys/class/hidraw").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let uevent_path = format!("/sys/class/hidraw/{}/device/uevent", name);
        let desc_path = format!("/sys/class/hidraw/{}/device/report_descriptor", name);

        if let Ok(uevent) = fs::read_to_string(&uevent_path) {
            let upper = uevent.to_uppercase();
            if upper.contains("00003151") && upper.contains("00004015") {
                if let Ok(desc) = fs::read(&desc_path) {
                    if desc.windows(3).any(|w| w == [0x06, 0xFF, 0xFF]) {
                        return Some(format!("/dev/{}", name));
                    }
                }
            }
        }
    }
    None
}

fn send_cmd(file: &File, bytes: &[u8], checksum_idx: usize) -> Result<[u8; 65], nix::Error> {
    let mut packet = [0u8; 65];
    packet[0] = 0x00;
    let len = bytes.len().min(63);
    packet[1..1 + len].copy_from_slice(&bytes[..len]);

    let sum: u32 = packet[1..1 + checksum_idx].iter().map(|&x| x as u32).sum();
    packet[1 + checksum_idx] = (255 - (sum & 0xFF)) as u8;

    unsafe {
        hid_send_feature_report(file.as_raw_fd(), &mut packet)?;
    }
    thread::sleep(Duration::from_millis(5));

    let mut ack = [0u8; 65];
    ack[0] = 0x00;
    let _ = unsafe { hid_get_feature_report(file.as_raw_fd(), &mut ack) };
    Ok(ack)
}

fn write_static_custom_theme(file: &File, pages: &[[u8; 56]; 7]) -> Result<(), nix::Error> {
    for page_idx in 0..7u8 {
        let mut packet = [0u8; 65];
        packet[0] = 0x00;
        packet[1] = 0x0c;
        packet[2] = 0x00;
        packet[3] = 0x80;
        packet[4] = 0x01;
        packet[5] = page_idx;
        packet[6] = 0x00;
        packet[7] = 0x00;

        let sum: u32 = packet[1..8].iter().map(|&x| x as u32).sum();
        packet[8] = (255 - (sum & 0xFF)) as u8;
        packet[9..65].copy_from_slice(&pages[page_idx as usize]);

        unsafe {
            hid_send_feature_report(file.as_raw_fd(), &mut packet)?;
        }
        thread::sleep(Duration::from_millis(5));
        let mut ack = [0u8; 65];
        ack[0] = 0x00;
        let _ = unsafe { hid_get_feature_report(file.as_raw_fd(), &mut ack) };
    }
    Ok(())
}

fn resolve_light_mode(name: &str) -> (u8, u8) {
    match name.to_lowercase().as_str() {
        "off" | "关闭" | "關閉" => (0x00, 0x00),
        "光波" | "wave" => (0x04, 0x27),
        "涟漪" | "漣漪" | "ripple" => (0x05, 0x07),
        "繁星点点" | "繁星點點" | "stars" => (0x06, 0x07),
        "川流不息" | "flow" => (0x07, 0x07),
        "如影随形" | "如影隨形" | "shadow" => (0x08, 0x07),
        "聚合" | "converge" => (0x09, 0x07),
        "正弦波" | "sine" => (0x0a, 0x07),
        "彩泉涌动" | "彩泉湧動" | "spring" => (0x0b, 0x07),
        "踏雪无痕" | "踏雪無痕" | "snow" => (0x13, 0x07),
        "百花争艳" | "百花爭豔" | "flowers" => (0x0c, 0x07),
        "一石二鸟" | "一石二鳥" | "birds" => (0x0e, 0x07),
        "峰回路转" | "峰迴路轉" | "zigzag" => (0x0f, 0x07),
        "斜风细雨" | "斜風細雨" | "drizzle" => (0x10, 0x07),
        "雨滴" | "raindrop" => (0x11, 0x07),
        "流星" | "meteor" => (0x12, 0x07),
        "常亮" | "steady" => (0x01, 0x07),
        "呼吸" | "breath" => (0x02, 0x07),
        "霓虹" | "neon" => (0x03, 0x08),
        "自定义" | "自定義" | "custom" => (0x0d, 0x00),
        hex => {
            let id = u8::from_str_radix(hex.trim_start_matches("0x"), 16).unwrap_or(0x01);
            let opt = match id {
                0x04 => 0x27,
                0x03 => 0x08,
                0x0d | 0x00 => 0x00,
                _ => 0x07,
            };
            (id, opt)
        }
    }
}

fn set_light(
    file: &File,
    mode: u8,
    opt: u8,
    speed: u8,
    brightness: u8,
    r: u8,
    g: u8,
    b: u8,
) -> Result<(), nix::Error> {
    let pkt = [
        0x07,
        mode,
        speed.clamp(1, 5),
        brightness.min(4),
        opt,
        r,
        g,
        b,
    ];
    send_cmd(file, &pkt, 8)?;
    Ok(())
}

fn remap_key(file: &File, key_idx: u8, modifier: u8, hid_keycode: u8) -> Result<(), nix::Error> {
    let pkt = [0x13, 0x00, key_idx, 0x00, modifier, hid_keycode, 0x00, 0x28];
    send_cmd(file, &pkt, 63)?;
    Ok(())
}

fn print_help() {
    println!("MonsGeek M7W Linux 專屬調試與律動工具:");
    println!("  m7w-controller theme                             -> 寫入你的專屬分區配色");
    println!("  m7w-controller mode <中文/英文模式名> [R] [G] [B] -> 切換內建燈效 (off/光波/常亮/呼吸/自定義...)");
    println!("  m7w-controller color <R> <G> <B>                 -> 設定全鍵常亮純色 (0~255)");
    println!("  m7w-controller remap <鍵位索引> <修飾鍵> <HID鍵碼> -> 寫入硬體改鍵");
    println!("  m7w-controller probe <1..4>                      -> 單步安全探測律動推流封包");
    println!(
        "  m7w-controller music                             -> 啟動零重啟系統音訊 + 麥克風律動"
    );
}

fn main() {
    let path = match find_m7w_vendor_hidraw() {
        Some(p) => p,
        None => {
            eprintln!("❌ 找不到 M7W Vendor 控制節點 (UsagePage 0xFFFF)");
            return;
        }
    };

    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .expect("❌ 無法開啟節點");
    let _ = send_cmd(&file, &[0x8F], 7);

    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");

    match cmd {
        "theme" => {
            let _ = set_light(&file, 0x0d, 0x00, 5, 4, 0, 200, 200);
            write_static_custom_theme(&file, &CUSTOM_THEME).expect("寫入主題失敗");
            println!("🎨 已將你的專屬分區配色寫入 M7W！");
        }
        "color" if args.len() == 5 => {
            let r: u8 = args[2].parse().unwrap_or(255);
            let g: u8 = args[3].parse().unwrap_or(0);
            let b: u8 = args[4].parse().unwrap_or(0);
            set_light(&file, 0x01, 0x07, 5, 4, r, g, b).expect("設定失敗");
            println!("🎨 已切換為常亮 RGB({}, {}, {})", r, g, b);
        }
        "mode" if args.len() >= 3 => {
            let (mode_id, opt) = resolve_light_mode(&args[2]);
            let r: u8 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(250);
            let g: u8 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(255);
            let b: u8 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(250);
            set_light(&file, mode_id, opt, 3, 4, r, g, b).expect("切換模式失敗");
            println!("✨ 已切換燈效「{}」(Mode: 0x{:02X})", args[2], mode_id);
        }
        "remap" if args.len() == 5 => {
            let idx: u8 = args[2].parse().unwrap_or(3);
            let mod_key: u8 = args[3].parse().unwrap_or(0);
            let code: u8 = args[4].parse().unwrap_or(0x29);
            remap_key(&file, idx, mod_key, code).expect("改鍵失敗");
            println!(
                "⌨️ 已將鍵位 {} 映射為 Modifier:{}, Keycode:0x{:02X}",
                idx, mod_key, code
            );
        }
        "probe" => {
            let step: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
            println!("🔍 單步診斷測試第 {} 組指令...", step);

            // 切換至 0x16 (LightMusicFollow2)
            let _ = send_cmd(&file, &[0x07, 0x16, 0x05, 0x04, 0x00, 0x00, 0xc8, 0xff], 8);
            thread::sleep(Duration::from_millis(150));

            let candidates: &[(&str, [u8; 7])] = &[
                (
                    "1: CMD 0x0A (頁模式 80 01)",
                    [0x0a, 0x00, 0x80, 0x01, 0x00, 0x00, 0x00],
                ),
                (
                    "2: CMD 0x0A (簡潔模式 00 00)",
                    [0x0a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
                ),
                (
                    "3: CMD 0x0A (音律能量模式)",
                    [0x0a, 0x01, 0x64, 0xff, 0x64, 0x64, 0x64],
                ),
                (
                    "4: CMD 0x0D (RAM 調色)",
                    [0x0d, 0x00, 0x80, 0x01, 0x00, 0x00, 0x00],
                ),
            ];
            if let Some((name, hdr)) = candidates.get(step.saturating_sub(1)) {
                let mut pkt = [0u8; 64];
                pkt[0..7].copy_from_slice(hdr);
                for chunk in pkt[8..62].chunks_exact_mut(3) {
                    chunk[0] = 0x00;
                    chunk[1] = 0xff;
                    chunk[2] = 0xff;
                }
                match send_cmd(&file, &pkt, 7) {
                    Ok(ack) => println!("✅ 發送 [{}] 成功！回應: {:02X?}", name, &ack[1..9]),
                    Err(e) => println!("⚠️ 發送 [{}] 失敗: {}", name, e),
                }
            }
        }
        "test-wave" => {
            println!(
                "🌊 啟動純代碼呼吸漸變測試（不依賴音訊，觀察鍵盤是否平穩漸亮漸暗，Ctrl+C 結束）..."
            );
            let _ = set_light(&file, 0x16, 0x00, 5, 4, 0, 200, 255);
            thread::sleep(Duration::from_millis(150));

            let mut phase: f32 = 0.0;
            loop {
                phase += 0.12;
                // 產生 0.0 ~ 1.0 的平穩正弦波
                let level = (phase.sin() + 1.0) * 0.5;
                let val = (level * 255.0).round() as u8;

                print!(
                    "\r💡 測試數值: {:3}/255 [{:<20}] ",
                    val,
                    "█".repeat((level * 20.0) as usize)
                );
                let _ = std::io::Write::flush(&mut std::io::stdout());

                // 僅發送單包 0x0D 測試全鍵統一亮度變化（避免 7 頁覆蓋造成顏色錯亂）
                let mut packet = [0u8; 65];
                packet[0] = 0x00;
                packet[1] = 0x0d; // Command: 0x0D
                packet[2] = 0x00;
                packet[3] = 0x80;
                packet[4] = 0x01;
                packet[5] = 0x00; // 僅測試第 0 頁或全局控制
                packet[6] = 0x00;
                packet[7] = 0x00;

                let sum: u32 = packet[1..8].iter().map(|&x| x as u32).sum();
                packet[8] = (255 - (sum & 0xFF)) as u8;

                // 全部填入統一數值 val（純白光漸變，排除 RGB 比例干擾）
                for b in &mut packet[9..65] {
                    *b = val;
                }

                unsafe {
                    let _ = hid_send_feature_report(file.as_raw_fd(), &mut packet);
                }
                thread::sleep(Duration::from_millis(50));
            }
        }
        "music" => {
            // =========================================================================
            // 🎛️ 音樂律動與燈效調校參數區（直接修改這裡的數值即可微調效果）
            // =========================================================================
            // 1. 變色與色彩參數
            let base_hue_speed: f32 = 0.005; // 基礎彩虹流動速度（每幀增加的色相角度，越大越快，0.0 = 靜止不自轉）
            let volume_hue_speed: f32 = 0.005; // 音量影響變色速率（有聲音時額外加速變色的幅度，調低可避免閃太快）
            let color_saturation: f32 = 1.0; // 色彩飽和度（0.0 = 純白光律動，1.0 = 100% 鮮豔彩虹）

            // 2. 亮度範圍與音量影響參數
            let min_brightness: f32 = 0.18; // 最低亮度（安靜時的微光底色，範圍 0.0 ~ 1.0，0.0 = 完全熄滅）
            let max_brightness: f32 = 1.00; // 最高亮度（最大音量時的峰值亮度，範圍 0.0 ~ 1.0）
            let brightness_scale: f32 = 1.0; // 音量影響亮度的幅度倍率（1.0 = 完整吃滿高低亮度區間）

            // 3. 音量靈敏度與反應曲線
            let sink_sensitivity: f32 = 12.0; // 系統音訊（網頁/遊戲/Spotify）靈敏度放大倍率（越大對小音量越敏感）
            let mic_sensitivity: f32 = 19.0; // 麥克風人聲靈敏度放大倍率
            let volume_curve_exp: f32 = 0.45; // 音量響應曲線指數（0.3~0.6 = 放大極小音量細節；1.0 = 原始線性）
            let sink_noise_gate: f32 = 0.002; // 系統音訊底噪過濾門檻（低於此值視為靜音）
            let mic_noise_gate: f32 = 0.002; // 麥克風底噪過濾門檻（避免環境雜音誤觸發）

            // 4. 動態平滑與刷新頻率
            let falloff_smooth: f32 = 0.92; // 燈光回落平滑度（0.0 ~ 0.95，越大燈光暗下去越柔和、越有餘韻）
            let refresh_ms: u64 = 6; // 刷新間隔毫秒（16ms ≈ 60 FPS，33ms ≈ 30 FPS）
                                     // =========================================================================

            fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
                let c = v * s;
                let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
                let m = v - c;
                let (r1, g1, b1) = match h as u32 {
                    0..=59 => (c, x, 0.0),
                    60..=119 => (x, c, 0.0),
                    120..=179 => (0.0, c, x),
                    180..=239 => (0.0, x, c),
                    240..=299 => (x, 0.0, c),
                    _ => (c, 0.0, x),
                };
                (
                    ((r1 + m) * 255.0).round() as u8,
                    ((g1 + m) * 255.0).round() as u8,
                    ((b1 + m) * 255.0).round() as u8,
                )
            }

            println!("🎵 正在啟動可調參數彩虹律動模式 (0x15 + 0x0E)...");
            let _ = set_light(&file, 0x15, 0x00, 0, 4, 0, 0, 0);
            thread::sleep(Duration::from_millis(150));

            let sink_rms = Arc::new(AtomicU32::new(0));
            let mic_rms = Arc::new(AtomicU32::new(0));

            // 監聽系統所有播放音訊
            let sink_clone = Arc::clone(&sink_rms);
            thread::spawn(move || {
                let mut child = Command::new("pw-record")
                    .args([
                        "--raw",
                        "--format=s16",
                        "--rate=16000",
                        "--channels=1",
                        "--target=@DEFAULT_SINK@",
                        "-P",
                        "stream.capture.sink=true",
                        "-P",
                        "node.latency=256/16000",
                        "-",
                    ])
                    .stdout(Stdio::piped())
                    .spawn()
                    .expect("無法啟動系統音訊監聽");

                let mut stdout = child.stdout.take().unwrap();
                let mut buf = [0u8; 512];
                let mut prev_sample: f32 = 0.0;
                while stdout.read_exact(&mut buf).is_ok() {
                    let mut sum_sq: f32 = 0.0;
                    for chunk in buf.chunks_exact(2) {
                        let s = i16::from_le_bytes([chunk[0], chunk[1]]) as f32 / 32768.0;
                        let hp = s - prev_sample; // 濾除超低頻呼吸波與直流偏移
                        prev_sample = s;
                        sum_sq += hp * hp;
                    }
                    let rms = (sum_sq / 256.0).sqrt();
                    sink_clone.store(rms.to_bits(), Ordering::Relaxed);
                }
            });

            // 監聽混響模組輸出 (Fokke van Saane Hall5 [Hall5 Wet Reverb])
            let mic_clone = Arc::clone(&mic_rms);
            thread::spawn(move || {
                let mut child = Command::new("pw-record")
                    .args([
                        "--raw",
                        "--format=s16",
                        "--rate=16000",
                        "--channels=1",
                        "--target=Hall5_Soundstage_Output",
                        "-P",
                        "node.latency=256/16000",
                        "-",
                    ])
                    .stdout(Stdio::piped())
                    .spawn()
                    .expect("無法啟動 Hall5 混響監聽");

                let mut stdout = child.stdout.take().unwrap();
                let mut buf = [0u8; 512];
                let mut prev_sample: f32 = 0.0;
                while stdout.read_exact(&mut buf).is_ok() {
                    let mut sum_sq: f32 = 0.0;
                    for chunk in buf.chunks_exact(2) {
                        let s = i16::from_le_bytes([chunk[0], chunk[1]]) as f32 / 32768.0;
                        let hp = s - prev_sample; // 濾除超低頻底噪與直流偏移
                        prev_sample = s;
                        sum_sq += hp * hp;
                    }
                    let rms = (sum_sq / 256.0).sqrt();
                    mic_clone.store(rms.to_bits(), Ordering::Relaxed);
                }
            });

            let mut smooth_level: f32 = 0.0;
            let mut hue: f32 = 0.0;
            let mut last_rgb = (255u8, 255u8, 255u8);

            println!("✅ 音樂律動已啟動（按 Ctrl+C 結束）：");

            loop {
                thread::sleep(Duration::from_millis(refresh_ms));

                let raw_sink = f32::from_bits(sink_rms.load(Ordering::Relaxed));
                let raw_mic = f32::from_bits(mic_rms.load(Ordering::Relaxed));

                let sys_level = if raw_sink > sink_noise_gate {
                    ((raw_sink - sink_noise_gate) * sink_sensitivity)
                        .min(1.0)
                        .powf(volume_curve_exp)
                } else {
                    0.0
                };

                let voice_level = if raw_mic > mic_noise_gate {
                    ((raw_mic - mic_noise_gate) * mic_sensitivity)
                        .min(1.0)
                        .powf(volume_curve_exp)
                } else {
                    0.0
                };

                let target_level = sys_level.max(voice_level);

                if target_level > smooth_level {
                    smooth_level = target_level;
                } else {
                    let keep = falloff_smooth.clamp(0.0, 0.98);
                    smooth_level = smooth_level * keep + target_level * (1.0 - keep);
                }

                // 計算色相推進（已調低預設變色速率）
                hue = (hue + base_hue_speed + smooth_level * volume_hue_speed) % 360.0;

                // 計算最終輸出亮度，限制在 [min_brightness, max_brightness] 之間
                let dynamic_span = (max_brightness - min_brightness).max(0.0);
                let brightness = (min_brightness + dynamic_span * smooth_level * brightness_scale)
                    .clamp(min_brightness, max_brightness);

                let (r, g, b) = hsv_to_rgb(hue, color_saturation.clamp(0.0, 1.0), brightness);

                let sys_bars = (sys_level * 12.0).round() as usize;
                let mic_bars = (voice_level * 12.0).round() as usize;
                print!(
                    "\r🔊 系統: [{:<12}] | 🎤 麥克風: [{:<12}] | 🌈 色相:{:3.0}° | 💡 亮度:{:3.0}% ",
                    "█".repeat(sys_bars),
                    "█".repeat(mic_bars),
                    hue,
                    brightness * 100.0
                );
                let _ = std::io::Write::flush(&mut std::io::stdout());

                if (r, g, b) != last_rgb {
                    let mut packet = [0u8; 65];
                    packet[0] = 0x00;
                    packet[1] = 0x0e;
                    packet[2] = r;
                    packet[3] = g;
                    packet[4] = b;
                    let sum: u32 = packet[1..8].iter().map(|&x| x as u32).sum();
                    packet[8] = (255 - (sum & 0xFF)) as u8;

                    unsafe {
                        let _ = hid_send_feature_report(file.as_raw_fd(), &mut packet);
                    }
                    last_rgb = (r, g, b);
                }
            }
        }
        _ => print_help(),
    }
}
