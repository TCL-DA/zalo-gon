// 60-kho-tep: het "File khong ton tai". May chu Zalo xoa file/anh/video sau ~14 ngay, Zalo Web chi giu link.
//   1. TU LUU: moi phut hoi kho tin (IndexedDB, chi muc loai tin + gio gui) co file/anh/video moi khong -> gui link cho app
//      tai ve kho cua may (web/app/src/kho_tep/luu.rs). Lan dau gui ca 15 ngay; app tu bo qua cai da co.
//      Anh/video da luu thi 40-anh-cu.js tu hien khi may chu xoa.
//   2. MO LAI: o file bao "khong ton tai" -> hoi app co ban trung MD5 tren may khong -> co thi bam la mo
//      (Ctrl+bam = mo thu muc chua file).
(function () {
  if (window.__otlKhoTep) return;  // nguoi canh chen lai mod -> khong chay hai lan
  if (!window.ipc || !window.ipc.postMessage) return;  // khong phai app thanh-tcl.exe
  var tt = { ok: false, gui: 0, lan: 0, co: 0, khong: 0, loi: null };
  window.__otlKhoTep = tt;

  // ---------- 1. Tu luu ----------
  var NGAY = 864e5, SO_NGAY = 15, NHIP = 60e3, GUI_LAI = 6 * 36e5, LUI = 2 * 36e5;
  var MOI_GOI = 200, GIOI_HAN = 20000;
  var LOAI = [[19, 'f'], [18, 'v'], [2, 'a']];  // MSG_FILE, MSG_VIDEO, MSG_PHOTO (file truoc, anh nhieu nhat lam sau)
  var daGui = {}, guiHet = 0;

  function layReq() {
    if (window.__otlReq) return window.__otlReq;
    if (!window.webpackJsonp || !window.webpackJsonp.push) return null;
    var id = 'otl-kho-tep-' + Date.now(), m = {};
    m[id] = function (mod, ex, req) { window.__otlReq = req; };
    try { window.webpackJsonp.push([[id], m, [[id]]]); } catch (e) { return null; }
    return window.__otlReq || null;
  }

  var bang = null;
  function bangTin() {
    if (bang) return bang;
    var c = (layReq() || {}).c;
    for (var k in c || {}) {  // do theo hinh dang: ban Zalo moi doi ma module van tim ra
      try {
        var d = c[k].exports && c[k].exports.default;
        if (!d || typeof d.getInstance !== 'function') continue;
        var core = (d.getInstance() || {}).Core;
        if (core && core.Message && typeof core.Message.getAll === 'function') { bang = core.Message; return bang; }
      } catch (e) { /* module khac -> bo qua */ }
    }
    return null;
  }

  function thamSo(m) {
    try { return (typeof m.params === 'string' ? JSON.parse(m.params) : m.params) || {}; } catch (e) { return {}; }
  }
  function sach(s) { return String(s === undefined || s === null ? '' : s).replace(/[\t\r\n]+/g, ' '); }

  // Dang dong: xem Viec::doc trong luu.rs
  function dongCua(kieu, tin) {
    var m = tin.message;
    if (!m || typeof m !== 'object' || !tin.cliMsgId || !tin.toUid) return '';
    var p = thamSo(m);
    var link = kieu === 'a' ? [p.hd, m.hdUrl, m.oriUrl, m.normalUrl] : [m.href, m.oriUrl];
    link = link.filter(function (u, i) { return typeof u === 'string' && /^https:/.test(u) && link.indexOf(u) === i; });
    if (!link.length) return '';
    return [kieu, tin.toUid, tin.cliMsgId, tin.fromUid || '0', p.checksum || '', p.fileSize || 0, m.title || ''].concat(link).map(sach).join('\t');
  }

  function guiMoi(b) {
    var bayGio = Date.now(), dayDu = bayGio - guiHet > GUI_LAI;
    if (dayDu) { daGui = {}; guiHet = bayGio; }
    // moi lan chi nhin lai vai gio (tin dong bo tre tu dien thoai); 6 gio mot lan nhin lai ca 15 ngay
    var tu = String(bayGio - (dayDu ? SO_NGAY * NGAY : LUI));
    return LOAI.reduce(function (truoc, l) {
      return truoc.then(function () {
        return b.getAll({ from: [l[0], tu], to: [l[0], '9999999999999'], excludeFrom: false, excludeTo: false },
          { index: 'msgType_sendDttm', direction: 'next', limit: GIOI_HAN });  // cu truoc: sap bi xoa truoc
      }).then(function (ds) {
        var dong = [];
        ds.forEach(function (t) {
          var khoa = t.toUid + '/' + t.cliMsgId;
          if (daGui[khoa]) return;
          daGui[khoa] = 1;
          var d = dongCua(l[1], t);
          if (d) dong.push(d);
        });
        for (var i = 0; i < dong.length; i += MOI_GOI) window.ipc.postMessage('otl-luu:' + dong.slice(i, i + MOI_GOI).join('\n'));
        tt.gui += dong.length;
      });
    }, Promise.resolve());
  }

  function nhip() {
    tt.lan++;
    var b = bangTin();
    if (!b) { setTimeout(nhip, tt.lan < 60 ? 2e3 : NHIP); return; }  // chua dang nhap / chua nap xong
    guiMoi(b).then(function () { tt.ok = true; tt.loi = null; }, function (e) {
      guiHet = 0;  // lan sau gui lai day du
      tt.loi = String((e && (e.message || e.name)) || e);
      console.error('[otl] 60-kho-tep: khong doc duoc kho tin', e);
    }).then(function () { setTimeout(nhip, NHIP); });
  }
  setTimeout(nhip, 5e3);

  // ---------- 2. Mo lai file da mat ----------
  var DA = 'data-otl-tep', KHOA = 'data-otl-tep-khoa';
  var O_FILE = '.file-message__container, .cb-info-file-item, .media-item.library-media';
  var css = document.createElement('style');
  css.textContent =
    '[' + DA + '="co"]{cursor:pointer}' +
    '[' + DA + '="co"] .cloud-status.none>*{display:none!important}' +
    '[' + DA + '="co"] .cloud-status.none:after{content:"Có trên máy, bấm để mở"}';
  (document.head || document.documentElement).appendChild(css);

  function tinCua(el) {
    var k = Object.keys(el).find(function (x) { return x.indexOf('__reactInternalInstance') === 0 || x.indexOf('__reactFiber') === 0; });
    for (var f = k && el[k], i = 0; f && i < 30; i++, f = f.return) {
      var p = f.memoizedProps;
      if (!p || typeof p !== 'object') continue;
      var ds = [p.message, p.item, p.data, p.media, p.file, p.msg];
      for (var j = 0; j < ds.length; j++) {
        var t = ds[j];
        if (t && typeof t === 'object' && t.message && typeof t.message === 'object' && t.message.params && t.cliMsgId) return t;
      }
    }
    return null;
  }
  function khoaCua(el) {
    var t = tinCua(el);
    if (!t) return '';
    var p = thamSo(t.message), md5 = String(p.checksum || '').toLowerCase();
    return (/^[0-9a-f]{32}$/.test(md5) ? md5 : 'tin' + t.cliMsgId) + '/' + (parseInt(p.fileSize, 10) || 0);
  }

  function hoi(el, khoa) {
    el.setAttribute(DA, 'cho'); el.setAttribute(KHOA, khoa);
    var im = new Image();
    var xong = function (co) {
      if (el.getAttribute(KHOA) !== khoa) return;  // o da doi sang tin khac
      el.setAttribute(DA, co ? 'co' : 'khong');
      tt[co ? 'co' : 'khong']++;
    };
    im.onload = function () { xong(true); };
    im.onerror = function () { xong(false); };
    im.src = 'https://otlanh.localhost/t/' + khoa + '?l=' + Date.now();
  }

  function quet() {
    hen = 0;
    var ds = document.querySelectorAll(O_FILE);
    for (var i = 0; i < ds.length; i++) {
      var el = ds[i], mat = !!el.querySelector('.cloud-status.none');
      if (!mat) { if (el.hasAttribute(DA)) { el.removeAttribute(DA); el.removeAttribute(KHOA); } continue; }
      var khoa = khoaCua(el);
      if (khoa && khoa !== el.getAttribute(KHOA)) hoi(el, khoa);  // danh sach ao tai su dung o -> so lai khoa
    }
  }
  var hen = 0;
  function henQuet() { if (!hen) hen = setTimeout(quet, 80); }

  document.addEventListener('click', function (e) {
    var el = e.target && e.target.closest && e.target.closest('[' + DA + '="co"]');
    if (!el) return;
    e.preventDefault(); e.stopPropagation();
    window.ipc.postMessage((e.ctrlKey ? 'otl-mo-thu-muc:' : 'otl-mo-tep:') + el.getAttribute(KHOA));
  }, true);

  function batDau() {
    new MutationObserver(henQuet).observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['class'] });
    quet();
  }
  if (document.body) batDau(); else document.addEventListener('DOMContentLoaded', batDau);
})();
