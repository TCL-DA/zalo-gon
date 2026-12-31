# Gom goi ZIP cho nguoi khac tai ve (GitHub Actions goi file nay, may nao cung chay duoc).
#   powershell -File dong-goi.ps1 -Exe <thanh-tcl.exe> -CauNoi <zalo-gon.exe> [-Dll <WebView2Loader.dll>] [-Ra <thu muc>]
# CHI lay file git dang theo doi -> cau-hinh.json, claude-doc.json, nhat ky cua may khong bao gio lot vao goi.
param(
  [Parameter(Mandatory)][string]$Exe,
  [Parameter(Mandatory)][string]$CauNoi,
  [string]$Dll,
  [string]$Ra = (Join-Path $PSScriptRoot 'dist')
)
$ErrorActionPreference = 'Stop'
$goi = Join-Path $Ra 'Thanh-TCL'
if (Test-Path $goi) { Remove-Item $goi -Recurse -Force }
New-Item -ItemType Directory -Force $goi | Out-Null

$lay = git -C $PSScriptRoot -c core.quotepath=false ls-files -- modules web/modules web/assets web/ung-dung.json web/cdp.py web/chen-lai.ps1 `
  web/zalo-web.ps1 web/kho-tu-luu.mau.txt bridge.py mcp_zalo.py zalo_kho.py cau-hinh.mau.json claude-doc.mau.json `
  cai-dat.ps1 cai-dat.cmd go-cai-dat.cmd README.md LICENSE
if ($LASTEXITCODE -or -not $lay) { throw 'git ls-files khong tra ve file nao' }
foreach ($f in $lay) {
  $dich = Join-Path $goi $f
  New-Item -ItemType Directory -Force (Split-Path $dich) | Out-Null
  Copy-Item (Join-Path $PSScriptRoot $f) $dich
}
Copy-Item $Exe (Join-Path $goi 'web\thanh-tcl.exe')
Copy-Item $CauNoi (Join-Path $goi 'zalo-gon.exe')
if ($Dll) { Copy-Item $Dll (Join-Path $goi 'web\WebView2Loader.dll') }

$zip = Join-Path $Ra 'Thanh-TCL-windows-x64.zip'
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path $goi -DestinationPath $zip
$ma = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
[IO.File]::WriteAllText("$zip.sha256", "$ma  Thanh-TCL-windows-x64.zip`n")   # LF: sha256sum -c khong doc duoc CRLF
"Da goi $zip ($([math]::Round((Get-Item $zip).Length/1KB)) KB) sha256 $ma"
