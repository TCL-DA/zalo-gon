//! Tu luu file/anh/video ve kho cua may. Kho cung cach dat ten voi Zalo PC de kho_cu (tim.rs, giao thuc otlanh) doc duoc:
//!   file\<khoa>\<ten goc>                                    file
//!   resource\<cuoc>\picture\<cli>_<nguoi gui>_<cuoc>_otl.jxl  anh
//!   resource\<cuoc>\video\<cli>_<nguoi gui>_<cuoc>            video
//! Tai bang curl.exe cua Windows. Trang gui lai ca 15 ngay moi lan mo app -> da co thi bo qua, tai hut thi thu lai.

use std::collections::{HashSet, VecDeque};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Condvar, Mutex, OnceLock};
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

pub const DUOI_TAM: &str = ".tai";
const SO_LUONG: usize = 4;
/// O dia con it hon chung nay thi NGUNG tu luu (ghi nhat ky), khong lam day o.
const CON_TRONG_IT_NHAT: u64 = 20 * 1024 * 1024 * 1024;
const FILE_TO_NHAT: u64 = 2 * 1024 * 1024 * 1024;
const TEN_DAI_NHAT: usize = 120;
/// May chu media cua Zalo; link khac -> khong tai.
const MAY_CHU: [&str; 4] = [".zdn.vn", ".zadn.vn", ".dlfl.vn", ".dlmd.me"];
/// curl -f: may chu tra loi 4xx/5xx
const LOI_HET_HAN: &str = "curl ma 22";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x4000;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Loai {
    File,
    Anh,
    Video,
}

#[derive(Debug, Clone, PartialEq)]
struct Viec {
    loai: Loai,
    cuoc: String,
    cli: String,
    tu: String,
    khoa: String,
    ten: String,
    /// Link uu tien truoc (anh HD), hong thi link sau
    link: Vec<String>,
}

fn so(s: &str) -> bool {
    !s.is_empty() && s.len() <= 24 && s.bytes().all(|b| b.is_ascii_digit())
}

fn link_zalo(u: &str) -> bool {
    let Some(sau) = u.strip_prefix("https://") else { return false };
    let may = sau.split(['/', '?', '#']).next().unwrap_or("");
    MAY_CHU.iter().any(|d| may.ends_with(d)) && !may.contains('@') && !u.contains(|c: char| c.is_whitespace() || c.is_control() || c == '"')
}

/// Ten tep hop le tren Windows, giu duoi.
fn ten_sach(ten: &str) -> String {
    let t: String = ten.chars().map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { '_' } else { c }).collect();
    let t = t.trim().trim_end_matches(['.', ' ']);
    let (than, duoi) = match t.rsplit_once('.') {
        Some((a, d)) if !a.is_empty() && d.len() <= 8 => (a, format!(".{d}")),
        _ => (t, String::new()),
    };
    let than: String = than.chars().take(TEN_DAI_NHAT).collect();
    let goc = than.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let cam = matches!(goc.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (goc.len() == 4 && (goc.starts_with("COM") || goc.starts_with("LPT")) && goc.as_bytes()[3].is_ascii_digit());
    match (than.is_empty(), cam) {
        (true, _) => format!("tep{duoi}"),
        (_, true) => format!("_{than}{duoi}"),
        _ => format!("{than}{duoi}"),
    }
}

impl Viec {
    /// Mot dong: loai(f|a|v) TAB cuoc TAB cliMsgId TAB nguoi gui TAB md5 TAB co TAB ten TAB link [TAB link du phong]
    fn doc(dong: &str) -> Option<Viec> {
        let p: Vec<&str> = dong.split('\t').collect();
        let [loai, cuoc, cli, tu, md5, co, ten, link @ ..] = p.as_slice() else { return None };
        let loai = match *loai {
            "f" => Loai::File,
            "a" => Loai::Anh,
            "v" => Loai::Video,
            _ => return None,
        };
        let link: Vec<String> = link.iter().filter(|u| link_zalo(u)).map(|u| u.to_string()).collect();
        let hop_le = so(cuoc.strip_prefix('g').unwrap_or(cuoc)) && so(cli) && so(tu) && !link.is_empty();
        if !hop_le || co.parse::<u64>().unwrap_or(0) > FILE_TO_NHAT {
            return None;
        }
        let khoa = if md5.len() == 32 && super::khoa_hop_le(md5) { md5.to_string() } else { format!("tin{cli}") };
        Some(Viec { loai, cuoc: cuoc.to_string(), cli: cli.to_string(), tu: tu.to_string(), khoa, ten: ten_sach(ten), link })
    }

    /// Dinh danh de khong tai trung.
    fn ma(&self) -> String {
        match self.loai {
            Loai::File => self.khoa.clone(),
            _ => format!("{}/{}", self.cuoc, self.cli),
        }
    }

    fn thu_muc(&self, kho: &Path) -> PathBuf {
        let cuoc = kho.join("resource").join(&self.cuoc);
        match self.loai {
            Loai::File => kho.join("file").join(&self.khoa),
            Loai::Anh => cuoc.join("picture"),
            Loai::Video => cuoc.join("video"),
        }
    }

    fn da_co(&self, kho: &Path) -> bool {
        match self.loai {
            Loai::File => super::tim::trong_kho(kho, &self.khoa).is_some(),
            _ => crate::kho_cu::co_ten_dau(&self.thu_muc(kho), &format!("{}_", self.cli)),
        }
    }
}

struct Cho {
    viec: VecDeque<Viec>,
    /// Dang cho / dang tai / da xong trong phien
    da_nhan: HashSet<String>,
    dang_tai: usize,
    xong: usize,
    byte: u64,
    hut: usize,
}

struct Hang {
    kho: PathBuf,
    cho: Mutex<Cho>,
    co_viec: Condvar,
}

fn hang(kho: &Path) -> &'static Hang {
    static HANG: OnceLock<Hang> = OnceLock::new();
    HANG.get_or_init(|| {
        for _ in 0..SO_LUONG {
            let kho = kho.to_path_buf();
            std::thread::spawn(move || lam(&kho));
        }
        let cho = Cho { viec: VecDeque::new(), da_nhan: HashSet::new(), dang_tai: 0, xong: 0, byte: 0, hut: 0 };
        Hang { kho: kho.to_path_buf(), cho: Mutex::new(cho), co_viec: Condvar::new() }
    })
}

/// Goi tu luong giao dien: chi doc dong va xep hang (kiem "da co" lam o luong tai).
pub fn them(kho: &Path, ds: &str) {
    let h = hang(kho);
    if let Ok(mut cho) = h.cho.lock() {
        for v in ds.lines().filter_map(Viec::doc) {
            if cho.da_nhan.insert(v.ma()) {
                cho.viec.push_back(v);
            }
        }
    }
    h.co_viec.notify_all();
}

fn lam(kho: &Path) {
    let h = hang(kho);
    loop {
        let Ok(cho) = h.cho.lock() else { return };
        let Ok(mut cho) = h.co_viec.wait_while(cho, |c| c.viec.is_empty()) else { return };
        let Some(v) = cho.viec.pop_front() else { continue };
        cho.dang_tai += 1;
        drop(cho);
        let kq = if v.da_co(&h.kho) { Ok(0) } else { tai(&h.kho, &v) };
        let Ok(mut cho) = h.cho.lock() else { return };
        cho.dang_tai -= 1;
        match kq {
            Ok(0) => {}
            Ok(n) => {
                cho.xong += 1;
                cho.byte += n;
            }
            Err(e) => {
                cho.hut += 1;
                cho.da_nhan.remove(&v.ma()); // trang gui lai (moi 6 gio / mo lai app) thi thu lai
                // anh/video het han (curl 22 = may chu tra 4xx) rat nhieu -> chi dem; loi khac phai thay duoc
                if v.loai == Loai::File || e != LOI_HET_HAN {
                    crate::chung::ghi_log(&format!("kho-tep: chua luu duoc {:?} {}: {e}", v.loai, v.khoa));
                }
            }
        }
        if cho.viec.is_empty() && cho.dang_tai == 0 && cho.xong + cho.hut > 0 {
            crate::chung::ghi_log(&format!("kho-tep: da luu {} tep ({} MB), hut {}", cho.xong, cho.byte / 1_000_000, cho.hut));
            (cho.xong, cho.byte, cho.hut) = (0, 0, 0);
        }
    }
}

fn con_trong(d: &Path) -> u64 {
    let mut n = 0u64;
    let duong = crate::chung::w(&d.to_string_lossy());
    let ok = unsafe { GetDiskFreeSpaceExW(duong.as_ptr(), &mut n, std::ptr::null_mut(), std::ptr::null_mut()) };
    if ok == 0 { 0 } else { n }
}

/// Duoi anh theo noi dung; None = khong phai anh (vd trang bao loi).
fn duoi_anh(dau: &[u8]) -> Option<&'static str> {
    match dau {
        [0xFF, 0x0A, ..] | [0, 0, 0, 0x0C, b'J', b'X', b'L', b' ', ..] => Some("jxl"),
        [0xFF, 0xD8, ..] => Some("jpg"),
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        _ => None,
    }
}

fn doc_dau(tep: &Path) -> Vec<u8> {
    use std::io::Read;
    let mut b = Vec::new();
    let _ = std::fs::File::open(tep).and_then(|f| f.take(16).read_to_end(&mut b));
    b
}

fn curl(link: &str, dich: &Path) -> Result<(), String> {
    let exe = std::env::var("SystemRoot").map(PathBuf::from).unwrap_or_else(|_| "C:\\Windows".into()).join("System32").join("curl.exe");
    let ra = Command::new(exe)
        .args(["-q", "-sS", "-f", "-L", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15"])
        .args(["--speed-limit", "1000", "--speed-time", "60", "--retry", "2", "-A", "Mozilla/5.0", "-o"])
        .arg(dich)
        .arg(link)
        .creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS)
        .output()
        .map_err(|e| format!("khong chay duoc curl: {e}"))?;
    // KHONG ghi link vao nhat ky: ai co link la tai duoc file
    if ra.status.success() { Ok(()) } else { Err(format!("curl ma {}", ra.status.code().unwrap_or(-1))) }
}

/// Tai ve ban tam roi moi doi ten -> trong kho khong bao gio co tep dang do. Tra so byte.
fn tai(kho: &Path, v: &Viec) -> Result<u64, String> {
    let thu_muc = v.thu_muc(kho);
    std::fs::create_dir_all(&thu_muc).map_err(|e| format!("khong tao duoc thu muc: {e}"))?;
    if con_trong(&thu_muc) < CON_TRONG_IT_NHAT {
        return Err("o dia sap day, ngung tu luu".into());
    }
    let tam = thu_muc.join(format!("{}{DUOI_TAM}", v.cli));
    let mut kq = Err("khong co link".to_string());
    for l in &v.link {
        kq = curl(l, &tam);
        if kq.is_ok() {
            break;
        }
    }
    let xong = kq.and_then(|()| dat_ten(v, &thu_muc, &tam));
    if xong.is_err() {
        let _ = std::fs::remove_file(&tam);
        let _ = std::fs::remove_dir(&thu_muc); // chi xoa duoc khi rong
    }
    xong
}

fn dat_ten(v: &Viec, thu_muc: &Path, tam: &Path) -> Result<u64, String> {
    let co = std::fs::metadata(tam).map_err(|e| e.to_string())?.len();
    let dau = doc_dau(tam);
    let goc = format!("{}_{}_{}", v.cli, v.tu, v.cuoc);
    let ten = match v.loai {
        Loai::File if dau.starts_with(b"PK\x03\x04") && !v.ten.contains('.') => format!("{}.zip", v.ten), // thu muc gui qua Zalo
        Loai::File => v.ten.clone(),
        Loai::Anh => format!("{goc}_otl.{}", duoi_anh(&dau).ok_or("noi dung khong phai anh")?),
        Loai::Video if dau.get(4..8) == Some(b"ftyp") => goc,
        Loai::Video => return Err("noi dung khong phai video MP4".into()),
    };
    std::fs::rename(tam, thu_muc.join(&ten)).map_err(|e| format!("khong doi ten duoc: {e}"))?;
    if v.loai != Loai::File {
        crate::kho_cu::them_ten(thu_muc, &ten);
    }
    Ok(co.max(1))
}

#[cfg(test)]
mod thu {
    use super::*;

    const MD5: &str = "7a0c5254346ba03af089d251fcd58ec2";

    #[test]
    fn doc_dong_hop_le() {
        let v = Viec::doc(&format!("f\tg123\t456\t0\t{MD5}\t100\tbao gia.pdf\thttps://file-stal-5.dlfl.vn/no/a")).expect("hop le");
        assert_eq!((v.loai, v.khoa.as_str(), v.ten.as_str()), (Loai::File, MD5, "bao gia.pdf"));
        let a = Viec::doc("a\t123\t456\t789\t\t0\t\thttps://photo-stal-1.zdn.vn/a.jxl\thttps://evil.com/a").expect("anh");
        assert_eq!((a.khoa.as_str(), a.link.len()), ("tin456", 1), "bo link la");
    }

    #[test]
    fn tu_choi_dong_xau() {
        let l = "https://a.zdn.vn/x";
        for x in [
            format!("f\t..\\x\t4\t0\t{MD5}\t1\ta\t{l}"),
            format!("f\t1\t4\t../0\t{MD5}\t1\ta\t{l}"),
            format!("x\t1\t4\t0\t{MD5}\t1\ta\t{l}"),
            format!("f\t1\t4\t0\t{MD5}\t9999999999999\ta\t{l}"),
            format!("f\t1\t4\t0\t{MD5}\t1\ta\thttp://a.zdn.vn/x"),
            format!("f\t1\t4\t0\t{MD5}\t1\ta\thttps://evil.com/.zdn.vn"),
            format!("f\t1\t4\t0\t{MD5}\t1\ta\thttps://evilzdn.vn/x"),
            format!("f\t1\t4\t0\t{MD5}\t1\ta"),
        ] {
            assert!(Viec::doc(&x).is_none(), "{x} phai bi tu choi");
        }
    }

    #[test]
    fn nhan_dang_anh() {
        assert_eq!(duoi_anh(b"RIFF\x50\x40\x00\x00WEBPVP8 "), Some("webp"));
        assert_eq!(duoi_anh(b"RIFF\x50\x40\x00\x00WAVEfmt "), None);
        assert_eq!(duoi_anh(&[0xFF, 0x0A, 0xDA, 0x1D]), Some("jxl"));
        assert_eq!(duoi_anh(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(duoi_anh(b"<html>"), None);
        assert_eq!(duoi_anh(b""), None);
    }

    #[test]
    fn ten_tep_sach() {
        assert_eq!(ten_sach("Báo giá: A/B?.pdf"), "Báo giá_ A_B_.pdf");
        assert_eq!(ten_sach("..\\..\\x.pdf"), ".._.._x.pdf");
        assert_eq!(ten_sach("CON.pdf"), "_CON.pdf");
        assert_eq!(ten_sach(""), "tep");
        assert!(ten_sach(&format!("{}.pdf", "ệ".repeat(400))).ends_with("ệ.pdf"));
    }
}
