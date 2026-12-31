//! Anh/video Zalo khong hien duoc tu may chu -> lay tu KHO CUC BO chep tu Zalo PC (modules/40-anh-cu.js goi).
//!
//!   https://otlanh.localhost/a/<ma cuoc>/<cliMsgId>?k=<ma cuoc phu>&m=<msgId>   anh (&n=1: anh thu nho)
//!   https://otlanh.localhost/v/<ma cuoc>/<cliMsgId>?k=<ma cuoc phu>              video (co Range)
//!
//! Kho = thu muc `ZaloDownloads` cua Zalo PC; moi dong file `kho-anh-cu.txt` canh exe la mot kho, tim lan luot
//! (KHONG dua file do vao repo: duong dan co ma tai khoan). Cach Zalo PC dat ten: xem `tim.rs`.
//! WebView2 (Edge) khong doc duoc JPEG XL -> doi ra JPEG (`anh.rs`). Moi yeu cau chay tren luong rieng.

mod anh;
mod lam_san;
mod tim;
mod video;

pub use tim::{co_ten_dau, them_ten};

use std::borrow::Cow;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use wry::http::{Request, Response, StatusCode};
use wry::RequestAsyncResponder;

pub const GIAO_THUC: &str = "otlanh";
/// So luong xu ly song song (giai ma JXL ton CPU; danh sach tin hien hang chuc anh cung luc).
const SO_LUONG: usize = 8;

type Viec = (Request<Vec<u8>>, RequestAsyncResponder);
type TraLoi = Response<Cow<'static, [u8]>>;

/// Dia chi da kiem: chi chu so (+ "g" dau ma nhom) -> khong the leo ra ngoai kho.
#[derive(Debug, PartialEq)]
struct DiaChi {
    video: bool,
    /// n=1: o nho (kho Anh/Video) -> tra anh thu nho
    nho: bool,
    cuoc: String,
    luc: String,
    msg: Option<String>,
    cuoc_phu: Option<String>,
}

fn hang_doi() -> &'static Sender<Viec> {
    static HANG: OnceLock<Sender<Viec>> = OnceLock::new();
    HANG.get_or_init(|| {
        std::thread::spawn(anh::don_dem);
        let (gui, nhan) = channel::<Viec>();
        let nhan: Arc<Mutex<Receiver<Viec>>> = Arc::new(Mutex::new(nhan));
        for _ in 0..SO_LUONG {
            let nhan = Arc::clone(&nhan);
            std::thread::spawn(move || loop {
                let viec = match nhan.lock() {
                    Ok(n) => n.recv(),
                    Err(_) => return,
                };
                match viec {
                    Ok((req, tra)) => tra.respond(xu_ly(&req)),
                    Err(_) => return,
                }
            });
        }
        gui
    })
}

/// Goi tu with_asynchronous_custom_protocol: day viec sang luong xu ly, khong chan luong giao dien.
pub fn nhan(req: Request<Vec<u8>>, tra: RequestAsyncResponder) {
    if let Err(e) = hang_doi().send((req, tra)) {
        let (_, tra) = e.0;
        tra.respond(loi(StatusCode::SERVICE_UNAVAILABLE));
    }
}

fn loi(ma: StatusCode) -> TraLoi {
    Response::builder()
        .status(ma)
        .header("Access-Control-Allow-Origin", "*")
        .body(Cow::Borrowed(&[][..]))
        .unwrap_or_default()
}

fn xu_ly(req: &Request<Vec<u8>>) -> TraLoi {
    let Some(dc) = doc_dia_chi(req.uri().path(), req.uri().query().unwrap_or("")) else {
        return loi(StatusCode::BAD_REQUEST);
    };
    let Some(tep) = tim::tim(&dc) else {
        return loi(StatusCode::NOT_FOUND);
    };
    if dc.video {
        let khoang = req.headers().get("Range").and_then(|v| v.to_str().ok());
        return video::tra(&tep, khoang);
    }
    anh::tra(&tep, dc.nho)
}

fn chi_so(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.bytes().all(|b| b.is_ascii_digit())
}

/// Ma cuoc: so (chat 1-1) hoac "g" + so (nhom).
fn ma_cuoc(s: &str) -> bool {
    chi_so(s.strip_prefix('g').unwrap_or(s))
}

fn tham_so<'a>(query: &'a str, ten: &str) -> Option<&'a str> {
    query.split('&').find_map(|kv| kv.strip_prefix(ten))
}

/// `/a|v/<ma cuoc>/<cliMsgId>` + `m=<msgId>` + `k=<ma cuoc phu>`.
fn doc_dia_chi(duong: &str, query: &str) -> Option<DiaChi> {
    let mut p = duong.trim_start_matches('/').split('/');
    let video = match p.next()? {
        "a" => false,
        "v" => true,
        _ => return None,
    };
    let (cuoc, luc) = (p.next()?.to_string(), p.next()?.to_string());
    if p.next().is_some() || !ma_cuoc(&cuoc) || !chi_so(&luc) {
        return None;
    }
    let msg = tham_so(query, "m=").filter(|m| chi_so(m)).map(str::to_string);
    let cuoc_phu = tham_so(query, "k=").filter(|k| ma_cuoc(k) && *k != cuoc && *k != "0").map(str::to_string);
    let nho = !video && tham_so(query, "n=") == Some("1");
    Some(DiaChi { video, nho, cuoc, luc, msg, cuoc_phu })
}

#[cfg(test)]
mod thu {
    use super::doc_dia_chi;

    #[test]
    fn nhan_dia_chi_dung() {
        let d = doc_dia_chi("/a/g1515/1795/", "").is_none();
        assert!(d, "thua dau / cuoi = sai");
        let d = doc_dia_chi("/a/g1515/1795", "k=806&m=850").expect("hop le");
        assert!(!d.video);
        assert_eq!((d.cuoc.as_str(), d.luc.as_str()), ("g1515", "1795"));
        assert_eq!((d.msg.as_deref(), d.cuoc_phu.as_deref()), (Some("850"), Some("806")));
        let v = doc_dia_chi("/v/123/456", "k=0").expect("video");
        assert!(v.video && v.cuoc_phu.is_none(), "k=0 la minh gui -> bo");
    }

    #[test]
    fn chan_leo_thu_muc() {
        for x in ["/a/../1", "/a/..%2F/1", "/a/g/1", "/a/gg1/1", "/a/1/abc", "/x/1/1", "/a/1", "/a/1/2/3"] {
            assert!(doc_dia_chi(x, "").is_none(), "{x} phai bi tu choi");
        }
        let d = doc_dia_chi("/a/1/2", "k=..\\x&m=1a").expect("tham so sai bi bo qua");
        assert!(d.cuoc_phu.is_none() && d.msg.is_none());
    }
}
