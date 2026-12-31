//! Thanh TCL - Zalo Web (chat.zalo.me) trong cua so rieng bang WebView2, cu xu nhu Zalo PC:
//!   - bam X = an xuong khay (van chay, van nhan tin); bam icon khay = hien lai; "Thoat han" trong menu khay
//!   - chay 1 ban; mo lan 2 (loi tat) = hien cua so dang chay (mot_ban.rs); `--an`: khoi dong an (Startup)
//!   - tu nap DU module luc tai trang (trang.rs), khong can Python; cau noi (nut 🤖, luu cuoc) do zalo-gon.exe
//!     noi qua cong go loi 9334 (chi 127.0.0.1), app tu bat no (cau_noi.rs)
//!   - link ngoai mo bang Chrome (ngoai.rs); cua so con cua Zalo (xem anh) mo trong app
//!   - tai file: hoi "Luu thanh..." (luu_file.rs); so tin chua doc len icon khay/thanh tac vu (khay.rs)
//!   - anh/video het han tren may chu: tra tu kho Zalo PC cuc bo qua https://otlanh.localhost (kho_cu/)
//!   - file/anh/video moi: tu luu ve may truoc khi may chu xoa (~14 ngay); file da mat: tim theo MD5 (kho_tep/)
#![windows_subsystem = "windows"]

mod cau_noi;
mod chung;
mod khay;
mod kho_cu;
mod kho_tep;
mod luu_file;
mod mot_ban;
mod ngoai;
mod trang;

use chung::ghi_log;
use khay::{anh_khay, co_icon, dat_so_chua_doc};
use std::path::{Path, PathBuf};
use tao::dpi::{LogicalSize, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows, WindowExtWindows};
use tao::window::{Icon, Window, WindowBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{SM_CXICON, SM_CXSMICON};
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

pub const TEN: &str = "Thành TCL";
pub const URL: &str = "https://chat.zalo.me/";
const CONG_MAC_DINH: u16 = 9334;
const TIEN_TO_CHUA_DOC: &str = "otl-so-chua-doc:";

enum Su {
    Khay(TrayIconEvent),
    Menu(MenuEvent),
    Hien,
    /// So tin chua doc (cuoc khong tat thong bao) do modules/07-so-chua-doc.js gui qua window.ipc
    ChuaDoc(u32),
}

/// Ma 3 muc menu khay.
struct MucMenu {
    mo: MenuId,
    tai: MenuId,
    thoat: MenuId,
}

fn hien(cs: &Window) {
    cs.set_visible(true);
    if cs.is_minimized() {
        cs.set_minimized(false);
    }
    cs.set_focus();
}

fn tao_cua_so(vong: &EventLoop<Su>, ico: &Path) -> Result<Window, String> {
    let nho = co_icon(SM_CXSMICON);
    let lon = co_icon(SM_CXICON);
    WindowBuilder::new()
        .with_title(TEN)
        .with_inner_size(LogicalSize::new(1280.0, 860.0))
        .with_min_inner_size(LogicalSize::new(760.0, 520.0))
        .with_visible(false)
        // Icon nho (thanh tieu de) va icon lon (thanh tac vu, Alt+Tab) lay KHUNG RIENG trong zalo.ico theo DPI
        .with_window_icon(Icon::from_path(ico, Some(PhysicalSize::new(nho, nho))).ok())
        .with_taskbar_icon(Icon::from_path(ico, Some(PhysicalSize::new(lon, lon))).ok())
        .build(vong)
        .map_err(|e| format!("Khong tao duoc cua so: {e}"))
}

fn tao_webview(cs: &Window, ctx: &mut WebContext, dir: &Path, bao: EventLoopProxy<Su>) -> Result<WebView, String> {
    let chu = cs.hwnd();
    let cong = chung::cong_thu().unwrap_or(CONG_MAC_DINH);
    WebViewBuilder::new_with_web_context(ctx)
        // Tai file: hoi "Luu thanh..." (WebView2 mac dinh luu thang Downloads khong hoi). Huy = khong tai.
        .with_download_started_handler(move |_url, duong_dan| match luu_file::hoi(chu, duong_dan) {
            Some(chon) => {
                *duong_dan = chon;
                true
            }
            None => false,
        })
        // So tin chua doc -> icon thanh tac vu. Chi nhan dung mau "otl-so-chua-doc:<so>".
        .with_ipc_handler(move |req| {
            if kho_tep::nhan_ipc(req.body()) {
                return;
            }
            if let Some(n) = req.body().strip_prefix(TIEN_TO_CHUA_DOC).and_then(|v| v.trim().parse::<u32>().ok()) {
                let _ = bao.send_event(Su::ChuaDoc(n.min(9999)));
            }
        })
        .with_https_scheme(true)
        .with_asynchronous_custom_protocol(kho_cu::GIAO_THUC.to_string(), |_id, req, tra| {
            if kho_tep::la_cua_minh(req.uri().path()) {
                kho_tep::nhan(req, tra);
            } else {
                kho_cu::nhan(req, tra);
            }
        })
        .with_url(URL)
        .with_initialization_script(trang::script_nap_ngay(dir))
        .with_additional_browser_args(format!(
            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port={cong} --remote-debugging-address=127.0.0.1"
        ))
        .with_devtools(true)
        .with_new_window_req_handler(|url, _| {
            // Cua so con cua Zalo (trinh xem anh/video mo cua so TRONG roi tu ve vao) -> mo trong app,
            // tu choi la bam anh khong xem duoc. Kich thuoc 80% man hinh do modules/15-cua-so-80.js dat.
            if ngoai::cua_so_cua_zalo(&url) {
                return NewWindowResponse::Allow;
            }
            ngoai::mo_ngoai(&url);
            NewWindowResponse::Deny
        })
        .build(cs)
        .map_err(|e| format!("Khong tao duoc WebView2: {e}"))
}

fn tao_khay(ico: &Path) -> (Option<TrayIcon>, MucMenu) {
    let menu = Menu::new();
    let mo = MenuItem::new("Mở Thành TCL", true, None);
    let tai = MenuItem::new("Tải lại trang", true, None);
    let thoat = MenuItem::new("Thoát hẳn", true, None);
    let _ = menu.append_items(&[&mo, &tai, &PredefinedMenuItem::separator(), &thoat]);
    let muc = MucMenu { mo: mo.id().clone(), tai: tai.id().clone(), thoat: thoat.id().clone() };
    let mut khay = TrayIconBuilder::new().with_tooltip(TEN).with_menu(Box::new(menu)).with_menu_on_left_click(false);
    if let Ok(i) = tray_icon::Icon::from_path(ico, Some((32, 32))) {
        khay = khay.with_icon(i);
    }
    match khay.build() {
        Ok(k) => (Some(k), muc),
        Err(e) => {
            ghi_log(&format!("Khong tao duoc icon khay: {e}"));
            (None, muc)
        }
    }
}

fn main() {
    let an = std::env::args().any(|a| a == "--an");
    if mot_ban::ban_dang_chay() {
        return;
    }
    let dir = chung::thu_muc_exe();
    let ico = dir.join("assets").join("zalo.ico");
    let du_lieu = std::env::var("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|_| dir.clone()).join(chung::ten_rieng("ThanhTCL")).join("webview2");

    let vong = EventLoopBuilder::<Su>::with_user_event().build();
    let (p1, p2, p3, p4) = (vong.create_proxy(), vong.create_proxy(), vong.create_proxy(), vong.create_proxy());
    TrayIconEvent::set_event_handler(Some(move |e| {
        let _ = p1.send_event(Su::Khay(e));
    }));
    MenuEvent::set_event_handler(Some(move |e| {
        let _ = p2.send_event(Su::Menu(e));
    }));
    mot_ban::cho_lenh_hien(move || p3.send_event(Su::Hien).is_ok());

    let cs = match tao_cua_so(&vong, &ico) {
        Ok(c) => c,
        Err(e) => return ghi_log(&e),
    };
    let mut ctx = WebContext::new(Some(du_lieu));
    let wv = match tao_webview(&cs, &mut ctx, &dir, p4) {
        Ok(v) => v,
        Err(e) => return ghi_log(&e),
    };
    let (khay, muc) = tao_khay(&ico);
    if !an || khay.is_none() {
        hien(&cs);
    }
    ghi_log(if an { "Khoi dong (an)" } else { "Khoi dong" });
    cau_noi::bat(&dir);

    // Anh goc icon khay (de ve dau so de len). Khay hien icon o co icon nho he thong.
    let s_khay = co_icon(SM_CXSMICON);
    let goc_khay = anh_khay(&dir.join("assets").join("zalo.png"), s_khay).map(|p| (p, s_khay));
    if goc_khay.is_none() {
        ghi_log("Khong doc duoc assets/zalo.png -> icon khay khong co dau so");
    }
    let mut chua_doc = 0u32;
    vong.run(move |ev, _, cf| {
        *cf = ControlFlow::Wait;
        let _ = &wv;
        // Hien cua so tu khay = nut thanh tac vu moi -> dat lai so chua doc len no
        let hien_ca = |cs: &Window, n: u32| {
            hien(cs);
            dat_so_chua_doc(cs, khay.as_ref(), goc_khay.as_ref(), n);
        };
        match ev {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                if khay.is_some() {
                    cs.set_visible(false); // nhu Zalo PC: X = an xuong khay
                } else {
                    *cf = ControlFlow::Exit;
                }
            }
            Event::UserEvent(Su::ChuaDoc(n)) if n != chua_doc => {
                chua_doc = n;
                dat_so_chua_doc(&cs, khay.as_ref(), goc_khay.as_ref(), n);
            }
            Event::UserEvent(Su::Hien) => hien_ca(&cs, chua_doc),
            Event::UserEvent(Su::Khay(TrayIconEvent::Click {
                button: MouseButton::Left, button_state: MouseButtonState::Up, ..
            })) => {
                if cs.is_visible() && !cs.is_minimized() && cs.is_focused() {
                    cs.set_visible(false);
                } else {
                    hien_ca(&cs, chua_doc);
                }
            }
            Event::UserEvent(Su::Menu(e)) if e.id == muc.mo => hien_ca(&cs, chua_doc),
            Event::UserEvent(Su::Menu(e)) if e.id == muc.tai => {
                let _ = wv.evaluate_script("location.reload()");
            }
            Event::UserEvent(Su::Menu(e)) if e.id == muc.thoat => {
                ghi_log("Thoat han (menu khay)");
                *cf = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
