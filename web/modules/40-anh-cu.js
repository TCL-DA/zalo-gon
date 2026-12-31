// 40-anh-cu: anh/video Zalo khong hien duoc tu may chu -> lay tu KHO CUC BO chep tu Zalo PC, qua giao thuc rieng cua app:
//   https://otlanh.localhost/a/<ma cuoc>/<cliMsgId>?k=<ma phu>&m=<msgId>   anh (JXL doi ra JPEG; thieu ban goc thi lay
//                                                                          ban HD/vua/nho trong Cache)
//   https://otlanh.localhost/v/<ma cuoc>/<cliMsgId>?k=<ma phu>              video MP4 (co tua)
// (web/app/src/kho_cu). Ba loai o:
//   .image-failure  "Anh khong ton tai": data-element-id = "<cliMsgId>.<nguoi gui>.<ma cuoc>-<NOI>" (nhom: "g" dau)
//   .lqip.-expired  o het han trong kho Anh/Video + album: ma lay tu props React; icon VideoFailed = video
//   .img-center-box o anh binh thuong CHUA CO ANH: lay kho NGAY, song song voi Zalo (anh da xoa thi Zalo thu lai nhieu
//                   giay moi bao het han; may chu loi 504 thi de trong mai). Anh cua Zalo ve -> go lop cua minh.
// Zalo TAI SU DUNG o khi luot (danh sach ao): moi o ghi kem ma tin (data-otl-khoa); ma doi -> go anh cu, xu ly lai.
// Kho khong co -> giu nguyen o cua Zalo. Bam -> xem to / phat video (Esc / bam ra ngoai de dong).
(function () {
  if (window.__otlAnhCu) return;  // nguoi canh chen lai mod -> khong gan hai lan
  var GOC = 'https://otlanh.localhost/';
  var DA = 'data-otl-anh-cu', KHOA = 'data-otl-khoa';
  var LOI = '.image-failure, .lqip.\\-expired';
  var O_NHO = 160;     // o hep hon chung nay (px) -> xin anh thu nho (n=1), bam moi tai ban day du
  var dem = { co: 0, khong: 0, cham: 0, tra: 0 };
  window.__otlAnhCu = dem;

  var css = document.createElement('style');
  css.textContent =
    '[' + DA + '="co"]{position:relative}' +
    '[' + DA + '="co"]:not([data-otl-cham])>:not(.otl-anh-cu):not(.otl-phat){visibility:hidden}' +
    '.otl-anh-cu{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;cursor:zoom-in;border-radius:inherit;background:#111;z-index:1}' +
    '.otl-phat{position:absolute;left:50%;top:50%;width:34px;height:34px;margin:-17px 0 0 -17px;border-radius:50%;' +
    'background:rgba(0,0,0,.55);pointer-events:none;z-index:2}' +
    '.otl-phat:after{content:"";position:absolute;left:13px;top:9px;border-style:solid;border-width:8px 0 8px 12px;' +
    'border-color:transparent transparent transparent #fff}' +
    '.otl-anh-cu-to{position:fixed;inset:0;z-index:2147483000;background:rgba(0,0,0,.86);display:flex;' +
    'align-items:center;justify-content:center;cursor:zoom-out}' +
    '.otl-anh-cu-to img,.otl-anh-cu-to video{max-width:94vw;max-height:94vh;object-fit:contain;box-shadow:0 0 24px rgba(0,0,0,.6)}';
  (document.head || document.documentElement).appendChild(css);

  // Tin nhan trong props React (msgId, cliMsgId, fromUid, toUid, userId)
  function layTin(el) {
    var k = Object.keys(el).find(function (x) { return x.indexOf('__reactInternalInstance') === 0 || x.indexOf('__reactFiber') === 0; });
    var f = k && el[k];
    for (var i = 0; f && i < 50; i++, f = f.return) {
      var p = f.memoizedProps;
      var m = p && (p.message || p.msg || p.data || p.item || p.media);
      if (m && typeof m === 'object' && (m.cliMsgId || m.msgId)) return m;
    }
    return null;
  }

  // -> { cli, cuoc, phu, msg } hoac null. Anh minh gui: nguoi gui = "0" -> ma cuoc la nguoi nhan / userId.
  function layMa(el) {
    var tin = layTin(el) || {};
    var msg = String(tin.msgId || '').split('_')[0];
    var id = /^(\d+)\.(\d+)\.(g?\d+)-([A-Z_]+)/.exec(el.getAttribute('data-element-id') || '');
    if (id) return /LINK_PREVIEW/.test(id[4]) ? null : { cli: id[1], cuoc: id[3], phu: id[2], msg: msg };
    var cli = String(tin.cliMsgId || ''), tu = String(tin.fromUid || ''), toi = String(tin.toUid || '');
    var cuoc = String(tin.userId || '') || (/^g/.test(toi) || tu === '0' ? toi : tu);
    if (!/^\d+$/.test(cli) || !/^g?\d+$/.test(cuoc)) return null;
    return { cli: cli, cuoc: cuoc, phu: /^\d+$/.test(tu) ? tu : '0', msg: msg };
  }
  function khoaCua(ma) { return ma ? ma.cuoc + '/' + ma.cli : ''; }

  function xemTo(src, video) {
    var nen = document.createElement('div');
    nen.className = 'otl-anh-cu-to';
    var vat = document.createElement(video ? 'video' : 'img');
    vat.src = src;
    if (video) { vat.controls = true; vat.autoplay = true; vat.addEventListener('click', function (e) { e.stopPropagation(); }); }
    nen.appendChild(vat);
    function dong() { if (video) vat.pause(); nen.remove(); document.removeEventListener('keydown', phim, true); }
    function phim(e) { if (e.key === 'Escape') { e.stopPropagation(); dong(); } }
    nen.addEventListener('click', dong);
    document.addEventListener('keydown', phim, true);
    document.body.appendChild(nen);
  }

  // Go anh/nut cua minh + dau -> o tro ve nhu Zalo ve (o bi tai su dung cho tin khac)
  function go(el) {
    var ds = el.querySelectorAll(':scope > .otl-anh-cu, :scope > .otl-phat');
    for (var i = 0; i < ds.length; i++) ds[i].remove();
    el.removeAttribute(DA); el.removeAttribute(KHOA); el.removeAttribute('data-otl-cham');
    var long = el.querySelectorAll('[' + DA + '="trong"]');  // o loi long ben trong -> duoc xet lai
    for (var j = 0; j < long.length; j++) long[j].removeAttribute(DA);
    dem.tra++;
  }

  function gan(el, khoa, vat, video, mo) {
    if (!el.isConnected || el.getAttribute(KHOA) !== khoa) return;  // o da doi sang tin khac trong luc tai
    vat.className = 'otl-anh-cu';
    // Chan click cua Zalo (thong bao "khong ton tai") -> mo ban trong kho
    vat.addEventListener('click', function (e) { e.preventDefault(); e.stopPropagation(); xemTo(mo, video); }, true);
    el.appendChild(vat);
    if (video) { var nut = document.createElement('div'); nut.className = 'otl-phat'; el.appendChild(nut); }
    el.setAttribute(DA, 'co');
    dem.co++;
  }

  function xuLy(el, cham) {
    var ma = layMa(el);
    if (!ma) { el.setAttribute(DA, 'la'); return; }
    var khoa = khoaCua(ma);
    el.setAttribute(DA, 'cho'); el.setAttribute(KHOA, khoa);
    if (cham) { el.setAttribute('data-otl-cham', ''); dem.cham++; }
    var video = !!el.querySelector('[class*=VideoFailed]');
    var duoi = ma.cuoc + '/' + ma.cli + '?k=' + ma.phu + (/^\d+$/.test(ma.msg) ? '&m=' + ma.msg : '');
    var anh = GOC + 'a/' + duoi, phim = GOC + 'v/' + duoi;
    var nho = el.getBoundingClientRect().width <= O_NHO ? '&n=1' : '';
    var khong = function () { if (el.getAttribute(KHOA) === khoa) { el.setAttribute(DA, 'khong'); dem.khong++; } };
    var im = new Image();
    im.decoding = 'async';
    im.onload = function () { gan(el, khoa, im, video, video ? phim : anh); };
    im.onerror = function () {
      if (!video) { khong(); return; }
      // video khong co anh nho -> dung khung dau cua video lam anh
      var v = document.createElement('video');
      v.muted = true; v.preload = 'metadata';
      v.onloadeddata = function () { gan(el, khoa, v, true, phim); };
      v.onerror = khong;
      v.src = phim + '#t=0.1';
    };
    im.src = anh + nho;
  }

  // Anh cua chinh Zalo trong o da hien xong
  function zaloCoAnh(el) {
    return Array.prototype.some.call(el.querySelectorAll('img:not(.otl-anh-cu)'), function (im) { return im.complete && im.naturalWidth > 20; });
  }

  // O da xu ly: con dung tin cu khong? (Zalo tai su dung o khi luot)
  function kiemLai() {
    var ds = document.querySelectorAll('[' + KHOA + ']');
    for (var i = 0; i < ds.length; i++) {
      var el = ds[i], cham = el.hasAttribute('data-otl-cham');
      var conLoi = cham ? !zaloCoAnh(el) : el.matches(LOI);
      if (!conLoi || khoaCua(layMa(el)) !== el.getAttribute(KHOA)) go(el);
    }
    // o "la" (khong ma) / "trong" ma da doi loai -> cho xu ly lai
    var la = document.querySelectorAll('[' + DA + '="la"]:not(' + LOI + '), [' + DA + '="trong"]:not(' + LOI + ')');
    for (var j = 0; j < la.length; j++) la[j].removeAttribute(DA);
  }

  function quetLoi() {
    var ds = document.querySelectorAll('.image-failure:not([' + DA + ']), .lqip.\\-expired:not([' + DA + '])');
    for (var i = 0; i < ds.length; i++) {
      // o loi long nhau (lqip trong image-failure) -> chi xu ly o ngoai cung
      var cha = ds[i].parentElement && ds[i].parentElement.closest('[' + DA + ']');
      if (cha) ds[i].setAttribute(DA, 'trong'); else xuLy(ds[i], false);
    }
  }

  // O anh thuong chua co anh -> lay kho ngay (khong co trong kho thi Zalo van tai nhu cu)
  function quetTrong() {
    // video trong chat (video-message__v) de Zalo tu phat, khong phu anh len
    var ds = document.querySelectorAll('.img-center-box:not([' + DA + ']):not(.video-message__v)');
    for (var i = 0; i < ds.length; i++) {
      var el = ds[i];
      if (!zaloCoAnh(el) && !el.closest(LOI) && el.getBoundingClientRect().width > 30) xuLy(el, true);
    }
  }

  var hen = 0;
  function quet() { hen = 0; kiemLai(); quetLoi(); quetTrong(); }
  function henQuet() { if (!hen) hen = setTimeout(quet, 30); }
  function batDau() {
    new MutationObserver(henQuet)
      .observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['class', 'data-element-id'] });
    // anh Zalo tai xong khong doi DOM -> nghe su kien load (pha capture) de go lop cua minh
    document.addEventListener('load', function (e) {
      if (e.target && e.target.tagName === 'IMG' && !e.target.classList.contains('otl-anh-cu')) henQuet();
    }, true);
    quet();
  }
  if (document.body) batDau(); else document.addEventListener('DOMContentLoaded', batDau);
})();
