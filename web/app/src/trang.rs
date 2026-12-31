//! Script nap ngay luc tai trang (truoc khi Zalo khoi tao): favicon + cac module can chay som.
//! Cac module khac do nguoi canh (zalo-gon.exe ban web) chen qua cong go loi.

use std::path::Path;

/// 00-brand / 05-carbon-web / 10-an-web: ten, icon, ao, an phan thua (chong nhay trang).
/// 07-so-chua-doc: so tin chua doc -> icon thanh tac vu (window.ipc).
/// 15-cua-so-80: cua so xem anh 80% man hinh.
/// 20-tin-cu: giu tin > 14 ngay (nap cham thi Zalo kip xoa, da mat tin 10/12/2026).
/// 40-anh-cu: anh/video het han tren may chu -> lay tu kho cuc bo (kho_cu).
/// 50-tang-toc: giai ma anh JXL 8 viec song song (Zalo de 1), bo dem anh lon.
/// 60-kho-tep: tu luu file/anh/video ve may (may chu xoa sau ~14 ngay) + mo file da mat tu ban tren may (kho_tep).
const MODULE_NAP_NGAY: [&str; 9] = [
    "00-brand.js", "05-carbon-web.js", "07-so-chua-doc.js", "10-an-web.js", "15-cua-so-80.js", "20-tin-cu.js",
    "40-anh-cu.js", "50-tang-toc.js", "60-kho-tep.js",
];

/// Doc module tu `modules\` canh exe, moi module boc try/catch, chay khi DOM san sang.
pub fn script_nap_ngay(thu_muc: &Path) -> String {
    let favicon = std::fs::read_to_string(thu_muc.join("assets").join("favicon-datauri.txt")).unwrap_or_default();
    let mut js = format!("window.__OTL_FAVICON={:?};\n", favicon.trim());
    js.push_str("(function(){function chay(){\n");
    for ten in MODULE_NAP_NGAY {
        match std::fs::read_to_string(thu_muc.join("modules").join(ten)) {
            Ok(code) => js.push_str(&format!("try{{\n{code}\n}}catch(e){{console.error('[otl] {ten}',e);}}\n")),
            Err(e) => crate::chung::ghi_log(&format!("Khong doc duoc module {ten}: {e}")),
        }
    }
    js.push_str("}if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',chay);else chay();})();");
    js
}
