//! Link ngoai: mo bang Chrome (Thanh thich PDF/link mo bang Chrome, KHONG Edge). Trinh mac dinh may nay la Edge ->
//! mo PDF cham + Ctrl+lan chuot khong zoom. Chrome mo nhanh (thuong da chay san) + Ctrl+lan zoom duoc.

use std::path::PathBuf;

pub fn chrome() -> Option<PathBuf> {
    ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .map(|b| PathBuf::from(b).join(r"Google\Chrome\Application\chrome.exe"))
        .find(|p| p.exists())
}

pub fn mo_ngoai(url: &str) {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return;
    }
    if let Some(c) = chrome() {
        if std::process::Command::new(c).arg(url).spawn().is_ok() {
            return;
        }
    }
    // Khong co Chrome -> trinh mac dinh
    let _ = std::process::Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", url]).spawn();
}

/// Cua so trong (about:blank) hoac cung trang Zalo = cua so con cua Zalo Web (xem anh, popup-viewer).
pub fn cua_so_cua_zalo(url: &str) -> bool {
    url.is_empty() || url == "about:blank" || url.starts_with(crate::URL)
}

#[cfg(test)]
mod thu {
    use super::cua_so_cua_zalo;

    #[test]
    fn phan_biet_cua_so() {
        assert!(cua_so_cua_zalo(""));
        assert!(cua_so_cua_zalo("about:blank"));
        assert!(cua_so_cua_zalo("https://chat.zalo.me/popup-viewer.html"));
        assert!(!cua_so_cua_zalo("https://www.google.com/"));
    }
}
