//! Script chay luc tai trang. Hai phan:
//!   1. NAP NGAY (DOM vua san sang, truoc khi Zalo khoi tao): favicon + module phai chay som.
//!   2. NAP SAU (trang tai xong): cau-hinh.json + `..\modules\*.js` (tinh nang chung voi ban Zalo PC) + 30-pdf-chrome.
//! Truoc 31/12/2026 phan 2 do nguoi canh chen bang Python (cdp.py) -> may khong co Python thi mat het tinh nang.
//! cdp.py van dung de chen lai khi dang sua module; phan 2 thay da co mod thi thoi.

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
/// Module web nap sau cung (can trang Zalo da khoi tao xong).
const MODULE_WEB_NAP_SAU: [&str; 1] = ["30-pdf-chrome.js"];
/// Ao rieng cua ban Zalo PC: bo, de ao carbon web lam chu giao dien (giong BO_QUA_PC trong cdp.py).
const BO_QUA_PC: [&str; 2] = ["05-ao-te.js", "06-ao-carbon.js"];
/// Lua chon mac dinh, chi dat khi may chua co (giong MAC_DINH trong cdp.py).
const MAC_DINH: &str = r#"{"an-danh-sach":true}"#;
/// Cho sau su kien load (ms) roi moi nap phan 2: Zalo dung xong khung giao dien.
const CHO_NAP_SAU: u32 = 1000;

fn boc(tep: &Path) -> String {
    let ten = tep.file_name().and_then(|t| t.to_str()).unwrap_or("?");
    match std::fs::read_to_string(tep) {
        Ok(code) => format!(
            "try{{\n{}\n}}catch(e){{console.error('[otl]',{ten:?},e);(window.__otlGonErr=window.__otlGonErr||[]).push({ten:?}+': '+e.message);}}\n",
            code.trim_start_matches('\u{feff}')
        ),
        Err(e) => {
            crate::chung::ghi_log(&format!("Khong doc duoc module {ten}: {e}"));
            String::new()
        }
    }
}

/// `cau-hinh.json` o thu muc goc; thieu hoac sai cu phap -> "{}" (module tu lay mac dinh), sai thi ghi nhat ky.
fn cau_hinh(goc: &Path) -> String {
    let Ok(s) = std::fs::read_to_string(goc.join("cau-hinh.json")) else { return "{}".into() };
    let s = s.trim_start_matches('\u{feff}');
    match serde_json::from_str::<serde_json::Value>(s) {
        Ok(v) if v.is_object() => v.to_string(),
        Ok(_) => "{}".into(),
        Err(e) => {
            crate::chung::ghi_log(&format!("cau-hinh.json sai cu phap, dung mac dinh: {e}"));
            "{}".into()
        }
    }
}

fn module_chung(goc: &Path) -> String {
    let mut ds: Vec<_> = std::fs::read_dir(goc.join("modules"))
        .map(|rd| rd.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    ds.retain(|p| {
        let ten = p.file_name().and_then(|t| t.to_str()).unwrap_or("");
        ten.ends_with(".js") && !BO_QUA_PC.contains(&ten)
    });
    ds.sort();
    ds.iter().map(|p| boc(p)).collect()
}

/// Script nap vao trang. `thu_muc` = thu muc web (canh exe); thu muc cha = goc bo zalo-gon.
pub fn script_nap_ngay(thu_muc: &Path) -> String {
    let favicon = std::fs::read_to_string(thu_muc.join("assets").join("favicon-datauri.txt")).unwrap_or_default();
    let web = thu_muc.join("modules");
    let ngay: String = MODULE_NAP_NGAY.iter().map(|t| boc(&web.join(t))).collect();
    let goc = thu_muc.parent().unwrap_or(thu_muc);
    let sau = module_chung(goc) + &MODULE_WEB_NAP_SAU.iter().map(|t| boc(&web.join(t))).collect::<String>();
    let cfg = cau_hinh(goc);
    format!(
        "window.__OTL_FAVICON={fav:?};\n\
         (function(){{function chay(){{\n{ngay}}}\
         if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',chay);else chay();}})();\n\
         (function(){{if(window.top!==window||location.hostname!=='chat.zalo.me')return;\n\
         function sau(){{if(window.__otlGonG)return;\n\
         window.__otlGonErr=[];window.__otlGonCfg={cfg};\n\
         (function(m){{for(var k in m){{if(localStorage.getItem('otl-gon-'+k)===null)localStorage.setItem('otl-gon-'+k,JSON.stringify(m[k]));}}}})({MAC_DINH});\n\
         {sau}}}\n\
         function hen(){{setTimeout(sau,{CHO_NAP_SAU});}}\n\
         if(document.readyState==='complete')hen();else window.addEventListener('load',hen);}})();",
        fav = favicon.trim(),
    )
}

#[cfg(test)]
mod thu {
    use super::*;

    fn goc_repo() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").canonicalize().expect("goc repo")
    }

    #[test]
    fn du_module_dung_thu_tu() {
        let js = script_nap_ngay(&goc_repo().join("web"));
        for t in MODULE_NAP_NGAY.iter().chain(&MODULE_WEB_NAP_SAU).chain(&["00-loi.js", "75-cho-claude-doc.js", "99-tro-giup.js"]) {
            assert!(js.contains(&format!("'[otl]',\"{t}\"")), "thieu {t}");
        }
        assert!(!js.contains("'[otl]',\"05-ao-te.js\""), "ao PC khong duoc nap");
        assert!(js.find("\"00-loi.js\"") < js.find("\"99-tro-giup.js\""), "00-loi phai truoc");
    }

    #[test]
    fn cau_hinh_mau_doc_duoc() {
        assert_eq!(cau_hinh(Path::new("Z:\\khong-co")), "{}");
        let mau = std::fs::read_to_string(goc_repo().join("cau-hinh.mau.json")).expect("mau");
        assert!(serde_json::from_str::<serde_json::Value>(mau.trim_start_matches('\u{feff}')).is_ok());
    }
}
