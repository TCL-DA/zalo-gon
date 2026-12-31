//! Mo file tim duoc: PDF bang Chrome; tai lieu/anh/ban ve bang chuong trinh mac dinh; loai khac (co the la chuong trinh:
//! .exe .bat .js .lnk...) CHI hien trong Explorer, khong bao gio tu chay.

use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

const MO_THANG: [&str; 30] = [
    "doc", "docx", "xls", "xlsx", "ppt", "pptx", "csv", "txt", "rtf", "jpg", "jpeg", "png", "gif", "webp", "bmp", "mp4", "mov",
    "mp3", "m4a", "wav", "zip", "rar", "7z", "dwg", "dxf", "stp", "step", "ai", "psd", "ipt",
];

#[derive(Debug, PartialEq)]
enum Cach {
    Chrome,
    MacDinh,
    ChiHien,
}

fn cach_mo(tep: &Path, chi_hien: bool) -> Cach {
    let duoi = tep.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    match duoi.as_str() {
        _ if chi_hien => Cach::ChiHien,
        "pdf" => Cach::Chrome,
        d if MO_THANG.contains(&d) => Cach::MacDinh,
        _ => Cach::ChiHien,
    }
}

pub fn mo(tep: &Path, chi_hien: bool) {
    let kq = match cach_mo(tep, chi_hien) {
        Cach::Chrome => match crate::ngoai::chrome() {
            Some(c) => Command::new(c).arg(tep).spawn(),
            None => Command::new("explorer.exe").arg(tep).spawn(),
        },
        Cach::MacDinh => Command::new("explorer.exe").arg(tep).spawn(),
        // explorer doi dung dang /select,"duong dan" (raw_arg: Rust tu boc ngoac se sai)
        Cach::ChiHien => Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", tep.display())).spawn(),
    };
    if let Err(e) = kq {
        crate::chung::ghi_log(&format!("kho-tep: khong mo duoc {}: {e}", tep.display()));
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn khong_tu_chay_chuong_trinh() {
        assert_eq!(cach_mo(Path::new("a.PDF"), false), Cach::Chrome);
        assert_eq!(cach_mo(Path::new("a.xlsx"), false), Cach::MacDinh);
        for x in ["a.exe", "a.bat", "a.pdf.lnk", "a.js", "a.vbs", "a.xlsm", "a"] {
            assert_eq!(cach_mo(Path::new(x), false), Cach::ChiHien, "{x}");
        }
        assert_eq!(cach_mo(Path::new("a.pdf"), true), Cach::ChiHien);
    }
}
