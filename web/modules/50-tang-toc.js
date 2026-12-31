// 50-tang-toc: tang toc tai + giai ma anh tren Zalo Web (Thanh TCL). Zalo de cau hinh rat de dat cho may yeu:
//   image_loader.queue_config.max_jxl_dec_tasks = 1  -> giai ma anh JXL TUNG ANH MOT (nut that chinh khi luot)
//   newFile.webDownloadWorkers = 1 manual + 1 dev    -> 2 luong zd-worker (WASM) cho tai/giai ma
//   memory_cache_config 50 anh / 25 MB, webDiskCacheConfig bo qua anh > 512 KB -> luot lai = tai + giai ma lai
// Do 15/12/2026 tren may nay (16 anh JXL 4,2 MB): tung anh 1,93 s -> 8 luong song song 0,52 s; 16 luong khong
// nhanh hon ma ton them ~1 GB RAM -> chot 8. Cac gia tri ghi de giu ca khi may chu day cau hinh moi xuong.
(function () {
  if (window.__otlTangToc) return;  // nguoi canh chen lai mod -> khong va hai lan
  var MB = 1048576;
  var LUONG = [{ type: 'manual', quantity: 7 }, { type: 'dev', quantity: 1 }];  // 8 luong zd-worker
  var HANG = [{ type: 'manual', workers: 8 }, { type: 'dev', workers: 4 }];
  var DIA = { maxTotalFileSize: 1024 * MB, maxFileSize: 20 * MB, maxSize: 5000 };
  var RAM = { maxTotalFileSize: 512 * MB, maxFileSize: 20 * MB, maxSize: 2000 };
  var HANG_ANH = {
    max_jxl_dec_tasks: 8, max_jpeg_enc_tasks: 4, max_jxl_enc_tasks: 2,
    max_load_tasks: 24, max_regen_tasks: 16, max_resize_threads: 8, max_memory_usage: 1536 * MB
  };
  var trangThai = { lan: 0, buoc: {} };
  window.__otlTangToc = trangThai;

  function layReq() {
    if (window.__otlReq) return window.__otlReq;
    if (!window.webpackJsonp || !window.webpackJsonp.push) return null;
    var id = 'otl-tang-toc-' + Date.now(), m = {};
    m[id] = function (mod, ex, req) { window.__otlReq = req; };
    try { window.webpackJsonp.push([[id], m, [[id]]]); } catch (e) { return null; }
    return window.__otlReq || null;
  }
  function xuat(c, id) { return c[id] && c[id].exports; }

  // Cau hinh may chu (NDmK.default.newFile): gan de ca object -> getter/setter tron gia tri cua minh vao
  function vaNewFile(goc) {
    var mo = Object.getOwnPropertyDescriptor(goc, 'newFile');
    if (mo && mo.get && mo.get.__otl) return true;
    var tron = function (v) {
      return Object.assign({}, v || {}, { webDownloadWorkers: LUONG, webDownloadQueues: HANG, webDiskCacheConfig: DIA });
    };
    var hienTai = tron(goc.newFile);
    var get = function () { return hienTai; };
    get.__otl = true;
    Object.defineProperty(goc, 'newFile', { configurable: true, enumerable: true, get: get,
      set: function (v) { hienTai = tron(v); } });
    return true;
  }

  // image_loader (AdvancedRemoteConfigs): ghi de queue_config, giu khi cau hinh tu xa gan lai configs
  function vaHangAnh(ct) {
    var tron = function (v) {
      if (!v || typeof v !== 'object') return v;
      var n = Object.assign({}, v);
      n.queue_config = Object.assign({}, v.queue_config || {}, HANG_ANH);
      n.cache_config = Object.assign({}, v.cache_config || {}, { state_cache_max_size: 3000 });
      return n;
    };
    var mo = Object.getOwnPropertyDescriptor(ct, 'configs');
    if (!(mo && mo.get && mo.get.__otl)) {
      var hienTai = tron(ct.configs);
      var get = function () { return hienTai; };
      get.__otl = true;
      Object.defineProperty(ct, 'configs', { configurable: true, enumerable: true, get: get,
        set: function (v) { hienTai = tron(v); } });
    }
    // bao cac bo phan dang nghe (hang giai ma JXL, ma hoa JPEG/JXL, hang nap anh) doi gioi han ngay
    if (ct.callbacks && ct.callbacks.forEach) ct.callbacks.forEach(function (_, fn) { try { fn(); } catch (e) { /* bo qua */ } });
    return ct.nestedKey('queue_config.max_jxl_dec_tasks') === HANG_ANH.max_jxl_dec_tasks;
  }

  function bocCauHinh(dt, ham, so) {
    var goc = dt[ham];
    if (!goc.__otl) {
      var moi = function (v) { return goc.call(this, Object.assign({}, v || {}, so)); };
      moi.__otl = true;
      dt[ham] = moi;
    }
    dt[ham](so);
    return true;
  }

  function apDung(c) {
    var b = trangThai.buoc;
    var cfg = xuat(c, 'NDmK') && c.NDmK.exports.default;
    if (cfg && !b.newFile) b.newFile = vaNewFile(cfg);
    var ct = xuat(c, 'f/NI') && c['f/NI'].exports.a;
    if (ct && ct.nestedKey && !b.hangAnh) b.hangAnh = vaHangAnh(ct);
    var pool = xuat(c, 'XrAz') && c.XrAz.exports.a;
    if (pool && pool.initPoolWorker && !b.luong) { pool.initPoolWorker(LUONG); b.luong = true; }
    var hq = xuat(c, 'lKSW') && c.lKSW.exports.b;
    if (hq && hq.initQueuesJobs && !b.hang) { hq.initQueuesJobs(HANG); b.hang = true; }
    // Bo dem RAM (b.load) + dia (a.setConfig): Zalo goi lai voi so mac dinh moi khi nap cau hinh -> boc ham, tron so minh
    var bd = xuat(c, '5+PA');
    if (bd && bd.b && bd.b.load && !b.ram) { b.ram = bocCauHinh(bd.b, 'load', RAM); }
    if (bd && bd.a && bd.a.setConfig && !b.dia) { b.dia = bocCauHinh(bd.a, 'setConfig', DIA); }
    return b.newFile && b.hangAnh && b.luong && b.hang && b.ram && b.dia;
  }

  var NHIP_MS = 250, SO_LAN = 480;  // toi 2 phut
  function thu() {
    trangThai.lan++;
    var req = layReq();
    var xong = false;
    try { xong = req && req.c && apDung(req.c); } catch (e) { console.error('[otl] 50-tang-toc', e); }
    if (xong) return;
    if (trangThai.lan < SO_LAN) setTimeout(thu, NHIP_MS);
    else console.error('[otl] 50-tang-toc: khong du module', JSON.stringify(trangThai.buoc));
  }
  thu();
})();
