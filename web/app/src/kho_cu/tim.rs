//! Tim tep trong kho Zalo PC. Zalo PC dat ten:
//!   resource\<cuoc>\picture\<cliMsgId>_<nguoi gui>_<cuoc>_<md5>.jxl|.jpg   anh goc
//!   resource\<cuoc>\Cache\<cliMsgId>_<nguoi gui>_<cuoc>_o|h|n|t            ban doi co (JPEG khong duoi)
//!   resource\<cuoc>\video\<cliMsgId>_<nguoi gui>_<cuoc>                    video MP4 khong duoi
//!   picture\<so>\z<msgId>_<md5>.*  (kho cu; nhom: picture\<so>_group)
//! Ma cuoc nhom co "g" dau (g1515...), thu muc resource cung ten do.

use super::DiaChi;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// Cac kho theo thu tu trong kho-anh-cu.txt (dong rong / bat dau # bo qua; thu muc khong ton tai ghi log, bo qua).
fn kho() -> &'static [PathBuf] {
    static KHO: OnceLock<Vec<PathBuf>> = OnceLock::new();
    KHO.get_or_init(|| {
        let cfg = crate::chung::thu_muc_exe().join("kho-anh-cu.txt");
        std::fs::read_to_string(&cfg)
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(PathBuf::from)
            .filter(|p| {
                let co = p.is_dir();
                if !co {
                    crate::chung::ghi_log(&format!("kho-cu: kho khong ton tai: {}", p.display()));
                }
                co
            })
            .collect()
    })
}

type Dem = HashMap<PathBuf, Arc<Vec<String>>>;

fn bo_dem() -> &'static Mutex<Dem> {
    static DEM: OnceLock<Mutex<Dem>> = OnceLock::new();
    DEM.get_or_init(Mutex::default)
}

/// Ten tep trong thu muc, doc MOT lan roi nho (thu muc co toi vai nghin tep, doc lai moi anh lam cham).
/// Thu muc khong co -> danh sach rong (cung nho). Tep app tu luu them (kho_tep/luu.rs) bao qua `them_ten`.
fn ten_trong(thu_muc: &Path) -> Arc<Vec<String>> {
    let dem = bo_dem();
    if let Some(ds) = dem.lock().ok().and_then(|m| m.get(thu_muc).cloned()) {
        return ds;
    }
    let mut ds: Vec<String> = std::fs::read_dir(thu_muc)
        .map(|rd| rd.filter_map(Result::ok).filter_map(|e| e.file_name().into_string().ok()).collect())
        .unwrap_or_default();
    ds.sort_unstable(); // theo thoi diem gui (lam_san.rs can thu tu nay)
    let ds = Arc::new(ds);
    if let Ok(mut m) = dem.lock() {
        m.insert(thu_muc.to_path_buf(), Arc::clone(&ds));
    }
    ds
}

/// Da co tep ten bat dau bang `dau` chua?
pub fn co_ten_dau(thu_muc: &Path, dau: &str) -> bool {
    ten_trong(thu_muc).iter().any(|n| n.starts_with(dau) && !n.ends_with(".tai"))
}

/// Vua ghi them tep `ten` vao thu muc -> cap nhat bo dem (giu thu tu).
pub fn them_ten(thu_muc: &Path, ten: &str) {
    ten_trong(thu_muc); // chac chan da co trong bo dem (ban moi doc da gom tep nay thi thoi)
    let Ok(mut m) = bo_dem().lock() else { return };
    let Some(ds) = m.get_mut(thu_muc) else { return };
    if let Err(i) = ds.binary_search_by(|n| n.as_str().cmp(ten)) {
        Arc::make_mut(ds).insert(i, ten.to_string());
    }
}

fn la_anh(ten: &str) -> bool {
    let duoi = ten.rsplit_once('.').map(|(_, d)| d.to_ascii_lowercase());
    matches!(duoi.as_deref(), Some("jxl" | "jpg" | "jpeg" | "png" | "webp" | "gif"))
}

fn tim_anh_co_duoi(thu_muc: &Path, dau: &str, nho: bool) -> Option<PathBuf> {
    let ds = ten_trong(thu_muc);
    let ten = ds.iter().find(|n| la_anh(n) && n.starts_with(dau))?;
    super::lam_san::quanh(thu_muc, &ds, ten, nho); // vung nay dang duoc xem -> doi san anh lan can o nen
    Some(thu_muc.join(ten))
}

/// Ban doi co trong Cache: lay ban lon nhat con co (goc > HD > vua > nho).
fn tim_ban_cache(thu_muc: &Path, luc: &str) -> Option<PathBuf> {
    let dau = format!("{luc}_");
    let ds = ten_trong(thu_muc);
    ["_o", "_h", "_n", "_t"]
        .iter()
        .find_map(|duoi| ds.iter().find(|n| n.starts_with(&dau) && n.ends_with(duoi)))
        .map(|n| thu_muc.join(n))
}

fn tim_anh(kho: &Path, cuoc: &str, luc: &str, msg: Option<&str>, nho: bool) -> Option<PathBuf> {
    let thu_muc_cu = match cuoc.strip_prefix('g') {
        Some(so) => format!("{so}_group"),
        None => cuoc.to_string(),
    };
    let cuoc_dir = kho.join("resource").join(cuoc);
    tim_anh_co_duoi(&cuoc_dir.join("picture"), &format!("{luc}_"), nho)
        .or_else(|| msg.and_then(|m| tim_anh_co_duoi(&kho.join("picture").join(&thu_muc_cu), &format!("z{m}_"), nho)))
        .or_else(|| tim_ban_cache(&cuoc_dir.join("Cache"), luc))
}

fn tim_video(kho: &Path, cuoc: &str, luc: &str) -> Option<PathBuf> {
    let dau = format!("{luc}_");
    let thu_muc = kho.join("resource").join(cuoc).join("video");
    ten_trong(&thu_muc).iter().find(|n| n.starts_with(&dau) && !n.contains('.')).map(|n| thu_muc.join(n))
}

/// Tim lan luot moi kho x (ma cuoc chinh, ma cuoc phu).
pub fn tim(dc: &DiaChi) -> Option<PathBuf> {
    let cuoc: Vec<&str> = std::iter::once(dc.cuoc.as_str()).chain(dc.cuoc_phu.as_deref()).collect();
    kho().iter().find_map(|k| {
        cuoc.iter().find_map(|c| {
            if dc.video {
                tim_video(k, c, &dc.luc)
            } else {
                tim_anh(k, c, &dc.luc, dc.msg.as_deref(), dc.nho)
            }
        })
    })
}
