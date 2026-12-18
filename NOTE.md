# Xây dựng Rust Book tiếng Việt

## Chuẩn bị

Tải bản Windows của `mdbook.exe`, sau đó đặt nó tại:

```text
tools/bin/mdbook.exe
```

Thư mục này đã được bỏ qua bởi Git, nên binary sẽ không bị commit. Script
không yêu cầu thêm mdBook vào biến môi trường `PATH`.

Các lệnh dưới đây chạy từ thư mục gốc của repository trong PowerShell.

## Nếu PowerShell chặn script

Trên máy hiện tại, Execution Policy chặn chạy trực tiếp tệp `.ps1`. Không cần
thay đổi thiết lập toàn hệ thống: chạy từng lệnh qua một tiến trình PowerShell
với policy tạm thời là `Bypass`:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\book.ps1 build
```

Thay `build` bằng bất kỳ tác vụ nào ở dưới. Thiết lập `Bypass` trong lệnh này
chỉ áp dụng cho tiến trình vừa gọi, không lưu lại sau khi lệnh kết thúc.

## Lệnh build

```powershell
.\scripts\book.ps1 build
```

Lệnh này tạo website tĩnh tại `book/`. Mở `book/index.html` bằng trình duyệt
để xem kết quả.

Build rồi mở trình duyệt ngay:

```powershell
.\scripts\book.ps1 build -Open
```

Để xuất ra một thư mục khác, chẳng hạn dùng cho bản tiếng Việt hoặc CI:

```powershell
.\scripts\book.ps1 build -Output book-vi
```

## Chế độ dịch với tự động tải lại

```powershell
.\scripts\book.ps1 serve -Open
```

Mở địa chỉ `http://localhost:3000`. mdBook theo dõi các tệp nguồn và build lại
khi bạn lưu thay đổi.

Các tùy chọn thường dùng:

```powershell
# Dùng cổng khác khi 3000 đang bận
.\scripts\book.ps1 serve -Port 8080 -Open

# Dùng cơ chế theo dõi tệp gốc của Windows thay cho polling mặc định
.\scripts\book.ps1 serve -NativeWatcher

# Vừa xem local vừa xuất sang thư mục chỉ định
.\scripts\book.ps1 serve -Output book-vi
```

## Dọn output

```powershell
.\scripts\book.ps1 clean
```

Lệnh này chỉ xóa thư mục output mặc định (`book/`). Nếu đã dùng `-Output`, có
thể xóa thư mục output đó thủ công khi không còn cần.

## Kiểm tra ví dụ Rust

```powershell
.\scripts\book.ps1 test
```

Script sẽ build crate hỗ trợ `packages/trpl` trước, rồi dùng `mdbook test` để
kiểm tra các ví dụ Rust. Chỉ kiểm tra một chương bằng cách chỉ định tệp nguồn:

```powershell
.\scripts\book.ps1 test -Chapter src/ch03-01-variables-and-mutability.md
```

Tác vụ này cần Rust toolchain mà repository ghim trong `rust-toolchain`.

## Kiểm tra phiên bản mdBook

```powershell
.\scripts\book.ps1 version
```

CI upstream đang ghim mdBook 0.5.1. mdBook 0.5.4 hiện đã build thành công trên
máy này, nhưng dùng cùng phiên bản CI sẽ cho kết quả tái lập tốt nhất.
