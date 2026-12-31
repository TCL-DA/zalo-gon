# Thành TCL: Zalo Web trong cửa sổ riêng, thêm đồ nghề cho người đi làm

App Windows nhỏ (khoảng 2,5 MB) mở `chat.zalo.me` trong cửa sổ riêng và chạy như Zalo PC: bấm X thì ẩn xuống khay, vẫn nhận tin, có số tin chưa đọc trên biểu tượng. Kèm các tính năng mà Zalo không có.

**[⬇ Tải bản mới nhất](https://github.com/TCL-DA/zalo-gon/releases/latest/download/Thanh-TCL-windows-x64.zip)** · Windows 10/11 64-bit · không cần quyền admin, không cần cài Python

## Cài

1. Tải file zip ở trên, giải nén ra (đừng chạy ngay trong file zip).
2. Bấm đúp `cai-dat.cmd`. Windows hiện "Windows protected your PC" vì app chưa mua chữ ký số: bấm **More info → Run anyway**.
3. App mở ra, quét mã QR bằng Zalo trên điện thoại. Bấm **F1** trong Zalo để xem hết phím tắt.

Zalo chỉ cho một phiên Zalo Web mỗi tài khoản, nên đăng nhập ở đây thì tab Zalo Web đang mở trong trình duyệt có thể bị thoát.

Tuỳ chọn, chạy trong thư mục vừa giải nén:

```bat
cai-dat.cmd -TuChay                  :: tự chạy ngầm khi mở máy
cai-dat.cmd -KhoTep "D:\Zalo-kho"    :: tự lưu file, ảnh, video mới về máy
go-cai-dat.cmd                       :: gỡ app, giữ đăng nhập
go-cai-dat.cmd -XoaDangNhap          :: gỡ và xoá luôn đăng nhập, tin đã lưu
```

Cập nhật: tải bản mới rồi chạy lại `cai-dat.cmd`. Cấu hình của bạn được giữ nguyên.

## Có gì

| Tính năng | Cách dùng |
|---|---|
| Ẩn xuống khay, số tin chưa đọc trên thanh tác vụ và khay | tự động |
| Giữ tin cũ hơn 14 ngày trên máy (Zalo Web gốc tự ẩn rồi xoá) | tự động |
| Tự lưu file, ảnh, video về máy trước khi máy chủ Zalo xoá (khoảng 14 ngày) | cài với `-KhoTep` |
| Ảnh hiện nhanh hơn khi mở cuộc có nhiều ảnh | tự động |
| Bấm PDF mở thẳng bằng Chrome, tải file có hỏi chỗ lưu | tự động |
| Ẩn quảng cáo và lời mời nâng cấp | tự động |
| Hỏi lại khi gửi số tiền, báo giá, số tài khoản vào **nhóm** | tự động, Enter lần nữa mới gửi |
| Đánh dấu người nhắn sau cùng mà bạn chưa trả lời quá 2 giờ | tự động |
| Làm mờ tên, ảnh, nội dung khi có người đứng cạnh | `Ctrl+Shift+B` |
| Làm mờ các nhóm ồn ào trong giờ làm | `Ctrl+Shift+G` |
| Câu soạn sẵn (địa chỉ, số điện thoại, email…) | gõ `/` trong ô nhập |
| Lưu cuộc trò chuyện ra Markdown và HTML | `Ctrl+Shift+S` |
| Cho Claude đọc cuộc đang mở | `Ctrl+Shift+A` hoặc nút 🤖 |

Danh sách trò chuyện tự thu gọn: rê chuột vào biểu tượng Tin nhắn thì hiện ra.

## Cấu hình

Mở `%LOCALAPPDATA%\Programs\ThanhTCL\cau-hinh.json` bằng Notepad. Mỗi mục có dòng `_ghi_chu` giải thích. Hay sửa nhất là `go_tat` (câu soạn sẵn) và `gio_lam` (giờ làm, tên nhóm ồn ào). Sửa xong thì bấm chuột phải biểu tượng ở khay → **Thoát hẳn**, rồi mở lại app.

## Cho Claude Code đọc Zalo (không bắt buộc)

Cần Python 3.11 trở lên, thêm ffmpeg nếu muốn đọc ảnh:

```powershell
pip install "mcp" websockets
claude mcp add otl-zalo -s user -- python "$env:LOCALAPPDATA\Programs\ThanhTCL\mcp_zalo.py"
```

Claude chỉ đọc được cuộc bạn đã bật 🤖 và chỉ soạn **nháp** vào ô nhập. Không có lệnh gửi, bạn tự bấm Enter. Đọc lấy từ kho tin trên máy nên người kia không thấy "đã xem"; riêng soạn nháp phải mở cuộc đó ra.

## Đọc trước khi dùng

- **Không phải sản phẩm của Zalo / VNG.** App chèn thêm mã vào trang Zalo Web, Zalo có thể không đồng ý với cách dùng này. Bạn tự chịu rủi ro với tài khoản của mình.
- **App mở cổng gỡ lỗi `127.0.0.1:9334` không có mật khẩu.** Máy khác trong mạng không vào được, nhưng *mọi phần mềm đang chạy trên máy bạn* đều có thể đọc và gửi tin qua cổng đó. Đừng cài trên máy dùng chung.
- App không gửi tin nhắn hay dữ liệu của bạn về cho tác giả. Tin nằm trong `%LOCALAPPDATA%\ThanhTCL`, file tự lưu nằm ở thư mục bạn chọn.
- Zalo đổi giao diện thì có thể hỏng vài tính năng cho tới khi có bản cập nhật.

## Tự build

Cần Rust. Bản trên Releases do GitHub Actions build từ chính mã này ([phat-hanh.yml](.github/workflows/phat-hanh.yml)).

```powershell
cargo build --release --manifest-path web/app/Cargo.toml
cargo build --release --manifest-path rust/Cargo.toml
.\dong-goi.ps1 -Exe web\app\target\release\thanh-tcl.exe -CauNoi rust\target\release\zalo-gon.exe
```

Với toolchain `windows-gnu` phải thêm `-Dll <đường dẫn WebView2Loader.dll>`.

| Thư mục | Nội dung |
|---|---|
| `web/app` | App `thanh-tcl.exe` (Rust, WebView2) |
| `web/modules` | Module riêng cho Zalo Web |
| `modules` | Tính năng chung. Thêm tính năng = thêm một file `NN-ten.js` dùng hàm có sẵn trong `00-loi.js` |
| `rust` | `zalo-gon.exe`: cầu nối giữa trang Zalo và máy |
| `mcp_zalo.py`, `zalo_kho.py` | MCP cho Claude Code |

Hai module Trello và Sổ kho gọi script nội bộ không có trong repo, mặc định tắt. Bản cũ cho Zalo PC: [docs/zalo-pc-cu.md](docs/zalo-pc-cu.md).

## Giấy phép

MIT, xem [LICENSE](LICENSE). Tên và biểu tượng Zalo thuộc về chủ sở hữu của chúng.
