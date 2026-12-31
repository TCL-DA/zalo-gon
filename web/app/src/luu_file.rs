//! Hop thoai "Luu thanh..." khi tai file trong Zalo Web.
//! WebView2 mac dinh tu luu thang vao Downloads, khong hoi cho luu (Thanh: "bam tai ve no ko hien popup cho luu",
//! 27/11/2026 - bam 2 lan ra 2 ban 117 MB trong Downloads). Nay: hoi bang hop thoai Save cua Windows,
//! dien san ten file, mo san thu muc luu lan truoc; bam Huy = khong tai.

use crate::chung::w;
use std::path::{Path, PathBuf};
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetSaveFileNameW, OFN_EXPLORER, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};

const TIEU_DE: &str = "Lưu file — Thành TCL";
const DAI_TOI_DA: usize = 32 * 1024;

/// Noi nho thu muc luu lan truoc: %LOCALAPPDATA%\ThanhTCL\thu-muc-luu.txt
fn tep_nho() -> Option<PathBuf> {
    std::env::var("LOCALAPPDATA").ok().map(|d| PathBuf::from(d).join("ThanhTCL").join("thu-muc-luu.txt"))
}

fn thu_muc_lan_truoc() -> Option<PathBuf> {
    let p = PathBuf::from(std::fs::read_to_string(tep_nho()?).ok()?.trim());
    p.is_dir().then_some(p)
}

fn nho_thu_muc(p: &Path) {
    if let (Some(tep), Some(cha)) = (tep_nho(), p.parent()) {
        let _ = std::fs::write(tep, cha.to_string_lossy().as_bytes());
    }
}

/// WebView2 tu doi ten khi trung ("May 30kg (2).stp") -> bo hau to " (n)" de goi y dung ten goc.
fn ten_goc(goi_y: &Path) -> String {
    let than = goi_y.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "tai-ve".into());
    let than = match than.rfind(" (") {
        Some(i) if than.ends_with(')') && than[i + 2..than.len() - 1].chars().all(|c| c.is_ascii_digit()) => {
            than[..i].to_string()
        }
        _ => than,
    };
    match goi_y.extension() {
        Some(e) => format!("{than}.{}", e.to_string_lossy()),
        None => than,
    }
}

/// Hoi cho luu. Tra Some(duong dan) khi bam Luu, None khi bam Huy / dong hop thoai.
pub fn hoi(chu: isize, goi_y: &Path) -> Option<PathBuf> {
    let ten = ten_goc(goi_y);
    let mut buf: Vec<u16> = ten.encode_utf16().collect();
    buf.resize(DAI_TOI_DA, 0);
    let duoi = goi_y.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
    let loc: Vec<u16> = if duoi.is_empty() {
        "Tất cả tệp\0*.*\0\0".encode_utf16().collect()
    } else {
        format!("Tệp .{duoi}\0*.{duoi}\0Tất cả tệp\0*.*\0\0").encode_utf16().collect()
    };
    let duoi_w = w(&duoi);
    let thu_muc = thu_muc_lan_truoc().or_else(|| goi_y.parent().map(Path::to_path_buf));
    let thu_muc_w = thu_muc.as_ref().map(|d| w(&d.to_string_lossy()));
    let tieu_de = w(TIEU_DE);

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = chu as _;
    ofn.lpstrFilter = loc.as_ptr();
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrInitialDir = thu_muc_w.as_ref().map_or(std::ptr::null(), |v| v.as_ptr());
    ofn.lpstrTitle = tieu_de.as_ptr();
    ofn.lpstrDefExt = if duoi.is_empty() { std::ptr::null() } else { duoi_w.as_ptr() };
    ofn.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER;

    if unsafe { GetSaveFileNameW(&mut ofn) } == 0 {
        return None;
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    let chon = PathBuf::from(String::from_utf16_lossy(&buf[..n]));
    nho_thu_muc(&chon);
    Some(chon)
}

#[cfg(test)]
mod thu {
    use super::ten_goc;
    use std::path::Path;

    #[test]
    fn bo_hau_to_trung_ten() {
        assert_eq!(ten_goc(Path::new(r"C:\D\May 30kg (2).stp")), "May 30kg.stp");
        assert_eq!(ten_goc(Path::new(r"C:\D\May 30kg.stp")), "May 30kg.stp");
        assert_eq!(ten_goc(Path::new(r"C:\D\bao gia (v2).pdf")), "bao gia (v2).pdf");
        assert_eq!(ten_goc(Path::new(r"C:\D\README")), "README");
    }
}
