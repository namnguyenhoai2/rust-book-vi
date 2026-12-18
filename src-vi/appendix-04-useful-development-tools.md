## Phụ lục D: Các công cụ phát triển hữu ích

Trong phụ lục này, chúng ta sẽ tìm hiểu một số công cụ phát triển hữu ích do dự án Rust cung cấp. Ta sẽ xem xét cách tự động định dạng code, các cách nhanh chóng áp dụng bản sửa lỗi cho cảnh báo, một công cụ linter và cách tích hợp với IDE.

### Tự động định dạng bằng `rustfmt`

Công cụ `rustfmt` định dạng lại code theo phong cách code của cộng đồng. Nhiều dự án cộng tác sử dụng `rustfmt` để tránh tranh luận về việc nên dùng phong cách nào khi viết Rust: mọi người đều định dạng code bằng công cụ này.

Các bản cài đặt Rust mặc định có kèm `rustfmt`, vì vậy hẳn hệ thống của bạn đã có các chương trình `rustfmt` và `cargo-fmt`. Hai lệnh này tương tự như `rustc` và `cargo`, trong đó `rustfmt` cho phép kiểm soát chi tiết hơn, còn `cargo-fmt` hiểu các quy ước của một dự án sử dụng Cargo. Để định dạng bất kỳ dự án Cargo nào, hãy nhập lệnh sau:

```console
$ cargo fmt
```

Chạy lệnh này sẽ định dạng lại toàn bộ code Rust trong crate hiện tại. Việc này chỉ nên thay đổi phong cách code, không làm thay đổi ngữ nghĩa của code. Để biết thêm thông tin về `rustfmt`, hãy xem [tài liệu của công cụ][rustfmt].

### Sửa code bằng `rustfix`

Công cụ `rustfix` được tích hợp trong các bản cài đặt Rust và có thể tự động sửa các cảnh báo của compiler khi có cách khắc phục vấn đề rõ ràng, thường là điều bạn muốn. Có thể bạn đã từng thấy cảnh báo của compiler. Ví dụ, hãy xem đoạn code sau:

<span class="filename">Filename: src/main.rs</span>

```rust
fn main() {
    let mut x = 42;
    println!("{x}");
}
```

Ở đây, chúng ta khai báo biến `x` là mutable, nhưng thực tế lại không bao giờ thay đổi giá trị của nó. Rust sẽ cảnh báo về điều này:

```console
$ cargo build
   Compiling myprogram v0.1.0 (file:///projects/myprogram)
warning: variable does not need to be mutable
 --> src/main.rs:2:9
  |
2 |     let mut x = 0;
  |         ----^
  |         |
  |         help: remove this `mut`
  |
  = note: `#[warn(unused_mut)]` on by default
```

Cảnh báo đề xuất xóa từ khóa `mut`. Ta có thể tự động áp dụng đề xuất đó bằng công cụ `rustfix` qua lệnh `cargo
fix`:

```console
$ cargo fix
    Checking myprogram v0.1.0 (file:///projects/myprogram)
      Fixing src/main.rs (1 fix)
    Finished dev [unoptimized + debuginfo] target(s) in 0.59s
```

Khi xem lại _src/main.rs_, ta sẽ thấy `cargo fix` đã thay đổi code:

<span class="filename">Filename: src/main.rs</span>

```rust
fn main() {
    let x = 42;
    println!("{x}");
}
```

Giờ đây, biến `x` là immutable và cảnh báo không còn xuất hiện nữa.

Bạn cũng có thể dùng lệnh `cargo fix` để chuyển code giữa các phiên bản Rust khác nhau. Các phiên bản được đề cập trong [Phụ lục E][editions]<!--
ignore -->.

### Thêm lints với Clippy

Clippy là một tập hợp các lint dùng để phân tích code, giúp bạn phát hiện những lỗi thường gặp và cải thiện code Rust. Clippy được tích hợp trong các bản cài đặt Rust tiêu chuẩn.

Để chạy các lint của Clippy trên bất kỳ dự án Cargo nào, hãy nhập lệnh sau:

```console
$ cargo clippy
```

Ví dụ, giả sử bạn viết một chương trình sử dụng giá trị gần đúng của một hằng số toán học, chẳng hạn như pi, như chương trình sau:

<Listing file-name="src/main.rs">

```rust
fn main() {
    let x = 3.1415;
    let r = 8.0;
    println!("the area of the circle is {}", x * r * r);
}
```

</Listing>

Chạy `cargo clippy` trên dự án này sẽ tạo ra lỗi sau:

```text
error: approximate value of `f{32, 64}::consts::PI` found
 --> src/main.rs:2:13
  |
2 |     let x = 3.1415;
  |             ^^^^^^
  |
  = note: `#[deny(clippy::approx_constant)]` on by default
  = help: consider using the constant directly
  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#approx_constant
```

Lỗi này cho bạn biết rằng Rust đã có sẵn một hằng số `PI` chính xác hơn, và chương trình của bạn sẽ chính xác hơn nếu dùng hằng số đó. Khi ấy, bạn sẽ sửa code để dùng hằng số `PI`.

Đoạn code sau không tạo ra lỗi hay cảnh báo nào từ Clippy:

<Listing file-name="src/main.rs">

```rust
fn main() {
    let x = std::f64::consts::PI;
    let r = 8.0;
    println!("the area of the circle is {}", x * r * r);
}
```

</Listing>

Để biết thêm thông tin về Clippy, hãy xem [tài liệu của công cụ][clippy].

### Tích hợp IDE bằng `rust-analyzer`

Để hỗ trợ tích hợp IDE, cộng đồng Rust khuyến nghị sử dụng
[`rust-analyzer`][rust-analyzer]<!-- ignore -->. Công cụ này là một tập hợp các tiện ích tập trung vào compiler, giao tiếp bằng [Language Server Protocol][lsp]<!--
ignore -->—một đặc tả giúp các IDE và ngôn ngữ lập trình giao tiếp với nhau. Nhiều client khác nhau có thể sử dụng `rust-analyzer`, chẳng hạn như
[trình cắm Rust analyzer cho Visual Studio Code][vscode].

Truy cập [trang chủ][rust-analyzer]<!-- ignore --> của dự án `rust-analyzer` để xem hướng dẫn cài đặt, sau đó cài đặt hỗ trợ language server trong IDE bạn dùng. IDE của bạn sẽ có thêm các tính năng như tự động hoàn thành, chuyển đến định nghĩa và hiển thị lỗi ngay trong code.

[rustfmt]: https://github.com/rust-lang/rustfmt
[editions]: appendix-05-editions.md
[clippy]: https://github.com/rust-lang/rust-clippy
[rust-analyzer]: https://rust-analyzer.github.io
[lsp]: http://langserver.org/
[vscode]: https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer