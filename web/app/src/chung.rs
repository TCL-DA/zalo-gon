//! Ham dung chung: chuoi UTF-16 cho Win32, thu muc exe, nhat ky.

use std::path::{Path, PathBuf};

/// Chuoi Rust -> UTF-16 ket thuc 0 cho API Win32.
pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn thu_muc_exe() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from("."))
}

/// Ban thu chay song song ban that: dat bien ZALO_GON_PORT (cung bien voi zalo-gon.exe) -> doi cong, mutex, ho so.
pub fn cong_thu() -> Option<u16> {
    std::env::var("ZALO_GON_PORT").ok().and_then(|p| p.parse().ok())
}

/// Ten mutex / su kien / thu muc ho so: ban thu them duoi "_thu".
pub fn ten_rieng(ten: &str) -> String {
    if cong_thu().is_some() { format!("{ten}_thu") } else { ten.to_string() }
}

/// Ghi `thanh-tcl.log` canh exe (qua 256 KB thi xoa lam lai).
pub fn ghi_log(msg: &str) {
    use std::io::Write;
    const TOI_DA: u64 = 256 * 1024;
    let f = thu_muc_exe().join("thanh-tcl.log");
    if std::fs::metadata(&f).is_ok_and(|m| m.len() > TOI_DA) {
        let _ = std::fs::remove_file(&f);
    }
    if let Ok(mut h) = std::fs::OpenOptions::new().create(true).append(true).open(f) {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(h, "{t}  {msg}");
    }
}
