# Xây dựng Rust Book tiếng Việt

## Chuẩn bị

Tải bản Windows của `mdbook.exe`, sau đó đặt nó tại:

```text
tools/bin/mdbook.exe
```

Thư mục này đã được bỏ qua bởi Git, nên binary sẽ không bị commit. Script
không yêu cầu thêm mdBook vào biến môi trường `PATH`.

Các lệnh dưới đây chạy từ thư mục gốc của repository trong Git Bash.

## Lệnh build

```bash
bash scripts/book.sh build
```

Lệnh này tạo website tĩnh tại `book/`. Mở `book/index.html` bằng trình duyệt
để xem kết quả.

Build rồi mở trình duyệt ngay:

```bash
bash scripts/book.sh build --open
```

Để xuất ra một thư mục khác, chẳng hạn dùng cho bản tiếng Việt hoặc CI:

```bash
bash scripts/book.sh build --output book-vi
```

## Chế độ dịch với tự động tải lại

```bash
bash scripts/book.sh serve --open
```

Mở địa chỉ `http://localhost:3000`. mdBook theo dõi các tệp nguồn và build lại
khi bạn lưu thay đổi.

Các tùy chọn thường dùng:

```bash
# Dùng cổng khác khi 3000 đang bận
bash scripts/book.sh serve --port 8080 --open

# Dùng cơ chế theo dõi tệp gốc của Windows thay cho polling mặc định
bash scripts/book.sh serve --native-watcher

# Vừa xem local vừa xuất sang thư mục chỉ định
bash scripts/book.sh serve --output book-vi
```

## Dọn output

```bash
bash scripts/book.sh clean
```

Lệnh này chỉ xóa thư mục output mặc định (`book/`). Nếu đã dùng `--output`, có
thể xóa thư mục output đó thủ công khi không còn cần.

## Kiểm tra ví dụ Rust

```bash
bash scripts/book.sh test
```

Script sẽ build crate hỗ trợ `packages/trpl` trước, rồi dùng `mdbook test` để
kiểm tra các ví dụ Rust. Chỉ kiểm tra một chương bằng cách chỉ định tệp nguồn:

```bash
bash scripts/book.sh test --chapter src/ch03-01-variables-and-mutability.md
```

Tác vụ này cần Rust toolchain mà repository ghim trong `rust-toolchain`.

## Kiểm tra phiên bản mdBook

```bash
bash scripts/book.sh version
```

CI upstream đang ghim mdBook 0.5.1. mdBook 0.5.4 hiện đã build thành công trên
máy này, nhưng dùng cùng phiên bản CI sẽ cho kết quả tái lập tốt nhất.


####

./scripts/book.sh build