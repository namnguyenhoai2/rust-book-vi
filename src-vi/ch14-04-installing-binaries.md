<!-- Old headings. Do not remove or links may break. -->

<a id="installing-binaries-from-cratesio-with-cargo-install"></a>

## Cài đặt tệp nhị phân bằng `cargo install`

Lệnh `cargo install` cho phép bạn cài đặt và sử dụng các crate nhị phân
trên máy của mình. Lệnh này không nhằm thay thế các gói hệ thống; thay vào đó, đây là
cách thuận tiện để các nhà phát triển Rust cài đặt những công cụ được người khác chia sẻ trên
[crates.io](https://crates.io/)<!-- ignore -->. Lưu ý rằng bạn chỉ có thể cài đặt
các package có binary target (target nhị phân). _Binary target_ là chương trình có thể chạy
được, được tạo ra khi crate có tệp _src/main.rs_ hoặc một tệp khác được chỉ định
là tệp nhị phân; khác với target thư viện, vốn không thể tự chạy nhưng
phù hợp để đưa vào các chương trình khác. Thông thường, README của crate sẽ có
thông tin cho biết crate đó là thư viện, có binary target hay có cả hai.

Tất cả tệp nhị phân được cài đặt bằng `cargo install` đều được lưu trong thư mục
_bin_ thuộc thư mục gốc cài đặt. Nếu bạn cài đặt Rust bằng _rustup.rs_ và không có
cấu hình tùy chỉnh nào, thư mục này sẽ là *$HOME/.cargo/bin*. Hãy đảm bảo
thư mục này có trong `$PATH` để có thể chạy các chương trình bạn đã cài đặt
bằng `cargo install`.

Ví dụ, ở Chương 12, chúng ta đã đề cập đến một bản triển khai Rust của
công cụ `grep` có tên là `ripgrep`, dùng để tìm kiếm tệp. Để cài đặt `ripgrep`, chúng ta
có thể chạy lệnh sau:

<!-- manual-regeneration
cargo install something you don't have, copy relevant output below
-->

```console
$ cargo install ripgrep
    Updating crates.io index
  Downloaded ripgrep v14.1.1
  Downloaded 1 crate (213.6 KB) in 0.40s
  Installing ripgrep v14.1.1
--snip--
   Compiling grep v0.3.2
    Finished `release` profile [optimized + debuginfo] target(s) in 6.73s
  Installing ~/.cargo/bin/rg
   Installed package `ripgrep v14.1.1` (executable `rg`)
```

Dòng thứ hai từ cuối của kết quả cho biết vị trí và tên của tệp nhị phân đã cài đặt. Trong trường hợp của `ripgrep`, tệp đó là `rg`. Nếu thư mục cài đặt có trong `$PATH` của bạn, như đã đề cập trước đó, bạn có thể
chạy `rg --help` và bắt đầu sử dụng một công cụ tìm kiếm tệp nhanh hơn, đậm chất Rust hơn!