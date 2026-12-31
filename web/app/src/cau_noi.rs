//! Bat cau noi zalo-gon.exe (thu muc cha) khi app mo: nut 🤖, luu cuoc tro chuyen ra file.
//! No tu giu 1 ban bang mutex -> dang chay san thi ban moi tu thoat, goi thua khong sao.

use std::path::Path;
use std::process::Command;

const CAU_NOI: &str = "zalo-gon.exe";

pub fn bat(thu_muc: &Path) {
    let Some(goc) = thu_muc.parent() else { return };
    let exe = goc.join(CAU_NOI);
    if !exe.is_file() {
        crate::chung::ghi_log("Khong co zalo-gon.exe o thu muc cha -> nut 🤖 va luu cuoc tro chuyen khong chay");
        return;
    }
    if let Err(e) = Command::new(&exe).args(["--ung-dung", r"web\ung-dung.json"]).current_dir(goc).spawn() {
        crate::chung::ghi_log(&format!("Khong bat duoc zalo-gon.exe: {e}"));
    }
}
