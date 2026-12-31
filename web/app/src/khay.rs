//! Icon khay + so tin chua doc (vong do nhu Zalo PC) tren icon khay va nut thanh tac vu.

use std::path::Path;
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, Window};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON, SYSTEM_METRICS_INDEX};

const MAU_DO: [u8; 3] = [0xdb, 0x34, 0x2e];

/// Chu so 3x5 (moi hang 3 bit, bit cao = cot trai) cho 0-9 va '+'.
const CHU_SO: [[u8; 5]; 11] = [
    [7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 7, 1, 7], [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 1, 1, 1], [7, 5, 7, 5, 7], [7, 5, 7, 1, 7],
    [0, 2, 7, 2, 0],
];

/// Co icon he thong (da tinh DPI man hinh chinh), toi thieu 16.
pub fn co_icon(loai: SYSTEM_METRICS_INDEX) -> u32 {
    (unsafe { GetSystemMetrics(loai) }).max(16) as u32
}

/// Ve dau so chua doc cao s, RGBA: 1-9, tren 9 = "9+". 0 = khong ve.
/// Tra (pixel, be ngang): 1 chu = tron s x s; "9+" = vien bo goc, gian ngang cho du chu (icon 16 px khong cat).
fn ve_so(n: u32, s: u32) -> Option<(Vec<u8>, u32)> {
    if n == 0 {
        return None;
    }
    let chu: Vec<usize> = if n > 9 { vec![9, 10] } else { vec![n as usize] };
    let k = (s * 5 / 8 / 5).max(2); // co diem chu: chu cao ~5/8 icon
    let rong = chu.len() as u32 * 3 * k + (chu.len() as u32 - 1) * k;
    let wd = if chu.len() > 1 { s.max(rong + 2) } else { s };
    let mut px = vec![0u8; (wd * s * 4) as usize];
    ve_nen(&mut px, wd, s, chu.len() > 1);
    let (x0, y0) = (wd.saturating_sub(rong).div_ceil(2), s.saturating_sub(5 * k).div_ceil(2));
    for (j, &c) in chu.iter().enumerate() {
        ve_chu(&mut px, (wd, s), (x0 + j as u32 * 4 * k, y0), k, c);
    }
    Some((px, wd))
}

/// Nen do bo tron (khu rang cua: lay mau 4x4 diem trong moi pixel).
fn ve_nen(px: &mut [u8], wd: u32, s: u32, dai: bool) {
    let (wf, sf) = (wd as f32, s as f32);
    let r = if dai { sf / 4.0 } else { sf / 2.0 };
    for y in 0..s {
        for x in 0..wd {
            let mut phu = 0u32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let (fx, fy) = (x as f32 + (sx as f32 + 0.5) / 4.0, y as f32 + (sy as f32 + 0.5) / 4.0);
                    let dx = (r - fx).max(fx - (wf - r)).max(0.0);
                    let dy = (r - fy).max(fy - (sf - r)).max(0.0);
                    if dx * dx + dy * dy <= r * r {
                        phu += 1;
                    }
                }
            }
            let i = ((y * wd + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&[MAU_DO[0], MAU_DO[1], MAU_DO[2], (phu * 255 / 16) as u8]);
        }
    }
}

/// Chu so trang co diem k tai (xc, y0).
fn ve_chu(px: &mut [u8], (wd, s): (u32, u32), (xc, y0): (u32, u32), k: u32, c: usize) {
    for (hang, bits) in CHU_SO[c].iter().enumerate() {
        for cot in 0..3u32 {
            if bits & (4 >> cot) == 0 {
                continue;
            }
            for yy in 0..k {
                for xx in 0..k {
                    let (x, y) = (xc + cot * k + xx, y0 + hang as u32 * k + yy);
                    if x < wd && y < s {
                        let i = ((y * wd + x) * 4) as usize;
                        px[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
                    }
                }
            }
        }
    }
}

/// Icon dau so cho nut thanh tac vu (overlay goc duoi-phai do Windows dat). Overlay phai vuong -> dat giua.
fn icon_chua_doc(n: u32, s: u32) -> Option<Icon> {
    let (dau, wd) = ve_so(n, s)?;
    let c = wd.max(s);
    let mut px = vec![0u8; (c * c * 4) as usize];
    let y0 = (c - s) / 2;
    for y in 0..s {
        let (a, b) = (((y + y0) * c * 4) as usize, (y * wd * 4) as usize);
        px[a..a + (wd * 4) as usize].copy_from_slice(&dau[b..b + (wd * 4) as usize]);
    }
    Icon::from_rgba(px, c, c).ok()
}

/// Anh goc icon khay (assets/zalo.png 256 px) thu ve s x s, trung binh theo vung (alpha nhan truoc -> mep khong vien den).
pub fn anh_khay(png: &Path, s: u32) -> Option<Vec<u8>> {
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(png).ok()?));
    let mut rd = dec.read_info().ok()?;
    let mut buf = vec![0u8; rd.output_buffer_size()?];
    let info = rd.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    let (w, h) = (info.width, info.height);
    let mut px = vec![0u8; (s * s * 4) as usize];
    for y in 0..s {
        for x in 0..s {
            let (xa, xb) = (x * w / s, ((x + 1) * w / s).max(x * w / s + 1));
            let (ya, yb) = (y * h / s, ((y + 1) * h / s).max(y * h / s + 1));
            let (mut r, mut g, mut b, mut a, mut dem) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for sy in ya..yb {
                for sx in xa..xb {
                    let i = ((sy * w + sx) * 4) as usize;
                    let al = buf[i + 3] as u64;
                    r += buf[i] as u64 * al;
                    g += buf[i + 1] as u64 * al;
                    b += buf[i + 2] as u64 * al;
                    a += al;
                    dem += 1;
                }
            }
            let i = ((y * s + x) * 4) as usize;
            if let (Some(rr), Some(gg), Some(bb)) = (r.checked_div(a), g.checked_div(a), b.checked_div(a)) {
                px[i..i + 4].copy_from_slice(&[rr as u8, gg as u8, bb as u8, (a / dem) as u8]);
            }
        }
    }
    Some(px)
}

/// Icon khay co dau so o goc tren-phai (nhu Zalo PC). n = 0 -> icon goc.
fn icon_khay(goc: &[u8], s: u32, n: u32) -> Option<tray_icon::Icon> {
    let mut px = goc.to_vec();
    let b = (s * 7 / 10).max(12).min(s);
    if let Some((dau, rw)) = ve_so(n, b) {
        let wd = rw.min(s);
        let x0 = s - wd;
        for y in 0..b {
            for x in 0..wd {
                let j = ((y * rw + x) * 4) as usize;
                let a = dau[j + 3] as u32;
                if a == 0 {
                    continue;
                }
                let i = ((y * s + x0 + x) * 4) as usize;
                for c in 0..3 {
                    px[i + c] = ((dau[j + c] as u32 * a + px[i + c] as u32 * (255 - a)) / 255) as u8;
                }
                px[i + 3] = (a + px[i + 3] as u32 * (255 - a) / 255) as u8;
            }
        }
    }
    tray_icon::Icon::from_rgba(px, s, s).ok()
}

/// Dat so chua doc len nut thanh tac vu + icon khay + chu goi y. Cua so an (khay) khong co nut thanh tac vu
/// -> goi lai moi lan hien cua so.
pub fn dat_so_chua_doc(cs: &Window, khay: Option<&tray_icon::TrayIcon>, goc_khay: Option<&(Vec<u8>, u32)>, n: u32) {
    cs.set_overlay_icon(icon_chua_doc(n, co_icon(SM_CXSMICON)).as_ref());
    let Some(k) = khay else { return };
    let goi_y = if n > 0 { format!("{} — {n} tin chưa đọc", crate::TEN) } else { crate::TEN.to_string() };
    let _ = k.set_tooltip(Some(goi_y));
    if let Some((goc, s)) = goc_khay {
        if let Some(i) = icon_khay(goc, *s, n) {
            let _ = k.set_icon(Some(i));
        }
    }
}

#[cfg(test)]
mod thu {
    use super::ve_so;

    #[test]
    fn dau_so() {
        assert!(ve_so(0, 16).is_none());
        let (px, wd) = ve_so(5, 16).expect("ve 5");
        assert_eq!((wd, px.len()), (16, 16 * 16 * 4));
        let (_, wd2) = ve_so(12, 16).expect("ve 9+");
        assert!(wd2 >= 16, "9+ gian ngang, khong cat");
    }
}
