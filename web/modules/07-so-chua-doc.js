// 07-so-chua-doc: dua SO TIN CHUA DOC len icon thanh tac vu (nhu Zalo PC).
// Zalo PC lay so tu UnreadDataManager (module "QPNp" GlobalResolver): total.smsUnreadNomute = tin chua doc
// cua cac cuoc KHONG tat thong bao, roi ve len icon. Ban web khong lam viec do ($zapp khong co
// updateBadgeCount) -> module nay doc cung so do, gui ve app thanh-tcl.exe qua window.ipc.postMessage,
// app ve vong do co so len icon thanh tac vu.
(function () {
  var BAN = 1;
  if (window.__otlSoChuaDoc && window.__otlSoChuaDoc.ban >= BAN) return;
  if (window.__otlSoChuaDoc) clearInterval(window.__otlSoChuaDoc.timer);

  var daGui = -1;

  function layReq() {
    if (window.__otlReq) return window.__otlReq;
    if (!window.webpackJsonp || !window.webpackJsonp.push) return null;
    var id = 'otl-so-chua-doc-' + Date.now();
    var m = {};
    m[id] = function (mod, ex, req) { window.__otlReq = req; };
    try { window.webpackJsonp.push([[id], m, [[id]]]); } catch (e) { return null; }
    return window.__otlReq || null;
  }

  function timBoDem() {
    var c = layReq();
    c = c && c.c;
    if (!c) return null;
    var g = c.QPNp && c.QPNp.exports && c.QPNp.exports.GlobalResolver;
    if (g && g.UnreadDataManager) return g.UnreadDataManager;
    for (var k in c) {  // ban Zalo moi doi ma module -> do theo ten
      try {
        var r = c[k].exports && c[k].exports.GlobalResolver;
        if (r && r.UnreadDataManager) return r.UnreadDataManager;
      } catch (e) { /* module loi exports -> bo qua */ }
    }
    return null;
  }

  function gui(n) {
    if (n === daGui) return;
    if (!window.ipc || !window.ipc.postMessage) return;  // mo trong Chrome thuong -> khong co app de bao
    window.ipc.postMessage('otl-so-chua-doc:' + n);
    daGui = n;
  }

  function capNhat() {
    var bd = timBoDem();
    if (!bd) return;
    var t = bd.total;
    var n = t && typeof t.smsUnreadNomute === 'number' ? t.smsUnreadNomute : 0;
    gui(Math.max(0, n | 0));
  }

  // Bo dem chi co sau khi dang nhap + dong bo -> hoi deu 2 s (nhe: doc 1 so), doi so moi gui.
  var timer = setInterval(capNhat, 2000);
  capNhat();
  window.__otlSoChuaDoc = { ban: BAN, timer: timer, capNhat: capNhat, guiLai: function () { daGui = -1; capNhat(); } };
})();
