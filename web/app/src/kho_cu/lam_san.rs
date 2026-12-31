//! Doi san JXL -> JPEG (bo dem anh.rs) cho cac anh LAN CAN anh vua duoc xin -> luot toi la co ngay, khong cho
//! giai ma (~0,15 s/anh). Khong doi ca cuoc: co nhom > 7.600 anh (~3,6 GB JPEG).
//! NGAN XEP (vao sau ra truoc): vung dang xem lam truoc, vung da luot qua lam sau hoac bo.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, OnceLock};
use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};

/// It hon luong xu ly yeu cau (mod.rs) va uu tien thap -> anh dang can van nhanh.
const SO_LUONG: usize = 4;
/// So anh lam san moi phia (cu hon / moi hon) ~ 2 man hinh kho Anh/Video.
const LAN_CAN: usize = 40;
/// Luot that nhanh -> bo viec cu nhat, khong de don hang.
const TOI_DA_CHO: usize = 400;

/// (tep JXL, chi can anh thu nho)
type Viec = (PathBuf, bool);

#[derive(Default)]
struct Cho {
    viec: Vec<Viec>,
    /// Da xep trong phien (dang cho hoac da lam)
    da_xep: HashSet<Viec>,
}

struct Hang {
    cho: Mutex<Cho>,
    co_viec: Condvar,
}

fn hang() -> &'static Hang {
    static HANG: OnceLock<Hang> = OnceLock::new();
    HANG.get_or_init(|| {
        for _ in 0..SO_LUONG {
            std::thread::spawn(lam);
        }
        Hang { cho: Mutex::new(Cho::default()), co_viec: Condvar::new() }
    })
}

fn lam() {
    unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
    let h = hang();
    loop {
        let Ok(cho) = h.cho.lock() else { return };
        let Ok(mut cho) = h.co_viec.wait_while(cho, |c| c.viec.is_empty()) else { return };
        let viec = cho.viec.pop();
        drop(cho);
        if let Some((tep, nho)) = viec {
            super::anh::lam_dem(&tep, nho);
        }
    }
}

/// Chi so cac anh quanh `giua`, XA truoc GAN sau (gan nhat nam tren dinh ngan xep -> lam truoc).
fn chi_so_quanh(giua: usize, tong: usize) -> Vec<usize> {
    (1..=LAN_CAN)
        .rev()
        .flat_map(|d| [giua.checked_sub(d), giua.checked_add(d).filter(|i| *i < tong)])
        .flatten()
        .collect()
}

/// `ten` (trong `thu_muc`) vua duoc xin; `ds` = ten moi tep cua thu muc, DA SAP (ten bat dau bang thoi diem gui).
pub fn quanh(thu_muc: &Path, ds: &[String], ten: &str, nho: bool) {
    let Ok(giua) = ds.binary_search_by(|n| n.as_str().cmp(ten)) else { return };
    let h = hang();
    let Ok(mut cho) = h.cho.lock() else { return };
    for i in chi_so_quanh(giua, ds.len()) {
        let v = (thu_muc.join(&ds[i]), nho);
        if ds[i].ends_with(".jxl") && cho.da_xep.insert(v.clone()) {
            cho.viec.push(v);
        }
    }
    let thua = cho.viec.len().saturating_sub(TOI_DA_CHO);
    let bo: Vec<Viec> = cho.viec.drain(..thua).collect();
    for v in &bo {
        cho.da_xep.remove(v); // luot lai thi xep lai duoc
    }
    drop(cho);
    h.co_viec.notify_all();
}

#[cfg(test)]
mod thu {
    use super::{chi_so_quanh, LAN_CAN};

    #[test]
    fn lan_can_khong_tran() {
        assert!(chi_so_quanh(0, 1).is_empty());
        assert_eq!(chi_so_quanh(0, 3), vec![2, 1], "gan nhat o cuoi (dinh ngan xep)");
        let giua = chi_so_quanh(500, 1000);
        assert_eq!(giua.len(), 2 * LAN_CAN);
        assert!(giua.ends_with(&[499, 501]));
        assert!(chi_so_quanh(999, 1000).iter().all(|i| *i < 1000));
    }
}
