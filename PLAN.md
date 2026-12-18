Mục tiêu: xây bản dịch Việt có thể đọc và deploy sớm, đồng thời vẫn dễ cập nhật khi Rust Book upstream thay đổi.

## Giai đoạn 1 — Dựng khung bản dịch

1. Giữ nguyên `src/` tiếng Anh, không dịch đè.
2. Tạo `src-vi/` bằng bản sao của `src/`.
3. Cấu hình [book.toml](F:\Project\Translate\rust-book-vi\book.toml) để mdBook build từ `src-vi/`.
4. Dịch trước:
   - `src-vi/SUMMARY.md`
   - `title-page.md`
   - `foreword.md`
   - `ch00-00-introduction.md`
5. Build bằng:

```bash
bash scripts/book.sh build
```

Kết quả: website Việt có mục lục và khung điều hướng, dù các chương khác chưa dịch.

## Giai đoạn 2 — Chuẩn hóa thuật ngữ

Tạo `GLOSSARY.md` trước khi dịch sâu, với quy ước nhất quán:

| Tiếng Anh | Đề xuất |
|---|---|
| ownership | quyền sở hữu |
| borrowing | mượn |
| borrow checker | bộ kiểm tra mượn |
| lifetime | vòng đời |
| trait | trait |
| crate | crate |
| package | package / gói |
| reference | tham chiếu |
| mutable | khả biến |
| pattern matching | so khớp mẫu |

Quy tắc: giữ nguyên code Rust, tên API, keyword, lệnh terminal, URL, tên crate và tên file. Chỉ dịch phần diễn giải và văn bản hiển thị của liên kết.

## Giai đoạn 3 — Dịch theo đợt

| Đợt | Phạm vi | Mục tiêu |
|---|---|---|
| 1 | Chương 1–3 | Người mới có thể cài Rust và bắt đầu lập trình |
| 2 | Chương 4–8 | Hoàn thành nền tảng ownership, struct, enum, module, collections |
| 3 | Chương 9–13 | Errors, generics, tests, I/O, iterators |
| 4 | Chương 14–17 | Cargo, smart pointers, concurrency, async |
| 5 | Chương 18–21 | OOP, patterns, advanced Rust, web server |
| 6 | Appendices | Hoàn thiện thuật ngữ, editions, tools, translations |

Mỗi đợt nên chia thành commit hoặc PR theo chương, ví dụ:

```bash
git add src-vi/ch01-*.md
git commit -m "vi: translate chapter 1"
```

## Giai đoạn 4 — Kiểm tra chất lượng

Sau mỗi chương:

```bash
bash scripts/book.sh build
bash scripts/book.sh serve --open
```

Trước khi hoàn thành một đợt:

```bash
bash scripts/book.sh test
```

Rà riêng các điểm dễ lỗi:

- Link trong `SUMMARY.md` còn đúng.
- Link chéo giữa các chương không đổi đường dẫn.
- Code block không bị dịch hay đổi dấu nháy.
- Các cụm thuật ngữ nhất quán với `GLOSSARY.md`.
- Tiêu đề tiếng Việt ngắn, dễ quét trong sidebar.

## Giai đoạn 5 — Đồng bộ upstream và xuất bản

- Mỗi tháng hoặc mỗi khi upstream có thay đổi: fetch/merge cập nhật vào `src/`, so sánh file tương ứng với `src-vi/`, rồi dịch phần thay đổi.
- Sau khi hoàn thành đợt 1, tạo GitHub Actions deploy `book/` lên GitHub Pages. Không cần chờ dịch xong toàn bộ mới xuất bản.
- Trên trang đầu nên ghi rõ trạng thái, chẳng hạn: “Bản dịch đang thực hiện — hoàn thành chương 1–3”.

Bước thực hiện tiếp theo nên là Giai đoạn 1: tạo `src-vi/`, đổi cấu hình sang bản Việt, rồi dịch `SUMMARY.md` và trang đầu.