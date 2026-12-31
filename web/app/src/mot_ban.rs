//! Chay 1 ban: mo lan 2 (bam lai loi tat) -> bao ban dang chay hien cua so qua su kien co ten roi thoat.

use crate::chung::{ten_rieng, w};
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE, INFINITE,
};

const MUTEX: &str = "Local\\ThanhTclZaloWeb";
const SU_KIEN_HIEN: &str = "Local\\ThanhTclHien";

/// true = da co ban dang chay (da bao no hien len) -> ban nay thoat.
pub fn ban_dang_chay() -> bool {
    let ten_mutex = w(&ten_rieng(MUTEX));
    unsafe {
        CreateMutexW(std::ptr::null(), 1, ten_mutex.as_ptr());
        if GetLastError() != ERROR_ALREADY_EXISTS {
            return false;
        }
        let su = OpenEventW(EVENT_MODIFY_STATE, 0, w(&ten_rieng(SU_KIEN_HIEN)).as_ptr());
        if !su.is_null() {
            SetEvent(su);
        }
    }
    true
}

/// Luong cho ban thu 2 goi "hien len"; moi lan goi `bao()`. Dung khi `bao` tra false (vong su kien da dong).
pub fn cho_lenh_hien(bao: impl Fn() -> bool + Send + 'static) {
    std::thread::spawn(move || unsafe {
        let su = CreateEventW(std::ptr::null(), 0, 0, w(&ten_rieng(SU_KIEN_HIEN)).as_ptr());
        if su.is_null() {
            return;
        }
        while WaitForSingleObject(su, INFINITE) == 0 {
            if !bao() {
                break;
            }
        }
    });
}
