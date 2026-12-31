# -*- coding: utf-8 -*-
"""MCP otl-zalo: Claude doc tin Zalo + soan NHAP cau tra loi (KHONG gui).

23/12/2026: DOC AN. Moi lenh doc lay thang tu kho tin cua app "Thanh TCL" (zalo_kho.py), khong mo cuoc, khong cuon,
nguoi kia khong thay 'da xem'. Chi zalo_soan_nhap con phai mo cuoc (o nhap nam trong giao dien).
Chi cuoc tro chuyen co ten trong claude-doc.json (bat bang Ctrl+Shift+A / nut 🤖 trong Zalo).
"""
import asyncio
import datetime as dt
import json
import os
import re
import urllib.request

import websockets

import zalo_kho as kho
try:                                        # mcp >= 2.0: FastMCP doi ten thanh MCPServer
    from mcp.server.mcpserver import MCPServer as _Server
    from mcp.server.mcpserver.exceptions import ToolError as _Loi
except ImportError:                         # mcp 1.x (ten cu)
    from mcp.server.fastmcp import FastMCP as _Server
    from mcp.server.fastmcp.exceptions import ToolError as _Loi
# mcp 2.x: loi KHAC ToolError bi coi la sap -> Claude chi thay "Error executing tool ..." (khong ro ly do,
# khong biet nhac chu may bam 🤖). Moi loi luong truoc phai la _Loi (20/11/2026).

HERE = os.path.dirname(os.path.abspath(__file__))
PORT = 9333
ALLOW_FILE = os.path.join(HERE, "claude-doc.json")

mcp = _Server("otl-zalo", instructions=(
    "Đọc tin Zalo của chủ máy và soạn NHÁP câu trả lời vào ô nhập — không có lệnh gửi, chủ máy tự bấm Enter. "
    "Chỉ cuộc trò chuyện có dấu 🤖 (danh sách cho phép) mới đọc được; cuộc khác bị từ chối, đừng tìm cách vòng. "
    "Đọc ẨN từ kho trên máy: không mở cuộc, người kia không thấy 'đã xem'. Hỏi 'có gì mới' thì gọi zalo_tin_moi MỘT lần "
    "thay vì đọc từng cuộc; tìm chữ thì zalo_tim; cần xem ảnh thì zalo_doc(kem_anh=true) rồi Read các file JPG. "
    "Chỉ zalo_soan_nhap là phải mở cuộc trên màn hình. Trả lời khách nước ngoài theo skill sale-otl; "
    "không bịa giá, thông số, ngày giao — chưa rõ thì soạn câu hỏi lại hoặc để chủ máy điền."))


def _norm(s):
    return re.sub(r"\s+", " ", str(s)).strip()


def allowed_names():
    if not os.path.isfile(ALLOW_FILE):
        return []
    with open(ALLOW_FILE, encoding="utf-8-sig") as f:      # chiu duoc BOM (Notepad / PowerShell 5.1 ghi kem)
        return [_norm(x) for x in json.load(f).get("cho_phep", [])]


def check_allowed(ten):
    names = allowed_names()
    if _norm(ten) not in names:
        raise _Loi(f"«{ten}» không có trong danh sách cho phép. Chủ máy mở cuộc đó trong Zalo và bấm nút 🤖 "
                         f"(hoặc Ctrl+Shift+A). Đang cho phép: {', '.join(names) or '(chưa có cuộc nào)'}")


def chon_ten(ten):
    """Tên đầy đủ trong danh sách cho phép. Gõ tắt / không dấu cũng được nếu chỉ khớp ĐÚNG MỘT cuộc được phép."""
    names = allowed_names()
    if _norm(ten) in names:
        return _norm(ten)
    khoa = kho.bo_dau(ten)
    khop = [n for n in names if khoa and khoa in kho.bo_dau(n)]
    if len(khop) == 1:
        return khop[0]
    if khop:
        raise _Loi(f"«{ten}» khớp nhiều cuộc được phép: {', '.join(khop)}. Ghi rõ tên hơn.")
    raise _Loi(f"«{ten}» không có trong danh sách cho phép. Chủ máy mở cuộc đó trong Zalo và bấm nút 🤖 (hoặc Ctrl+Shift+A).")


def _tu_ms(tu_ngay):
    return int(_doc_ngay(tu_ngay).timestamp() * 1000) if str(tu_ngay).strip() else 0


PORT_WEB = 9334  # 26/11/2026: app "Thanh TCL" (Zalo Web trong WebView2) - dung khi Zalo PC chan cong go loi


def _trang_zalo_web():
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{PORT_WEB}/json", timeout=3) as r:
            targets = json.load(r)
    except OSError:
        return None
    # cua so xem anh/file (chat.zalo.me/popup-viewer.html) cung chua "chat.zalo.me" -> bo qua, chi lay trang chinh
    return next((t["webSocketDebuggerUrl"] for t in targets
                 if t.get("type") == "page" and "chat.zalo.me" in t.get("url", "")
                 and "popup-viewer" not in t.get("url", "")), None)


def _page_ws_url():
    # 23/12/2026: hoi app Thanh TCL (9334) TRUOC. Zalo PC (9333) chet tu 26/11, moi lan hoi no Windows treo ~2 s.
    web = _trang_zalo_web()
    if web:
        return web
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{PORT}/json", timeout=3) as r:
            targets = json.load(r)
    except OSError:
        # 26/11/2026: Zalo 26.11.20 tu chan cong go loi; zalo-gon.ps1 ghi "<phien ban>=1" vao chan-go-loi.txt
        chan = os.path.join(os.path.dirname(os.path.abspath(__file__)), "chan-go-loi.txt")
        if os.path.exists(chan):
            with open(chan, encoding="ascii", errors="ignore") as f:
                if "=1" in f.read():
                    raise _Loi("Không thấy cổng 9333: từ bản 26.11.20 Zalo tự chặn cổng gỡ lỗi (anti-debug), máy chủ "
                               "không cho chạy bản cũ. Mở app «Thành TCL» trong Start (cổng 9334) rồi gọi lại.")
        raise _Loi("App «Thành TCL» chưa mở (không thấy cổng 9334). Mở «Thành TCL» trong Start.")
    url = next((t["webSocketDebuggerUrl"] for t in targets
                if t.get("type") == "page" and "pc-dist/index.html" in t.get("url", "")), None)
    if not url:
        raise _Loi("Không thấy cửa sổ chính của Zalo")
    return url


def _ket_qua(res):
    r = res.get("result", {})
    if r.get("exceptionDetails"):
        raise _Loi("Lỗi trong Zalo: " + json.dumps(r["exceptionDetails"].get("exception", {}).get("description", ""))[:300])
    val = r.get("result", {}).get("value")
    out = json.loads(val) if isinstance(val, str) else val
    if isinstance(out, dict) and out.get("loi"):
        raise _Loi(out["loi"])
    return out


async def _cdp_session(work, focus=False, timeout=60):
    """Mo 1 phien CDP voi cua so chinh Zalo, chay `await work(call, ev)`; focus=True gia lap cua so dang duoc chon."""
    async with websockets.connect(_page_ws_url(), max_size=None, ping_interval=None) as ws:
        seq = 0

        async def call(method, params=None):
            nonlocal seq
            seq += 1
            my = seq
            await ws.send(json.dumps({"id": my, "method": method, "params": params or {}}))
            while True:
                msg = json.loads(await asyncio.wait_for(ws.recv(), timeout))
                if msg.get("id") == my:
                    return msg

        async def ev(expression):
            return _ket_qua(await call("Runtime.evaluate",
                                       {"expression": expression, "returnByValue": True, "awaitPromise": True}))

        if focus:
            await call("Emulation.setFocusEmulationEnabled", {"enabled": True})
        try:
            return await work(call, ev)
        finally:
            if focus:
                await call("Emulation.setFocusEmulationEnabled", {"enabled": False})

async def cdp_session(work, focus=False, timeout=60):
    """Nhu _cdp_session nhung doi loi ket noi / het gio thanh _Loi co cau de hieu (mcp 2.x giau loi khac)."""
    try:
        return await _cdp_session(work, focus, timeout)
    except _Loi:
        raise
    except (asyncio.TimeoutError, TimeoutError):
        raise _Loi(f"Zalo không trả lời quá {timeout} s (đang bận / treo?) — thử lại sau ít giây.")
    except (OSError, websockets.ConnectionClosed) as e:
        raise _Loi(f"Mất kết nối với Zalo giữa chừng ({type(e).__name__}) — Zalo vừa tắt/mở lại? Gọi lại.")


async def cdp_eval(expression, focus=False, timeout=60):
    """Chay JS trong cua so chinh Zalo; focus=True gia lap cua so dang duoc chon (de chen chu vao o nhap)."""
    async def work(call, ev):
        return await ev(expression)
    return await cdp_session(work, focus, timeout)


# Mo cuoc tro chuyen theo ten (cuon danh sach tim neu dang khuat), cho tieu de khop
JS_OPEN = r"""
const G = window.__otlGonG, wait = ms => new Promise(r => setTimeout(r, ms));
if (!G) return JSON.stringify({loi: 'Zalo chưa có Zalo gọn — mở lại Zalo từ lối tắt'});
const bubbleIds = () => Array.from(document.querySelectorAll(G.SEL.bubble), b => b.id);
async function openChat(name) {
  // Danh sach cho phep ghi theo TEN -> hai cuoc trung ten thi khong ro cuoc nao duoc phep.
  // Nguoi ngoai dat duoc ten nhom / biet danh, nen trung ten la tu choi, khong doan.
  const trung = () => G.items().filter(i => G.sameName(i.name, name)).length;
  if (G.sameName(G.currentChat().name, name)) {
    if (trung() > 1) return { ok: false, loi: 'Có ' + trung() + ' cuộc trùng tên «' + name + '» trong danh sách — '
      + 'không rõ cuộc nào được phép. Chủ máy đặt tên/biệt danh khác nhau rồi gọi lại.' };
    return { ok: true };
  }
  const old = new Set(bubbleIds());
  let it = G.findItem(name);
  const grid = document.getElementById('conversationList'), list = grid && grid.parentElement;  // khung cuon that
  if (!it && list) {
    list.scrollTop = 0; await wait(250);
    for (let k = 0; k < 80 && !(it = G.findItem(name)); k++) {
      const before = list.scrollTop; list.scrollTop += 500; await wait(160);
      if (list.scrollTop === before) break;
    }
  }
  if (!it) return { ok: false, loi: 'Không thấy «' + name + '» trong danh sách' };
  if (trung() > 1) return { ok: false, loi: 'Có ' + trung() + ' cuộc trùng tên «' + name + '» trong danh sách — '
    + 'không rõ cuộc nào được phép. Chủ máy đặt tên/biệt danh khác nhau rồi gọi lại.' };
  G.openItem(it);
  for (let k = 0; k < 30; k++) { await wait(100); if (G.sameName(G.currentChat().name, name)) break; }
  if (list) list.scrollTop = 0;
  if (!G.sameName(G.currentChat().name, name)) return { ok: false, loi: 'Mở «' + name + '» không ăn' };
  // Tieu de doi TRUOC khung tin -> cho tin cua cuoc cu bien mat het moi doc (19/10: lan tin nhom khong duoc phep)
  for (let k = 0; k < 50 && bubbleIds().some(i => old.has(i)); k++) await wait(100);
  await wait(300);
  if (!G.sameName(G.currentChat().name, name) || bubbleIds().some(i => old.has(i)))
    return { ok: false, loi: 'Mở «' + name + '» chưa xong (tin của cuộc cũ còn trên màn hình)' };
  return { ok: true };
}
"""


@mcp.tool()
async def zalo_danh_sach(ngay: int = 7) -> str:
    """Các cuộc ĐƯỢC PHÉP đọc (dấu 🤖) có tin trong `ngay` ngày gần đây, mới nhất trước: giờ, ai nhắn cuối, tin cuối,
    số tin chưa đọc. Cuộc im lâu hơn chỉ nêu tên. Đọc ẩn."""
    names = allowed_names()
    if not names:
        return "Chưa cho phép cuộc nào. Chủ máy mở cuộc trò chuyện công việc trong Zalo và bấm nút 🤖 (Ctrl+Shift+A)."
    ds = await cdp_eval(kho.js(kho.JS_DANH_SACH, TEN=names))
    moc = (dt.datetime.now() - dt.timedelta(days=max(1, int(ngay)))).timestamp() * 1000
    co = sorted((d for d in ds if d.get("cuoi")), key=lambda d: -d["cuoi"]["ms"])
    ra = [f"Cuộc được phép, có tin trong {ngay} ngày:"]
    for d in co:
        c = d["cuoi"]
        if c["ms"] >= moc:
            ai = "BẠN nhắn cuối" if c["ai"] == "Bạn" else f"{c['ai']} nhắn cuối"
            ra.append(f"- {d['ten']}{' [nhóm]' if d['nhom'] else ''} | {kho.gio(c['ms'], '%d/%m %H:%M')} | {ai}"
                      f"{' | ' + str(d['chua']) + ' tin chưa đọc' if d['chua'] else ''} | {_norm(c['nd'])[:120]}")
    cu = [d["ten"] for d in co if d["cuoi"]["ms"] < moc] + [d["ten"] for d in ds if not d.get("cuoi") and not d.get("loi")]
    if cu:
        ra.append(f"\nIm lâu hơn ({len(cu)}): " + "; ".join(cu))
    hong = [d["loi"] for d in ds if d.get("loi")]
    if hong:
        ra.append(f"\nKhông đọc được ({len(hong)}):\n" + "\n".join("- " + x for x in hong))
    return "\n".join(ra)


@mcp.tool()
async def zalo_tin_moi(gio: float = 24, moi_cuoc: int = 30) -> str:
    """MỘT lệnh lấy hết tin trong `gio` giờ qua của MỌI cuộc được phép (tối đa `moi_cuoc` tin mỗi cuộc), đọc ẩn.
    Dùng khi hỏi 'có gì mới', 'ai nhắn gì', 'bên đó trả lời chưa'. Cuộc nhãn riêng tư chỉ đếm, không hiện."""
    names = allowed_names()
    tu = int((dt.datetime.now() - dt.timedelta(hours=max(0.1, float(gio)))).timestamp() * 1000)
    kq = await cdp_eval(kho.js(kho.JS_TIN_MOI, TEN=names, TU=tu, MOI_CUOC=max(1, min(int(moi_cuoc), 200)), RIENG=list(kho.NHAN_RIENG)))
    ds = sorted(kq["ra"], key=lambda d: -d["tin"][-1]["ms"])
    ra = [f"{sum(len(d['tin']) for d in ds)} tin trong {len(ds)} cuộc, từ {kho.gio(tu, '%H:%M %d/%m')} tới giờ:"]
    for d in ds:
        ra.append(f"\n## {d['ten']}{' (nhóm)' if d['nhom'] else ''}{' — còn tin cũ hơn chưa hiện' if d['con'] else ''}")
        ra += kho.dong_tin(d["tin"])
    if kq["rieng"]:
        ra.append(f"\n(+ {kq['rieng']} cuộc nhãn riêng tư có tin, không hiện ở đây)")
    if kq["mat"]:
        ra.append(f"\n(!) {len(kq['mat'])} tên trong danh sách cho phép không đọc được (đổi tên / trùng tên), xem zalo_danh_sach: {'; '.join(kq['mat'])}")
    return "\n".join(ra)


@mcp.tool()
async def zalo_tim(chu: str, ten: str = "", tu_ngay: str = "", so_kq: int = 40) -> str:
    """Tìm `chu` (không cần dấu, đủ mọi từ là khớp) trong tin + tên tệp của các cuộc được phép, đọc ẩn. `ten` = chỉ tìm
    một cuộc; `tu_ngay` dd/mm/yyyy, để trống = 90 ngày gần đây (tìm một cuộc thì từ đầu)."""
    if not _norm(chu):
        raise _Loi("Chưa có chữ để tìm")
    names = [chon_ten(ten)] if _norm(ten) else allowed_names()
    tu = _tu_ms(tu_ngay)
    if not tu and not _norm(ten):
        tu = int((dt.datetime.now() - dt.timedelta(days=90)).timestamp() * 1000)
    kq = await cdp_eval(kho.js(kho.JS_TIM, CHU=_norm(chu), TEN=names, TU=tu, SO=max(1, min(int(so_kq), 200)),
                               MOT=bool(_norm(ten)), RIENG=list(kho.NHAN_RIENG)), timeout=180)
    ra = [f"«{_norm(chu)}»: {kq['tong']} tin khớp trong {kq['quet']} tin đã quét"
          + (f", hiện {len(kq['tin'])} tin mới nhất" if kq["tong"] > len(kq["tin"]) else "") + ":"]
    ra += [f"- {kho.gio(t['ms'], '%d/%m/%Y %H:%M')} | {t['cuoc']} | {t['ai']}: {_norm(kho.noi_dung(t))[:400]}" for t in kq["tin"]]
    return "\n".join(ra)


# Nhan rieng tu: cuoc mang nhan nay KHONG bao gio hien trong ket qua zalo_nhan (ke ca ten)
NHAN_RIENG = set(kho.NHAN_RIENG)
# Ten kieu khach cua chu may: "Ten, 3kg ..." / "Trinh Ha, 1kg"
MAU_KHACH = re.compile(r"\d+([.,]\d+)?\s*kg", re.I)

@mcp.tool()
async def zalo_nhan(liet_ke_het: bool = False) -> str:
    """Thống kê NHÃN phân loại (Khách hàng, OTL...) trên toàn bộ danh sách trò chuyện và liệt kê cuộc có tên kiểu
    khách ("Tên, XXkg") mà CHƯA gắn nhãn Khách hàng. Chỉ đọc tên + nhãn — không mở cuộc nào, không đọc tin.
    Cuộc mang nhãn riêng tư (<3, Gia đình) bị bỏ hẳn. liet_ke_het=true: kèm tên mọi cuộc chưa có nhãn."""
    rows = [r for r in await cdp_eval(kho.js(kho.JS_NHAN)) if r["nhan"] not in NHAN_RIENG]
    dem = {}
    for r in rows:
        dem[r["nhan"] or "(chưa gắn nhãn)"] = dem.get(r["nhan"] or "(chưa gắn nhãn)", 0) + 1
    sai_nhan = [r for r in rows if MAU_KHACH.search(r["ten"]) and r["nhan"] and r["nhan"] != "Khách hàng"]
    thieu = [r for r in rows if MAU_KHACH.search(r["ten"]) and not r["nhan"]]
    con_lai = [r for r in rows if not r["nhan"] and not MAU_KHACH.search(r["ten"])]
    ten = lambda r: r["ten"] + (" [nhóm]" if r["nhom"] else "") + (f" — nhãn «{r['nhan']}»" if r["nhan"] else "")
    out = [f"Đã quét {len(rows)} cuộc (bỏ nhãn riêng tư). Theo nhãn: "
           + ", ".join(f"{k}: {v}" for k, v in sorted(dem.items(), key=lambda x: -x[1]))]
    out.append(f"\nTên kiểu khách CHƯA gắn nhãn ({len(thieu)}):")
    out += [f"- {ten(r)}" for r in thieu] or ["- (không có)"]
    if sai_nhan:
        out.append(f"\nTên kiểu khách nhưng gắn nhãn KHÁC «Khách hàng» ({len(sai_nhan)}):")
        out += [f"- {ten(r)}" for r in sai_nhan]
    out.append(f"\nChưa có nhãn, tên không theo mẫu khách: {len(con_lai)} cuộc"
               + ("" if liet_ke_het else " (gọi liet_ke_het=true để xem tên)"))
    if liet_ke_het:
        out += [f"- {ten(r)}" for r in con_lai]
    return "\n".join(out)


@mcp.tool()
async def zalo_chua_doc() -> str:
    """Cuộc nào đang CHƯA ĐỌC trên toàn bộ Zalo: tên, số tin, giờ, đã tắt thông báo hay chưa. Chỉ có tên, không có nội dung;
    cuộc nhãn riêng tư chỉ đếm. Muốn xem nội dung cuộc có 🤖 thì gọi zalo_tin_moi / zalo_doc."""
    rows = await cdp_eval(kho.js(kho.JS_CHUA_DOC))
    names = set(allowed_names())
    rieng = [r for r in rows if r["nhan"] in NHAN_RIENG]
    rows = [r for r in rows if r["nhan"] not in NHAN_RIENG]

    def dong(r):
        return (f"- {'🤖 ' if r['ten'] in names else ''}{r['ten']}{' [nhóm]' if r['nhom'] else ''} | {r['so']} tin"
                f" | {kho.gio(r['ms'], '%d/%m %H:%M') if r['ms'] else '-'}")

    ra = []
    for tua, ds in (("ĐANG BẬT thông báo", [r for r in rows if not r["tat"]]), ("ĐÃ TẮT thông báo", [r for r in rows if r["tat"]])):
        ra += [f"Chưa đọc, {tua} ({len(ds)}):"] + ([dong(r) for r in ds] or ["- (không có)"])
    if rieng:
        ra.append(f"(+ {len(rieng)} cuộc nhãn riêng tư chưa đọc, không nêu tên)")
    return "\n".join(ra)


@mcp.tool()
async def zalo_doc(ten: str, so_tin: int = 30, tu_ngay: str = "", kem_anh: bool = False) -> str:
    """Đọc ẨN `so_tin` tin gần nhất (tối đa 1000) của cuộc `ten`: không mở cuộc, người kia không thấy 'đã xem'. `ten` gõ tắt /
    không dấu cũng được. `tu_ngay` dd/mm/yyyy = chỉ lấy từ ngày đó. Tệp kèm sẵn đường dẫn trên máy;
    kem_anh=true thì đổi ảnh ra JPG và ghi đường dẫn để Read xem."""
    ten = chon_ten(ten)
    kq = await cdp_eval(kho.js(kho.JS_DOC_CUOC, TEN=ten, TU=_tu_ms(tu_ngay), SO=max(1, min(int(so_tin), 1000))))
    anh = None
    if kem_anh:
        anh = await asyncio.to_thread(kho.xuat_nhieu_anh, kq["tin"], kq["id"], kho.THU_MUC_ANH_TAM)
    return "\n".join([f"Cuộc trò chuyện: {kq['ten']}{' (nhóm)' if kq['nhom'] else ''} — {len(kq['tin'])} tin gần nhất"]
                     + kho.dong_tin(kq["tin"], anh))


@mcp.tool()
async def zalo_soan_nhap(ten: str, noi_dung: str, thay_the: bool = False) -> str:
    """Viết `noi_dung` vào Ô NHẬP của cuộc `ten` — KHÔNG gửi; chủ máy đọc lại rồi tự bấm Enter.
    Lệnh này PHẢI mở cuộc trên màn hình (người kia có thể thấy 'đã xem').
    Ô nhập đang có chữ (chủ máy đang gõ dở) thì từ chối, trừ khi thay_the=true. Xuống dòng bằng \\n."""
    check_allowed(ten)
    text = str(noi_dung).strip()
    if not text:
        raise _Loi("Nội dung trống")
    if len(text) > 3000:
        raise _Loi("Nội dung quá dài (> 3000 ký tự)")
    text = "\n".join(l.rstrip() for l in text.replace("\r\n", "\n").split("\n"))
    # 1) mo cuoc, kiem o nhap, xoa sach
    js = "(async () => {" + JS_OPEN + f"""
const name = {json.dumps(ten)}, replace = {json.dumps(bool(thay_the))};
const mo = await openChat(name);
if (!mo.ok) return JSON.stringify({{loi: mo.loi}});
const cur = G.composer.text().trim();
if (cur && !replace) return JSON.stringify({{loi: 'Ô nhập đang có chữ: «' + cur.slice(0, 80) + '» — không ghi đè (gọi lại với thay_the=true nếu chủ máy đồng ý)'}});
const c = G.composer.el(); c.focus();
const r = document.createRange(); r.selectNodeContents(c);
const s = getSelection(); s.removeAllRanges(); s.addRange(r);
document.execCommand('delete');
return JSON.stringify({{ok: true}});
}})()"""
    # Doc o nhap theo tung dong: Zalo giu moi dong la 1 <div id="input_line_N"> (innerText nuot xuong dong)
    # 28/11/2026: Zalo WEB khong chia <div id="input_line_N"> -> doc innerText cua #richInput, tach theo \n
    JS_DONG = ("(() => { const r = document.querySelector('#richInput');"
               " const ds = r ? Array.from(r.querySelectorAll('[id^=input_line_]')) : [];"
               " if (ds.length) return JSON.stringify(ds.map(d => d.textContent.replace(/\\u00a0/g, ' ')));"
               " const t = r ? r.innerText.replace(/\\u00a0/g, ' ') : '';"
               " return JSON.stringify(t === '' ? [] : t.split('\\n')); })()")
    JS_TEN = "JSON.stringify(window.__otlGonG.currentChat().name)"

    async def work(call, ev):
        await ev(js)
        await asyncio.sleep(0.4)                             # Zalo (React) ve lai o nhap sau khi xoa
        for i, line in enumerate(text.split("\n")):
            if _norm(await ev(JS_TEN)) != _norm(ten):         # ai do bam sang cuoc khac giua chung -> dung
                raise _Loi("Cuộc trò chuyện đổi giữa chừng — đã dừng, kiểm tra ô nhập")
            if i:
                truoc = len(await ev(JS_DONG))
                # Shift+Enter = xuong dong (Enter tron = GUI). Phim gui vao trang Zalo qua CDP, khong phai phim he thong.
                for t in ("rawKeyDown", "keyUp"):
                    await call("Input.dispatchKeyEvent", {"type": t, "modifiers": 8, "key": "Enter",
                                                          "code": "Enter", "windowsVirtualKeyCode": 13})
                await asyncio.sleep(0.15)
                if len(await ev(JS_DONG)) <= truoc:           # khong them dong (vd lo gui) -> dung ngay
                    raise _Loi("Xuống dòng không ăn — đã dừng ở dòng %d, kiểm tra Zalo" % (i + 1))
            if line:
                await call("Input.insertText", {"text": line})
                await asyncio.sleep(0.15)                     # cho React ve xong, khong thi dong sau de dong truoc
        await asyncio.sleep(0.2)
        dong = await ev(JS_DONG)
        if "\n".join(d.rstrip() for d in dong).rstrip() != text.rstrip():
            return {"ok": False, "co": "\n".join(dong)[:300]}
        await ev("window.__otlGonG.toast('🤖 Claude đã soạn nháp — đọc lại rồi tự bấm Enter để gửi', 'ok', 5000), 1")
        return {"ok": True}

    kq = await cdp_session(work, focus=True)
    if not kq.get("ok"):
        return f"Chưa chèn được đúng nội dung (so từng dòng). Ô nhập hiện có: «{kq.get('co', '')}»"
    return f"Đã soạn nháp vào ô nhập của «{ten}» ({text.count(chr(10)) + 1} dòng, CHƯA gửi). Chủ máy đọc lại rồi tự bấm Enter."


# ---------------- zalo_xuat: luu NHIEU tin ra file Markdown ----------------
XUAT_TOI_DA = 5000            # mac dinh moi cuoc
XUAT_TRAN = 50000             # tran cung
XUAT_ANH_TOI_DA = 500         # chi doi ra JPG chung nay anh moi nhat


def _thu_muc_xuat():
    try:
        with open(os.path.join(HERE, "cau-hinh.json"), encoding="utf-8-sig") as f:
            d = (json.load(f).get("xuat") or {}).get("thu_muc")
    except (OSError, ValueError):
        d = None
    return d or os.path.join(HERE, "Zalo-Xuat")


def _doc_ngay(s):
    try:
        return dt.datetime.strptime(str(s).strip(), "%d/%m/%Y")
    except ValueError:
        raise _Loi(f"Ngày «{s}» không đúng dạng dd/mm/yyyy (vd 01/01/2026)")


async def _xuat(ten, tu_ngay="01/01/2026", toi_da=XUAT_TOI_DA, kem_anh=True):
    ten = chon_ten(ten)
    toi_da = max(1, min(int(toi_da), XUAT_TRAN))
    kq = await cdp_eval(kho.js(kho.JS_DOC_CUOC, TEN=ten, TU=_tu_ms(tu_ngay), SO=toi_da), timeout=180)
    tin = kq["tin"]
    if not tin:
        return f"«{kq['ten']}» không có tin nào từ {tu_ngay}."
    os.makedirs(_thu_muc_xuat(), exist_ok=True)
    ten_file = re.sub(r'[\\/:*?"<>|]+', "_", kq["ten"]).strip() or "cuoc"
    duong = os.path.join(_thu_muc_xuat(), f"{dt.datetime.now():%y%m%d-%H%M}_{ten_file}.md")
    anh, ghi_anh = None, ""
    if kem_anh:
        chon = [t for t in tin if t.get("loai") == "anh"][-XUAT_ANH_TOI_DA:]
        anh = await asyncio.to_thread(kho.xuat_nhieu_anh, chon, kq["id"], duong[:-3] + "_anh")
        co = sum(1 for v in anh.values() if v)
        ghi_anh = f" Ảnh: {co} file, {len(anh) - co} không lấy được" + (f" (chỉ lấy {XUAT_ANH_TOI_DA} ảnh mới nhất)." if len(chon) == XUAT_ANH_TOI_DA else ".")
    lines = [f"# {kq['ten']}{' (nhóm)' if kq['nhom'] else ''}", "",
             f"Xuất lúc {dt.datetime.now():%d/%m/%Y %H:%M}: {len(tin)} tin, từ {tu_ngay}, tối đa {toi_da} tin.{ghi_anh}", ""]
    with open(duong, "w", encoding="utf-8") as f:
        f.write("\n".join(lines + kho.dong_tin(tin, anh)) + "\n")
    return (f"Đã lưu {len(tin)} tin của «{kq['ten']}» ({kho.gio(tin[0]['ms'], '%d/%m/%Y')} → {kho.gio(tin[-1]['ms'], '%d/%m/%Y')}) vào:\n"
            f"{duong}\n{ghi_anh.strip()} Đọc file này bằng công cụ đọc file.")


@mcp.tool()
async def zalo_xuat(ten: str, tu_ngay: str = "01/01/2026", toi_da: int = XUAT_TOI_DA, kem_anh: bool = True) -> str:
    """Lưu NHIỀU tin của cuộc `ten` ra file Markdown (mặc định 5000, trần 50000 tin mới nhất, từ `tu_ngay` dd/mm/yyyy), đọc ẩn,
    vài giây là xong. kem_anh=true đổi luôn ảnh ra JPG cạnh file. Trả về đường dẫn file."""
    return await _xuat(ten, tu_ngay, toi_da, kem_anh)


# Chay tay, khong can bat MCP:  python mcp_zalo.py <lenh> [tham so...]
LENH = {"danh-sach": zalo_danh_sach, "tin-moi": zalo_tin_moi, "doc": zalo_doc, "tim": zalo_tim,
        "chua-doc": zalo_chua_doc, "nhan": zalo_nhan, "--xuat": zalo_xuat, "xuat": zalo_xuat}


def _chay_tay(tham_so):
    """Tham số theo thứ tự của hàm, hoặc ten=gia_tri. Vd: doc "<ten cuoc>" 50 kem_anh=1"""
    import inspect
    import sys
    sys.stdout.reconfigure(encoding="utf-8")
    ham = LENH.get(tham_so[0])
    if not ham:
        print("Lệnh: " + ", ".join(LENH))
        return 2
    kieu = {k: type(v.default) if v.default is not v.empty else str for k, v in inspect.signature(ham).parameters.items()}
    con, dat = list(kieu), {}
    for a in tham_so[1:]:
        k, _, v = a.partition("=")
        if k not in kieu:
            k, v = next((x for x in con if x not in dat), None), a
        if k is None:
            print(f"Thừa tham số: {a}")
            return 2
        dat[k] = v.lower() in ("1", "true", "co", "có") if kieu[k] is bool else kieu[k](v)
    try:
        print(asyncio.run(ham(**dat)))
        return 0
    except _Loi as e:
        print("LỖI:", e)
        return 1


if __name__ == "__main__":
    import sys
    sys.exit(_chay_tay(sys.argv[1:])) if len(sys.argv) > 1 else mcp.run()
