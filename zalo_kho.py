# -*- coding: utf-8 -*-
"""Đọc ẨN tin Zalo từ kho tin trong trang (IndexedDB của app "Thành TCL"), viết 23/12/2026.

Không mở cuộc, không cuộn, không đụng giao diện -> người kia không thấy 'đã xem', chủ máy không bị giật màn hình.
Đọc qua hàm của chính trang Zalo (bảng Core.Message / Conversation) nên không cần khoá, không ghi gì vào kho.

Quyền: mọi hàm nhận SẴN tên đã qua danh sách cho phép (claude-doc.json); trang chỉ trả tin của đúng các tên đó.
"""
import concurrent.futures as cf
import datetime as dt
import glob
import json
import os
import re
import subprocess
import tempfile
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
NHAN_RIENG = ("<3", "Gia đình")          # lệnh quét nhiều cuộc bỏ qua các nhãn này
KHO_MAC_DINH = r"E:\Zalo-kho-TCL\ZaloDownloads"
THU_MUC_ANH_TAM = os.path.join(tempfile.gettempdir(), "zalo-anh")
KHONG_CUA_SO = 0x08000000                # CREATE_NO_WINDOW: ffmpeg không bật cửa sổ đen

# Phần dùng chung trong trang. Dò module theo hình dạng, không theo mã, để Zalo đổi bản vẫn tìm ra.
JS_NEN = r"""
const nz = s => String(s === undefined || s === null ? '' : s).replace(/\s+/g, ' ').trim();
const K = await (async () => {
  if (window.__otlKhoDoc) return window.__otlKhoDoc;
  let req = window.__otlReq;
  if (!req && window.webpackJsonp && window.webpackJsonp.push) {
    const id = 'otl-kho-doc-' + Date.now(), m = {};
    m[id] = (mod, ex, r) => { req = window.__otlReq = r; };
    window.webpackJsonp.push([[id], m, [[id]]]);
  }
  const k = {}, c = (req || {}).c || {};
  for (const i in c) {
    let d;
    try { d = c[i].exports && c[i].exports.default; } catch (e) { continue; }
    if (!d) continue;
    try {
      if (!k.core && typeof d.getInstance === 'function') {
        const x = (d.getInstance() || {}).Core;
        if (x && x.Message && typeof x.Message.getAll === 'function' && x.Conversation) k.core = x;
      }
      if (!k.ban && typeof d.getDName === 'function' && typeof d.getFriendsSync === 'function') k.ban = d;
      if (!k.nhom && typeof d.getDName === 'function' && typeof d.getGroupsListSync === 'function') k.nhom = d;
      if (!k.tat && typeof d.isMuted === 'function') k.tat = d;
    } catch (e) { /* module khác -> bỏ qua */ }
  }
  if (!k.core || !k.ban || !k.nhom) return null;
  window.__otlKhoDoc = k;
  return k;
})();
if (!K) return JSON.stringify({loi: 'Không tìm thấy kho tin trong Zalo (chưa đăng nhập / chưa nạp xong / Zalo vừa đổi bản)'});
const laNhom = id => /^g/.test(id);
const tenCuoc = id => nz(laNhom(id) ? K.nhom.getDName(id) : K.ban.getDName(id));
const cuocs = (await K.core.Conversation.getAll()).map(x => ({id: x.userId, nhom: laNhom(x.userId), nhanId: x.label, ten: tenCuoc(x.userId)}));
const nhans = {};
(await K.core.Label.getAll()).forEach(l => { nhans[l.id] = nz(l.text); });
cuocs.forEach(x => { x.nhan = nhans[x.nhanId] || ''; });
const theoTen = {};
cuocs.forEach(x => { if (x.ten) (theoTen[x.ten] = theoTen[x.ten] || []).push(x); });
// Đọc tối đa n tin mới nhất của một cuộc, gửi từ mốc `tu` (ms) trở đi; trả về mới -> cũ
const layTin = (id, tu, n) => K.core.Message.getAll(
  {from: [id, String(tu || 0), '0'], to: [id, '9999999999999', '99999999999999999999'], excludeFrom: false, excludeTo: false},
  {index: 'userId_sendDttm_msgId', direction: 'prev', limit: n});
const thamSo = m => { try { return (typeof m.params === 'string' ? JSON.parse(m.params) : m.params) || {}; } catch (e) { return {}; } };
const dai = s => { s = Math.round(+s || 0); return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0'); };
const link = ds => [...new Set(ds.filter(u => typeof u === 'string' && /^https?:/.test(u)))];
// Đổi @tên gốc thành @biệt danh chủ máy đặt, như Zalo hiện trên màn hình (thay từ cuối lên để không lệch vị trí)
function nhacTen(chu, ds) {
  (Array.isArray(ds) ? ds.slice() : []).sort((a, b) => b.pos - a.pos).forEach(d => {
    const ten = nz(K.ban.getDName(String(d.uid)));
    if (ten && chu[d.pos] === '@') chu = chu.slice(0, d.pos) + '@' + ten + chu.slice(d.pos + d.len);
  });
  return chu;
}
function gonTin(t) {
  const m = t.message, o = (m && typeof m === 'object') ? m : {}, p = thamSo(o), r = {id: String(t.cliMsgId || ''), ms: +t.sendDttm};
  const uid = String(t.fromUid || '');
  r.uid = uid;
  r.ai = uid === '0' ? 'Bạn' : (nz(K.ban.getDName(uid)) || nz(t.dName) || '(?)');
  const chu = nz(o.title), mo = nz(o.description || o.desc);
  switch (t.msgType) {
    case 1: r.nd = nhacTen(typeof m === 'string' ? m : String(o.title || ''), t.mentions); break;
    case 2: r.loai = 'anh'; r.nd = '[Hình ảnh]' + (chu || mo ? ' ' + (chu || mo) : ''); r.link = link([p.hd, o.hdUrl, o.oriUrl, o.normalUrl]); break;
    case 3: r.nd = '[Tin thoại ' + dai(p.duration > 1000 ? p.duration / 1000 : p.duration) + ']'; break;
    case 4: r.nd = '[Sticker]'; break;
    case 7: r.nd = '[Ảnh động]'; break;
    case 17: r.nd = '[Vị trí] ' + [chu, mo].filter(Boolean).join(', ') + (o.lat ? ' (' + o.lat + ', ' + o.lo + ')' : ''); break;
    case 18: r.loai = 'video'; r.nd = '[Video]' + (chu || mo ? ' ' + (chu || mo) : ''); break;
    case 19: r.loai = 'tep'; r.ten = o.title || ''; r.md5 = String(p.checksum || '').toLowerCase(); r.co = +p.fileSize || 0; r.nd = '[Tệp] ' + r.ten; break;
    case 20: r.nd = '[Tin đã thu hồi]'; break;
    case 23: r.nd = '[Thư mục] ' + chu; break;
    case 26: r.nd = '[Bình chọn] ' + (chu || nz(p.question)); break;
    case -4: r.ai = 'Hệ thống'; r.nd = nz(m); break;
    case -1909: r.ai = 'Hệ thống'; r.nd = chu; break;
    case 6:
      if (p.callId) r.nd = '[Cuộc gọi' + (+p.calltype === 1 ? ' video' : '') + (+p.duration ? ' ' + dai(p.duration) : ' nhỡ') + ']';
      else { const h = nz(o.href); r.nd = (chu || h) + (h && !chu.includes(h) ? ' ' + h : '') + (mo && mo !== chu && mo !== h ? ' — ' + mo.slice(0, 200) : ''); }
      break;
    default: r.nd = '[' + (nz(p.notifyTxt) || chu || mo || 'Tin loại ' + t.msgType) + ']';
  }
  if (t.quote) r.q = nz(t.quote.fromD) + ': ' + (nz(t.quote.msg) || '[ảnh/tệp]').slice(0, 160);
  if (t.status === -2) r.nd += ' [GỬI LỖI]';
  return r;
}
// Danh sách cho phép ghi theo TÊN; người ngoài đặt được tên nhóm nên trùng tên là từ chối, không đoán
function timCuoc(ten) {
  const ds = theoTen[nz(ten)] || [];
  if (ds.length === 1) return ds[0];
  if (ds.length > 1) return {loi: 'Có ' + ds.length + ' cuộc trùng tên «' + ten + '» — không rõ cuộc nào được phép. Chủ máy đặt tên/biệt danh khác nhau rồi gọi lại.'};
  const goc = nz(ten).split(',')[0].toLowerCase();
  const giong = cuocs.filter(x => !__RIENG__.includes(x.nhan) && x.ten.toLowerCase().startsWith(goc)).slice(0, 3).map(x => '«' + x.ten + '»');
  return {loi: 'Không còn cuộc nào tên «' + ten + '»' + (giong.length ? '. Có thể đã đổi tên thành ' + giong.join(' / ') + ' — chủ máy mở cuộc đó bấm lại 🤖.' : ' (đã xoá hoặc đổi tên).')};
}
""".replace("__RIENG__", json.dumps(NHAN_RIENG))


def js(than, **bien):
    """Ghép phần nền + thân lệnh; `bien` thành hằng JS (đi qua JSON nên không chèn được mã)."""
    khai = "".join(f"const {k} = {json.dumps(v)};\n" for k, v in bien.items())
    return "(async () => {" + khai + JS_NEN + than + "})()"


# Vài tin cuối của từng cuộc được phép (bỏ dòng hệ thống)
JS_DANH_SACH = r"""
const un = {}; (await K.core.UnreadConv.getAll()).forEach(u => { un[u.convId] = u.smsUnreadCount || 0; });
const ra = await Promise.all(TEN.map(async ten => {
  const c = timCuoc(ten); if (c.loi) return {ten, loi: c.loi};
  const l = (await layTin(c.id, 0, 5)).filter(t => t.msgType !== -4 && t.msgType !== -1909);
  return {ten: c.ten, nhom: c.nhom, chua: un[c.id] || 0, cuoi: l.length ? gonTin(l[0]) : null};
}));
return JSON.stringify(ra);"""

JS_DOC_CUOC = r"""
const c = timCuoc(TEN); if (c.loi) return JSON.stringify({loi: c.loi});
const l = (await layTin(c.id, TU, SO)).reverse().map(gonTin);
return JSON.stringify({ten: c.ten, nhom: c.nhom, id: c.id, tin: l});"""

JS_TIN_MOI = r"""
const mat = [], ra = [];
let rieng = 0;
await Promise.all(TEN.map(async ten => {
  const c = timCuoc(ten); if (c.loi) { mat.push(ten); return; }
  const l = await layTin(c.id, TU, MOI_CUOC + 1); if (!l.length) return;
  if (RIENG.includes(c.nhan)) { rieng++; return; }
  ra.push({ten: c.ten, nhom: c.nhom, id: c.id, con: l.length > MOI_CUOC, tin: l.slice(0, MOI_CUOC).reverse().map(gonTin)});
}));
return JSON.stringify({ra, mat, rieng});"""

# Bỏ dấu ở cả hai phía để gõ "xe nang" vẫn ra "xe nâng"
JS_TIM = r"""
const tr = s => String(s).normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/đ/g, 'd').replace(/Đ/g, 'D').toLowerCase();
const tu = tr(CHU).split(/\s+/).filter(Boolean), ra = [];
let quet = 0;
for (let i = 0; i < TEN.length; i += 8) await Promise.all(TEN.slice(i, i + 8).map(async ten => {
  const c = timCuoc(ten); if (c.loi || (MOT !== true && RIENG.includes(c.nhan))) return;
  for (const t of await layTin(c.id, TU, 20000)) {
    quet++;
    const g = gonTin(t), s = tr(g.nd);
    if (tu.every(x => s.includes(x))) { g.cuoc = c.ten; ra.push(g); }
  }
}));
ra.sort((a, b) => b.ms - a.ms);
return JSON.stringify({quet, tong: ra.length, tin: ra.slice(0, SO)});"""

JS_NHAN = "return JSON.stringify(cuocs.filter(x => x.ten).map(x => ({ten: x.ten, nhan: x.nhan, nhom: x.nhom})));"

JS_CHUA_DOC = r"""
const un = (await K.core.UnreadConv.getAll()).filter(u => u.smsUnreadCount > 0), theoId = {};
cuocs.forEach(x => { theoId[x.id] = x; });
return JSON.stringify(un.filter(u => theoId[u.convId] && theoId[u.convId].ten).map(u => {
  const c = theoId[u.convId];
  let tat = false; try { tat = !!K.tat.isMuted(c.id); } catch (e) { /* không rõ -> coi như đang bật */ }
  return {ten: c.ten, nhan: c.nhan, nhom: c.nhom, so: u.smsUnreadCount, ms: +u.lastProcessMsgTime || 0, tat};
}).sort((a, b) => b.ms - a.ms));"""


def bo_dau(s):
    s = unicodedata.normalize("NFD", str(s).replace("đ", "d").replace("Đ", "D"))
    return re.sub(r"\s+", " ", "".join(c for c in s if not unicodedata.combining(c))).strip().lower()


# ---------------- Tệp và ảnh đã lưu trên máy ----------------
def _doc_dong(ten_file):
    try:
        with open(os.path.join(HERE, "web", ten_file), encoding="utf-8-sig") as f:
            return [d.strip() for d in f if d.strip() and not d.lstrip().startswith("#")]
    except OSError:
        return []


def kho_luu():
    """Thư mục app Thành TCL tự lưu tệp/ảnh (dòng 'luu ...' trong kho-tu-luu.txt)."""
    return next((d[4:].strip() for d in _doc_dong("kho-tu-luu.txt") if d.startswith("luu ")), KHO_MAC_DINH)


def tim_tep(tin):
    """Đường dẫn tệp trong kho theo MD5; chưa có thì None."""
    md5 = tin.get("md5", "")
    if not re.fullmatch(r"[0-9a-f]{32}", md5):
        return None
    ds = [f for f in glob.glob(os.path.join(kho_luu(), "file", md5, "*")) if os.path.isfile(f)]
    return ds[0] if ds else None


class TimAnh:
    """Tìm ảnh của tin trong các kho trên máy (tên file bắt đầu bằng mã tin). Mỗi thư mục chỉ liệt kê một lần."""

    def __init__(self, id_cuoc):
        goc = [kho_luu()] + [g for g in _doc_dong("kho-anh-cu.txt") if g != kho_luu()]
        self._muc = {}
        for g in reversed(goc):                                  # kho đứng trước ghi sau -> được ưu tiên
            for con in ("richThumb", "Cache", "picture"):        # ảnh nhỏ trước, ảnh gốc ghi đè sau
                thu_muc = os.path.join(g, "resource", id_cuoc, con)
                try:
                    ten = os.listdir(thu_muc)
                except OSError:
                    continue
                for t in ten:
                    m = re.match(r"(\d{13})_", t)
                    if m:
                        self._muc[m.group(1)] = os.path.join(thu_muc, t)

    def tim(self, tin):
        return self._muc.get(tin["id"])


def xuat_anh(tin, nguon, thu_muc):
    """Đổi một ảnh ra JPG trong `thu_muc`: lấy từ kho trên máy, không có thì tải từ link trong tin. Hỏng -> None."""
    ten = f"{dt.datetime.fromtimestamp(tin['ms'] / 1000):%y%m%d-%H%M%S}_{re.sub(r'[^0-9]', '', tin['id']) or tin['ms']}.jpg"
    dich = os.path.join(thu_muc, ten)
    if os.path.isfile(dich) and os.path.getsize(dich):
        return dich
    for vao in ([nguon] if nguon else []) + list(tin.get("link") or [])[:2]:
        tam = f"{dich}.{os.getpid()}.tmp.jpg"
        try:
            kq = subprocess.run(["ffmpeg", "-v", "error", "-nostdin", "-y", "-i", vao, "-frames:v", "1", "-q:v", "2", tam],
                                capture_output=True, timeout=25, creationflags=KHONG_CUA_SO)
        except (OSError, subprocess.TimeoutExpired):
            kq = None
        if kq and kq.returncode == 0 and os.path.isfile(tam) and os.path.getsize(tam):
            os.replace(tam, dich)
            return dich
        if os.path.isfile(tam):
            os.remove(tam)
    return None


def xuat_nhieu_anh(cac_tin, id_cuoc, thu_muc):
    """{mã tin: đường dẫn JPG hoặc None}, chạy 8 ảnh một lúc."""
    anh = [t for t in cac_tin if t.get("loai") == "anh"]
    if not anh:
        return {}
    os.makedirs(thu_muc, exist_ok=True)
    kho = TimAnh(id_cuoc)
    with cf.ThreadPoolExecutor(8) as bo:
        return dict(zip([t["id"] for t in anh], bo.map(lambda t: xuat_anh(t, kho.tim(t), thu_muc), anh)))


# ---------------- Trình bày ----------------
def gio(ms, kieu="%H:%M"):
    return dt.datetime.fromtimestamp(ms / 1000).strftime(kieu)


def noi_dung(t):
    s = f"[trả lời {t['q']}] " if t.get("q") else ""
    s += t["nd"]
    if t.get("loai") == "tep":
        s += f" ({t['co'] / 1024:.0f} KB)" if t.get("co") else ""
        f = tim_tep(t)
        s += f" → {f}" if f else " (chưa có trên máy)"
    return s


def dong_tin(cac_tin, anh=None):
    """Các dòng 'giờ người: nội dung', chèn mốc ngày. `anh` = {mã tin: đường dẫn JPG} nếu đã xuất ảnh."""
    ra, ngay = [], None
    for t in cac_tin:
        d = gio(t["ms"], "%d/%m/%Y")
        if d != ngay:
            ngay = d
            ra.append(f"--- {d} ---")
        s = f"{gio(t['ms'])} {t['ai']}: {noi_dung(t)}"
        if anh is not None and t.get("loai") == "anh":
            s += f" → {anh.get(t['id'])}" if anh.get(t["id"]) else " (không lấy được, máy chủ Zalo đã xoá)"
        ra.append(s)
    return ra
