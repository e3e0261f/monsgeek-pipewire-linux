use nix::ioctl_readwrite_buf;
use std::fs::{self, File, OpenOptions};
use std::os::unix::io::AsRawFd;
use std::thread;
use std::time::Duration;

ioctl_readwrite_buf!(hid_send_feature_report, b'H', 0x06, u8);
ioctl_readwrite_buf!(hid_get_feature_report, b'H', 0x07, u8);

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

fn read_page(file: &File, page: u8) -> [u8; 56] {
    let mut pkt = [0u8; 65];
    pkt[0] = 0x00;
    pkt[1] = 0x8c; // 讀取自定義燈效頁面 (0x0c + 0x80)
    pkt[2] = 0x00;
    pkt[3] = 0x80;
    pkt[4] = 0x01;
    pkt[5] = page;
    let sum: u32 = pkt[1..8].iter().map(|&x| x as u32).sum();
    pkt[8] = (255 - (sum & 0xFF)) as u8;

    unsafe {
        let _ = hid_send_feature_report(file.as_raw_fd(), &mut pkt);
    }
    thread::sleep(Duration::from_millis(10));

    let mut resp = [0u8; 65];
    resp[0] = 0x00;
    unsafe {
        let _ = hid_get_feature_report(file.as_raw_fd(), &mut resp);
    }
    let mut out = [0u8; 56];
    out.copy_from_slice(&resp[9..65]);
    out
}

fn main() {
    let path = find_m7w_vendor_hidraw().expect("❌ 找不到 M7W Vendor 控制節點");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .expect("❌ 無法開啟節點");

    println!("const EXACT_THEME: [[u8; 56]; 7] = [");
    for p in 0..7u8 {
        let data = read_page(&file, p);
        let hex_str: Vec<String> = data.iter().map(|b| format!("0x{:02x}", b)).collect();
        println!("    [{}],", hex_str.join(", "));
    }
    println!("];");
}
