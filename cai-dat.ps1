# Cài Thành TCL cho tài khoản Windows đang dùng (không cần quyền admin).
#   cai-dat.cmd                        -> cài + lối tắt Start, Desktop
#   cai-dat.ps1 -TuChay                -> thêm: tự chạy ngầm khi mở máy
#   cai-dat.ps1 -KhoTep "D:\Zalo-kho"  -> thêm: tự lưu file, ảnh, video mới về thư mục này
#   cai-dat.ps1 -Go                    -> gỡ app + lối tắt (giữ đăng nhập Zalo; thêm -XoaDangNhap để xoá luôn)
param(
  [string]$Dich = (Join-Path $env:LOCALAPPDATA 'Programs\ThanhTCL'),
  [switch]$TuChay, [string]$KhoTep, [switch]$KhongLoiTat, [switch]$KhongMo, [switch]$Go, [switch]$XoaDangNhap
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$nguon = $PSScriptRoot
$exe = Join-Path $Dich 'web\thanh-tcl.exe'
$TEN = 'Thành TCL'
$loiTat = @(
  (Join-Path ([Environment]::GetFolderPath('Programs')) "$TEN.lnk"),
  (Join-Path ([Environment]::GetFolderPath('Desktop')) "$TEN.lnk")
)
$loiTatTuChay = Join-Path ([Environment]::GetFolderPath('Startup')) "$TEN (chạy ngầm).lnk"

# Chỉ tắt tiến trình chạy TỪ thư mục cài này, không đụng bản đặt ở chỗ khác.
function Stop-BanDangChay {
  Get-Process thanh-tcl, zalo-gon -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.StartsWith("$Dich\", 'OrdinalIgnoreCase') } |
    ForEach-Object { Stop-Process -Id $_.Id -Force; $_.WaitForExit(5000) | Out-Null }
}

function New-LoiTat([string]$duong, [string]$thamSo) {
  $s = (New-Object -ComObject WScript.Shell).CreateShortcut($duong)
  $s.TargetPath = $exe; $s.Arguments = $thamSo; $s.WorkingDirectory = Split-Path $exe
  $s.IconLocation = Join-Path $Dich 'web\assets\zalo.ico'; $s.Description = 'Zalo Web trong cửa sổ riêng'
  $s.Save()
}

# Lối tắt trùng tên nhưng trỏ sang bản khác thì để yên.
function Test-LoiTatCuaMinh([string]$duong) {
  if (-not (Test-Path $duong)) { return $false }
  (New-Object -ComObject WScript.Shell).CreateShortcut($duong).TargetPath -eq $exe
}

if ($Go) {
  Stop-BanDangChay
  foreach ($l in $loiTat + $loiTatTuChay) { if (Test-LoiTatCuaMinh $l) { Remove-Item $l -Force } }
  if (Test-Path $exe) { Remove-Item $Dich -Recurse -Force; "Đã gỡ $Dich" } else { "Không thấy bản cài ở $Dich" }
  if ($XoaDangNhap) {
    $hs = Join-Path $env:LOCALAPPDATA 'ThanhTCL'
    if (Test-Path $hs) { Remove-Item $hs -Recurse -Force; 'Đã xoá đăng nhập và tin đã lưu trên máy.' }
  }
  return
}

if (-not (Test-Path (Join-Path $nguon 'web\thanh-tcl.exe'))) {
  throw 'Thiếu web\thanh-tcl.exe. Hãy tải file zip ở mục Releases, đừng tải "Source code".'
}
$wv = 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
      'HKCU:\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
if (-not ($wv | Where-Object { Test-Path $_ })) {
  Write-Warning 'Máy chưa có WebView2 Runtime. Cài tại https://go.microsoft.com/fwlink/p/?LinkId=2124703 rồi mở lại app.'
}

Stop-BanDangChay
New-Item -ItemType Directory -Force $Dich | Out-Null
# Cập nhật: thay module cũ, GIỮ cau-hinh.json, claude-doc.json, kho-tu-luu.txt, kho-anh-cu.txt của người dùng
foreach ($m in 'modules', 'web\modules') { $p = Join-Path $Dich $m; if (Test-Path $p) { Remove-Item $p -Recurse -Force } }
Copy-Item (Join-Path $nguon '*') $Dich -Recurse -Force
Get-ChildItem $Dich -Recurse -File | Unblock-File
foreach ($c in 'cau-hinh', 'claude-doc') {
  $that = Join-Path $Dich "$c.json"
  if (-not (Test-Path $that)) { Copy-Item (Join-Path $Dich "$c.mau.json") $that }
}
if ($KhoTep) {
  $kho = Join-Path $KhoTep 'ZaloDownloads'
  New-Item -ItemType Directory -Force $kho | Out-Null
  $u8 = New-Object Text.UTF8Encoding $false   # app đọc UTF-8 không BOM
  [IO.File]::WriteAllText((Join-Path $Dich 'web\kho-tu-luu.txt'), "luu $kho`r`ntim $env:USERPROFILE\Downloads`r`n", $u8)
  [IO.File]::WriteAllText((Join-Path $Dich 'web\kho-anh-cu.txt'), "$kho`r`n", $u8)
  "File, ảnh, video mới sẽ được lưu vào $kho"
}
if (-not $KhongLoiTat) {
  foreach ($l in $loiTat) {
    if ((Test-Path $l) -and -not (Test-LoiTatCuaMinh $l)) { Write-Warning "Để nguyên lối tắt đang trỏ sang bản khác: $l" }
    else { New-LoiTat $l '' }
  }
}
if ($TuChay) { New-LoiTat $loiTatTuChay '--an' }
"Đã cài vào $Dich"
if (-not $KhongMo) { Start-Process $exe -WorkingDirectory (Split-Path $exe) }
