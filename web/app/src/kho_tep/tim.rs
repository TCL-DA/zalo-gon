//! Tim file theo MD5: kho tu luu truoc (`file\<khoa>\<ten goc>`), roi cac thu muc "tim" trong cau hinh.
//! Thu muc "tim" chi lap bang KICH THUOC -> duong dan (nhanh, 76.000 tep vai giay); trung kich thuoc moi tinh MD5.

use super::CauHinh;
use md5::{Digest, Md5};
use std::collections::HashMap;
use std::io::Read;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Khong thay thi quet lai, nhung khong day hon chung nay (file moi luu vao may van tim ra).
const QUET_LAI: Duration = Duration::from_secs(600);
/// Tep nho hon chung nay khong dua vao bang (icon, file cau hinh...).
const CO_NHO_NHAT: u64 = 64;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

type Bang = HashMap<u64, Vec<PathBuf>>;

#[derive(Default)]
struct ChiMuc {
    bang: Bang,
    luc: Option<Instant>,
}

pub fn md5_tep(tep: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(tep)?;
    let mut bam = Md5::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        bam.update(&buf[..n]);
    }
    Ok(bam.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Tep trong kho tu luu. Bo qua ban dang tai do (.tai).
pub fn trong_kho(kho: &Path, khoa: &str) -> Option<PathBuf> {
    std::fs::read_dir(kho.join("file").join(khoa))
        .ok()?
        .filter_map(Result::ok)
        .find(|e| e.metadata().is_ok_and(|m| m.is_file()) && !e.file_name().to_string_lossy().ends_with(super::luu::DUOI_TAM))
        .map(|e| e.path())
}

/// Lap bang kich thuoc. KHONG di theo junction/symlink (tranh quet vong), thu muc khong doc duoc thi bo qua.
fn quet(goc: &[PathBuf]) -> Bang {
    let mut bang = Bang::new();
    let mut cho: Vec<PathBuf> = goc.to_vec();
    while let Some(d) = cho.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.filter_map(Result::ok) {
            let Ok(m) = e.metadata() else { continue };
            if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 && m.is_dir() {
                continue;
            }
            if m.is_dir() {
                cho.push(e.path());
            } else if m.len() >= CO_NHO_NHAT {
                bang.entry(m.len()).or_default().push(e.path());
            }
        }
    }
    bang
}

fn khop(bang: &Bang, khoa: &str, co: u64) -> Option<PathBuf> {
    bang.get(&co)?.iter().find(|p| md5_tep(p).is_ok_and(|m| m == khoa)).cloned()
}

pub fn tim(ch: &CauHinh, khoa: &str, co: u64) -> Option<PathBuf> {
    static CHI_MUC: OnceLock<Mutex<ChiMuc>> = OnceLock::new();
    if let Some(p) = ch.luu.as_deref().and_then(|k| trong_kho(k, khoa)) {
        return Some(p);
    }
    let mut cm = CHI_MUC.get_or_init(Mutex::default).lock().ok()?;
    if let Some(p) = khop(&cm.bang, khoa, co) {
        return Some(p);
    }
    if cm.luc.is_some_and(|l| l.elapsed() < QUET_LAI) {
        return None;
    }
    cm.bang = quet(&ch.tim);
    cm.luc = Some(Instant::now());
    khop(&cm.bang, khoa, co)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn tim_theo_md5_khong_theo_ten() {
        let d = std::env::temp_dir().join(format!("otl-tim-{}", std::process::id()));
        let kho = d.join("kho");
        std::fs::create_dir_all(d.join("a").join("b")).expect("tao");
        let dung = vec![7u8; 100];
        let sai = vec![8u8; 100]; // cung kich thuoc, khac noi dung
        std::fs::write(d.join("a").join("bao gia.pdf"), &sai).expect("ghi");
        std::fs::write(d.join("a").join("b").join("ten khac.pdf"), &dung).expect("ghi");
        let khoa = md5_tep(&d.join("a").join("b").join("ten khac.pdf")).expect("md5");
        let ch = CauHinh { luu: Some(kho.clone()), tim: vec![d.join("a")] };
        assert_eq!(tim(&ch, &khoa, 100), Some(d.join("a").join("b").join("ten khac.pdf")));
        assert_eq!(tim(&ch, "00000000000000000000000000000000", 100), None);
        // co trong kho -> uu tien kho; ban tai do khong tinh
        let tk = kho.join("file").join(&khoa);
        std::fs::create_dir_all(&tk).expect("tao");
        std::fs::write(tk.join("x.pdf.tai"), b"do").expect("ghi");
        assert_eq!(trong_kho(&kho, &khoa), None);
        std::fs::write(tk.join("x.pdf"), &dung).expect("ghi");
        assert_eq!(tim(&ch, &khoa, 100), Some(tk.join("x.pdf")));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn md5_chuan() {
        let p = std::env::temp_dir().join(format!("otl-md5-{}", std::process::id()));
        std::fs::write(&p, b"abc").expect("ghi");
        assert_eq!(md5_tep(&p).expect("md5"), "900150983cd24fb0d6963f7d28e17f72");
        let _ = std::fs::remove_file(p);
    }
}
