//! KHO RIENG CUA MAY: may chu Zalo xoa file/anh/video sau ~14 ngay (do 21/12/2026: < 14 ngay song 100 %, > 20 ngay 404),
//! Zalo Web chi giu link -> "File khong ton tai". Hai viec (modules/60-kho-tep.js goi):
//!   1. luu.rs  file/anh/video vua toi -> tai ve kho cua may ngay, truoc khi may chu xoa
//!   2. tim.rs  file da mat tren may chu -> tim ban trung MD5 (kho nay + cac thu muc trong cau hinh), mo.rs mo len
//!
//! Trang -> app:  window.ipc "otl-luu:<dong>\n<dong>..."       (dang dong: xem luu::Viec::doc)
//!                window.ipc "otl-mo-tep:<khoa>/<co>"          mo file
//!                window.ipc "otl-mo-thu-muc:<khoa>/<co>"      hien file trong Explorer
//! App -> trang:  https://otlanh.localhost/t/<khoa>/<co>       co tren may = anh 1x1, khong co = 404
//!                (CSP cua Zalo chan fetch, chi cho <img>)
//! <khoa> = MD5 trong tin nhan (32 ky tu hex); tin khong co MD5 = "tin<cliMsgId>".
//!
//! Cau hinh `kho-tu-luu.txt` canh exe (KHONG dua vao repo): "luu <thu muc>" mot dong, "tim <thu muc>" nhieu dong.

mod luu;
mod mo;
mod tim;

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};
use std::sync::OnceLock;
use wry::http::{Request, Response, StatusCode};
use wry::RequestAsyncResponder;

const LUU: &str = "otl-luu:";
const MO: &str = "otl-mo-tep:";
const MO_THU_MUC: &str = "otl-mo-thu-muc:";
/// GIF 1x1: chi de <img> bao onload = "co tren may"
const DIEM_ANH: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;";

struct CauHinh {
    luu: Option<PathBuf>,
    tim: Vec<PathBuf>,
}

fn doc_cau_hinh(chu: &str) -> CauHinh {
    let dong = |dau: &'static str| {
        chu.lines().map(str::trim).filter_map(move |l| l.strip_prefix(dau)).map(|l| PathBuf::from(l.trim()))
    };
    CauHinh { luu: dong("luu ").next(), tim: dong("tim ").collect() }
}

fn cau_hinh() -> &'static CauHinh {
    static CH: OnceLock<CauHinh> = OnceLock::new();
    CH.get_or_init(|| {
        let tep = crate::chung::thu_muc_exe().join("kho-tu-luu.txt");
        let ch = doc_cau_hinh(&std::fs::read_to_string(tep).unwrap_or_default());
        if ch.luu.is_none() {
            crate::chung::ghi_log("kho-tep: kho-tu-luu.txt khong co dong 'luu <thu muc>' -> KHONG tu luu file moi");
        }
        ch
    })
}

/// Khoa file: MD5 (chu thuong) hoac "tin" + so -> khong the leo ra ngoai kho.
fn khoa_hop_le(k: &str) -> bool {
    let md5 = k.len() == 32 && k.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let tin = k.strip_prefix("tin").is_some_and(|s| !s.is_empty() && s.len() <= 24 && s.bytes().all(|b| b.is_ascii_digit()));
    md5 || tin
}

/// "<khoa>/<co>" -> (khoa, so byte)
fn doc_khoa(s: &str) -> Option<(String, u64)> {
    let (k, co) = s.trim().split_once('/')?;
    (khoa_hop_le(k)).then_some(())?;
    Some((k.to_string(), co.parse().ok()?))
}

/// Tin tu window.ipc. Tra false neu khong phai viec cua kho nay.
pub fn nhan_ipc(tin: &str) -> bool {
    if let Some(ds) = tin.strip_prefix(LUU) {
        if let Some(kho) = &cau_hinh().luu {
            luu::them(kho, ds);
        }
        return true;
    }
    let (chi_hien, dich) = match (tin.strip_prefix(MO), tin.strip_prefix(MO_THU_MUC)) {
        (Some(d), _) => (false, d),
        (_, Some(d)) => (true, d),
        _ => return false,
    };
    if let Some((khoa, co)) = doc_khoa(dich) {
        // tim co the phai quet thu muc -> khong chan luong giao dien
        std::thread::spawn(move || match tim::tim(cau_hinh(), &khoa, co) {
            Some(tep) => mo::mo(&tep, chi_hien),
            None => crate::chung::ghi_log(&format!("kho-tep: khong con tren may: {khoa}")),
        });
    }
    true
}

/// Duong dan cua yeu cau hoi file (giao thuc otlanh dung chung voi kho_cu)?
pub fn la_cua_minh(duong: &str) -> bool {
    duong.starts_with("/t/")
}

type Viec = (Request<Vec<u8>>, RequestAsyncResponder);

/// Hoi file co tren may khong. Luong RIENG: quet thu muc mat vai giay, khong duoc chan luong tra anh.
pub fn nhan(req: Request<Vec<u8>>, tra: RequestAsyncResponder) {
    static HANG: OnceLock<Sender<Viec>> = OnceLock::new();
    let hang = HANG.get_or_init(|| {
        let (gui, nhan) = channel::<Viec>();
        std::thread::spawn(move || {
            for (req, tra) in nhan {
                let co = req.uri().path().strip_prefix("/t/").and_then(doc_khoa);
                let thay = co.is_some_and(|(khoa, co)| tim::tim(cau_hinh(), &khoa, co).is_some());
                tra.respond(tra_loi(thay));
            }
        });
        gui
    });
    if let Err(e) = hang.send((req, tra)) {
        let (_, tra) = e.0;
        tra.respond(tra_loi(false));
    }
}

fn tra_loi(co: bool) -> Response<Cow<'static, [u8]>> {
    let (ma, than) = if co { (StatusCode::OK, DIEM_ANH) } else { (StatusCode::NOT_FOUND, &[][..]) };
    Response::builder()
        .status(ma)
        .header("Content-Type", "image/gif")
        .header("Cache-Control", "no-store")
        .body(Cow::Borrowed(than))
        .unwrap_or_default()
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn doc_khoa_an_toan() {
        let md5 = "7a0c5254346ba03af089d251fcd58ec2";
        assert_eq!(doc_khoa(&format!("{md5}/259348")), Some((md5.into(), 259348)));
        assert_eq!(doc_khoa("tin1795858332473/12"), Some(("tin1795858332473".into(), 12)));
        for x in ["../x/1", "tin/1", "tin..\\1/1", "7A0C/1", "7a0c5254346ba03af089d251fcd58ec2/x", "7a0c5254346ba03af089d251fcd58ec2"] {
            assert!(doc_khoa(x).is_none(), "{x} phai bi tu choi");
        }
    }

    #[test]
    fn doc_cau_hinh_nhieu_dong() {
        let ch = doc_cau_hinh("# ghi chu\nluu E:\\Kho A\r\ntim F:\\B\ntim  C:\\C D \n\nrac");
        assert_eq!(ch.luu, Some(PathBuf::from("E:\\Kho A")));
        assert_eq!(ch.tim, vec![PathBuf::from("F:\\B"), PathBuf::from("C:\\C D")]);
    }
}
