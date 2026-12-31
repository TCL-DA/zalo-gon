//! Tra anh: JPEG/PNG tra nguyen; JPEG XL doi ra JPEG (WebView2/Edge khong co bo giai ma JXL, da thu 15/12/2026),
//! dung lai JPEG goc neu tep la JPEG chuyen ma; ket qua luu dem o %LOCALAPPDATA%\ThanhTCL\anh-cu.

use super::{loi, TraLoi};
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use wry::http::{Response, StatusCode};

const CHAT_LUONG_JPEG: u8 = 90;
/// Canh dai anh thu nho (o kho Anh/Video ~98 px, cat vuong)
const CANH_NHO: usize = 360;
/// Bo dem vuot TRAN thi xoa ban cu nhat toi khi con DICH (chi la ban doi ra, can thi doi lai tu kho).
const DEM_TRAN: u64 = 3 * 1024 * 1024 * 1024;
const DEM_DICH: u64 = 2 * 1024 * 1024 * 1024;

pub fn tra(tep: &Path, nho: bool) -> TraLoi {
    match doc(tep, nho) {
        Ok((byte, loai)) => Response::builder()
            .header("Content-Type", loai)
            .header("Access-Control-Allow-Origin", "*")
            .header("Cache-Control", "max-age=31536000, immutable")
            .body(Cow::Owned(byte))
            .unwrap_or_else(|_| loi(StatusCode::INTERNAL_SERVER_ERROR)),
        Err(e) => {
            crate::chung::ghi_log(&format!("kho-cu: khong doc duoc {}: {e}", tep.display()));
            loi(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Nhan dang theo noi dung (ban trong Cache khong co duoi): JXL = FF 0A (codestream) hoac hop "JXL ".
fn la_jxl(dau: &[u8]) -> bool {
    dau.starts_with(&[0xFF, 0x0A]) || dau.starts_with(&[0, 0, 0, 0x0C, b'J', b'X', b'L', b' '])
}

fn thu_muc_dem() -> PathBuf {
    std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| crate::chung::thu_muc_exe())
        .join("ThanhTCL")
        .join("anh-cu")
}

/// Chay 1 lan luc khoi dong, o luong rieng.
pub fn don_dem() {
    let Ok(rd) = std::fs::read_dir(thu_muc_dem()) else { return };
    let mut ds: Vec<(std::time::SystemTime, u64, PathBuf)> = rd
        .filter_map(Result::ok)
        .filter_map(|e| {
            let m = e.metadata().ok().filter(|m| m.is_file())?;
            Some((m.modified().ok()?, m.len(), e.path()))
        })
        .collect();
    let mut tong: u64 = ds.iter().map(|x| x.1).sum();
    if tong <= DEM_TRAN {
        return;
    }
    ds.sort_unstable_by_key(|x| x.0);
    for (_, byte, p) in ds {
        if tong <= DEM_DICH {
            break;
        }
        if std::fs::remove_file(p).is_ok() {
            tong -= byte;
        }
    }
}

fn tep_dem(tep: &Path, nho: bool) -> Option<PathBuf> {
    let ten = tep.file_stem().and_then(|s| s.to_str())?;
    Some(thu_muc_dem().join(format!("{ten}{}.jpg", if nho { ".nho" } else { "" })))
}

/// Ghi tam roi doi ten: hai luong cung lam mot anh khong doc phai tep dang ghi do.
fn ghi_dem(dem: &Path, jpg: &[u8]) {
    if std::fs::create_dir_all(thu_muc_dem()).is_err() {
        return;
    }
    let tam = dem.with_extension(format!("tmp{:?}", std::thread::current().id()).replace(['(', ')'], ""));
    if std::fs::write(&tam, jpg).is_ok() && std::fs::rename(&tam, dem).is_err() {
        let _ = std::fs::remove_file(&tam);
    }
}

fn doc(tep: &Path, nho: bool) -> Result<(Vec<u8>, &'static str), String> {
    let dem = tep_dem(tep, nho).ok_or("ten tep la")?;
    if let Ok(b) = std::fs::read(&dem) {
        return Ok((b, "image/jpeg")); // da doi san (lam_san.rs) hoac lan truoc
    }
    let byte = std::fs::read(tep).map_err(|e| e.to_string())?;
    if byte.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Ok((byte, "image/png"));
    }
    if byte.starts_with(b"RIFF") && byte.get(8..12) == Some(b"WEBP") {
        return Ok((byte, "image/webp"));
    }
    if byte.starts_with(b"GIF8") {
        return Ok((byte, "image/gif"));
    }
    if !la_jxl(&byte) {
        return Ok((byte, "image/jpeg"));
    }
    let jpg = jxl_sang_jpeg(&byte, nho)?;
    ghi_dem(&dem, &jpg);
    Ok((jpg, "image/jpeg"))
}

/// Doi san mot anh JXL vao bo dem (lam_san.rs). Da co / khong phai JXL / loi -> bo qua.
pub fn lam_dem(tep: &Path, nho: bool) {
    let Some(dem) = tep_dem(tep, nho) else { return };
    if dem.exists() {
        return;
    }
    let Ok(byte) = std::fs::read(tep) else { return };
    if la_jxl(&byte) {
        if let Ok(jpg) = jxl_sang_jpeg(&byte, nho) {
            ghi_dem(&dem, &jpg);
        }
    }
}

/// Thu nho (trung binh theo o vuong) ve canh dai <= CANH_NHO. Tra (pixel, rong, cao); anh da nho -> giu nguyen.
fn thu_nho(px: Vec<u8>, w: usize, h: usize, k: usize) -> (Vec<u8>, usize, usize) {
    let b = w.max(h).div_ceil(CANH_NHO);
    if b <= 1 {
        return (px, w, h);
    }
    let (w2, h2) = (w.div_ceil(b), h.div_ceil(b));
    let mut ra = Vec::with_capacity(w2 * h2 * k);
    for y in 0..h2 {
        for x in 0..w2 {
            let (xa, xb, ya, yb) = (x * b, ((x + 1) * b).min(w), y * b, ((y + 1) * b).min(h));
            let so = (xb - xa) * (yb - ya);
            for c in 0..k {
                let tong: usize = (ya..yb).flat_map(|yy| (xa..xb).map(move |xx| (yy * w + xx) * k + c)).map(|i| px[i] as usize).sum();
                ra.push((tong / so) as u8);
            }
        }
    }
    (ra, w2, h2)
}

fn jxl_sang_jpeg(byte: &[u8], nho: bool) -> Result<Vec<u8>, String> {
    let mut anh = jxl_oxide::JxlImage::read_with_defaults(byte).map_err(|e| e.to_string())?;
    // JPEG chuyen ma khong mat du lieu -> dung lai dung JPEG goc (nhanh, khong nen lai)
    let mut goc = Vec::new();
    if !nho && anh.reconstruct_jpeg(&mut goc).is_ok() && !goc.is_empty() {
        return Ok(goc);
    }
    anh.request_color_encoding(jxl_oxide::EnumColourEncoding::srgb(jxl_oxide::RenderingIntent::Relative));
    let ve = anh.render_frame(0).map_err(|e| e.to_string())?;
    let mut luong = ve.stream_no_alpha();
    let (w, h, k) = (luong.width() as usize, luong.height() as usize, luong.channels() as usize);
    let mut px = vec![0u8; w * h * k];
    luong.write_to_buffer(&mut px);
    let (px, w, h) = if nho { thu_nho(px, w, h, k) } else { (px, w, h) };
    let loai = match k {
        1 => jpeg_encoder::ColorType::Luma,
        3 => jpeg_encoder::ColorType::Rgb,
        _ => return Err(format!("so kenh mau la: {k}")),
    };
    let (w16, h16) = (u16::try_from(w).map_err(|_| "anh qua rong")?, u16::try_from(h).map_err(|_| "anh qua cao")?);
    let mut ra = Vec::new();
    jpeg_encoder::Encoder::new(&mut ra, CHAT_LUONG_JPEG).encode(&px, w16, h16, loai).map_err(|e| e.to_string())?;
    Ok(ra)
}

#[cfg(test)]
mod thu {
    use super::{la_jxl, thu_nho, CANH_NHO};

    #[test]
    fn thu_nho_dung_co() {
        let (px, w, h) = thu_nho(vec![200; 1178 * 2560 * 3], 1178, 2560, 3);
        assert!(w.max(h) <= CANH_NHO && px.len() == w * h * 3);
        assert!(px.iter().all(|p| *p == 200));
        assert_eq!(thu_nho(vec![1; 12], 2, 2, 3).1, 2, "anh nho giu nguyen");
    }

    #[test]
    fn nhan_dang_jxl() {
        assert!(la_jxl(&[0xFF, 0x0A, 1, 2]));
        assert!(la_jxl(&[0, 0, 0, 0x0C, b'J', b'X', b'L', b' ', 0x0D]));
        assert!(!la_jxl(&[0xFF, 0xD8, 0xFF, 0xE0]), "JPEG khong phai JXL");
        assert!(!la_jxl(&[]));
    }
}
