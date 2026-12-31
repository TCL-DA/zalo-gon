//! Tra video MP4 theo "Range: bytes=a-b" (the <video> tua toi lui can 206), moi lan toi da MOI_LAN byte.

use super::{loi, TraLoi};
use std::borrow::Cow;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use wry::http::{Response, StatusCode};

const MOI_LAN: u64 = 4 * 1024 * 1024;

/// Khoang byte [dau, cuoi] (gom ca hai dau) cho tep `tong` byte. Khong co / sai Range -> doan dau tien.
fn khoang(range: Option<&str>, tong: u64) -> (u64, u64) {
    let cuoi_tep = tong - 1;
    range
        .and_then(|k| k.strip_prefix("bytes="))
        .and_then(|k| k.split_once('-'))
        .map(|(a, b)| {
            let a = a.trim().parse::<u64>().unwrap_or(0).min(cuoi_tep);
            let b = b.trim().parse::<u64>().unwrap_or(cuoi_tep).min(cuoi_tep).min(a + MOI_LAN - 1);
            (a, b.max(a))
        })
        .unwrap_or((0, (MOI_LAN - 1).min(cuoi_tep)))
}

pub fn tra(tep: &Path, range: Option<&str>) -> TraLoi {
    let Ok(mut f) = std::fs::File::open(tep) else {
        return loi(StatusCode::NOT_FOUND);
    };
    let tong = f.metadata().map(|m| m.len()).unwrap_or(0);
    if tong == 0 {
        return loi(StatusCode::NOT_FOUND);
    }
    let (dau, cuoi) = khoang(range, tong);
    let mut buf = vec![0u8; (cuoi - dau + 1) as usize];
    if f.seek(SeekFrom::Start(dau)).and_then(|_| f.read_exact(&mut buf)).is_err() {
        return loi(StatusCode::INTERNAL_SERVER_ERROR);
    }
    Response::builder()
        .status(StatusCode::PARTIAL_CONTENT)
        .header("Content-Type", "video/mp4")
        .header("Accept-Ranges", "bytes")
        .header("Content-Range", format!("bytes {dau}-{cuoi}/{tong}"))
        .header("Access-Control-Allow-Origin", "*")
        .body(Cow::Owned(buf))
        .unwrap_or_else(|_| loi(StatusCode::INTERNAL_SERVER_ERROR))
}

#[cfg(test)]
mod thu {
    use super::{khoang, MOI_LAN};

    #[test]
    fn doc_khoang() {
        assert_eq!(khoang(None, 100), (0, 99));
        assert_eq!(khoang(Some("bytes=10-19"), 100), (10, 19));
        assert_eq!(khoang(Some("bytes=50-"), 100), (50, 99));
        assert_eq!(khoang(Some("bytes=500-600"), 100), (99, 99), "qua cuoi tep -> kep lai");
        assert_eq!(khoang(Some("bytes=0-"), 10 * MOI_LAN), (0, MOI_LAN - 1), "moi lan toi da MOI_LAN");
        assert_eq!(khoang(Some("rac"), 100), (0, 99));
    }
}
