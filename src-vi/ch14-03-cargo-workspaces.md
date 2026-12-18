## Cargo Workspaces

Trong Chương 12, chúng ta đã tạo một package gồm một crate nhị phân và một crate thư viện. Khi dự án phát triển, bạn có thể thấy crate thư viện ngày càng lớn và muốn chia package thành nhiều crate thư viện hơn. Cargo cung cấp một tính năng có tên là _workspaces_ để giúp quản lý nhiều package có liên quan, được phát triển song song với nhau.

### Tạo một Workspace

Một _workspace_ là tập hợp các package dùng chung một tệp _Cargo.lock_ và thư mục đầu ra. Hãy tạo một dự án sử dụng workspace — chúng ta sẽ dùng mã đơn giản để có thể tập trung vào cấu trúc của workspace. Có nhiều cách tổ chức workspace, nên chúng ta sẽ chỉ giới thiệu một cách phổ biến. Workspace của chúng ta sẽ gồm một crate nhị phân và hai crate thư viện. Crate nhị phân, cung cấp chức năng chính, sẽ phụ thuộc vào hai crate thư viện. Một crate thư viện sẽ cung cấp hàm `add_one`, còn crate kia sẽ cung cấp hàm `add_two`. Cả ba crate này sẽ thuộc cùng một workspace. Trước tiên, hãy tạo một thư mục mới cho workspace:

```console
$ mkdir add
$ cd add
```

Tiếp theo, trong thư mục _add_, chúng ta tạo tệp _Cargo.toml_ để cấu hình toàn bộ workspace. Tệp này sẽ không có phần `[package]`. Thay vào đó, tệp sẽ bắt đầu bằng phần `[workspace]`, cho phép chúng ta thêm các thành viên vào workspace. Chúng ta cũng chủ động sử dụng phiên bản mới nhất của thuật toán phân giải của Cargo trong workspace bằng cách đặt giá trị `resolver` thành `"3"`:

<span class="filename">Tên tệp: Cargo.toml</span>

```toml
{{#include ../listings/ch14-more-about-cargo/no-listing-01-workspace/add/Cargo.toml}}
```

Tiếp theo, chúng ta sẽ tạo crate nhị phân `adder` bằng cách chạy `cargo new` trong thư mục _add_:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/output-only-01-adder-crate/add
remove `members = ["adder"]` from Cargo.toml
rm -rf adder
cargo new adder
sao chép kết quả bên dưới
-->

```console
$ cargo new adder
     Created binary (application) `adder` package
      Adding `adder` as member of workspace at `file:///projects/add`
```

Khi chạy `cargo new` bên trong một workspace, package mới được tạo cũng sẽ tự động được thêm vào khóa `members` trong phần định nghĩa `[workspace]` của tệp _Cargo.toml_ trong workspace, như sau:

```toml
{{#include ../listings/ch14-more-about-cargo/output-only-01-adder-crate/add/Cargo.toml}}
```

Đến đây, chúng ta có thể build workspace bằng cách chạy `cargo build`. Các tệp trong thư mục _add_ của bạn sẽ trông như sau:

```text
├── Cargo.lock
├── Cargo.toml
├── adder
│   ├── Cargo.toml
│   └── src
│       └── main.rs
└── target
```

Workspace có một thư mục _target_ ở cấp cao nhất để chứa các tạo phẩm đã biên dịch; package `adder` không có thư mục _target_ riêng. Ngay cả khi chạy `cargo build` từ bên trong thư mục _adder_, các tạo phẩm đã biên dịch vẫn sẽ nằm trong _add/target_ thay vì _add/adder/target_. Cargo tổ chức thư mục _target_ trong workspace theo cách này vì các crate trong workspace được thiết kế để phụ thuộc lẫn nhau. Nếu mỗi crate có thư mục _target_ riêng, mỗi crate sẽ phải biên dịch lại các crate khác trong workspace để đặt các tạo phẩm vào thư mục _target_ của riêng mình. Việc dùng chung một thư mục _target_ giúp các crate tránh phải build lại không cần thiết.

### Tạo Package Thứ Hai trong Workspace

Tiếp theo, hãy tạo một package thành viên khác trong workspace và đặt tên là `add_one`. Tạo một crate thư viện mới có tên `add_one`:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/output-only-02-add-one/add
remove `"add_one"` from `members` list in Cargo.toml
rm -rf add_one
cargo new add_one --lib
sao chép kết quả bên dưới
-->

```console
$ cargo new add_one --lib
     Created library `add_one` package
      Adding `add_one` as member of workspace at `file:///projects/add`
```

Giờ đây, tệp _Cargo.toml_ cấp cao nhất sẽ bao gồm đường dẫn _add_one_ trong danh sách `members`:

<span class="filename">Tên tệp: Cargo.toml</span>

```toml
{{#include ../listings/ch14-more-about-cargo/no-listing-02-workspace-with-two-crates/add/Cargo.toml}}
```

Thư mục _add_ của bạn giờ sẽ có các thư mục và tệp sau:

```text
├── Cargo.lock
├── Cargo.toml
├── add_one
│   ├── Cargo.toml
│   └── src
│       └── lib.rs
├── adder
│   ├── Cargo.toml
│   └── src
│       └── main.rs
└── target
```

Trong tệp _add_one/src/lib.rs_, hãy thêm một hàm `add_one`:

<span class="filename">Tên tệp: add_one/src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch14-more-about-cargo/no-listing-02-workspace-with-two-crates/add/add_one/src/lib.rs}}
```

Giờ đây, chúng ta có thể để package `adder` chứa crate nhị phân phụ thuộc vào package `add_one` chứa thư viện. Trước tiên, chúng ta cần thêm phần phụ thuộc theo đường dẫn vào `add_one` trong _adder/Cargo.toml_.

<span class="filename">Tên tệp: adder/Cargo.toml</span>

```toml
{{#include ../listings/ch14-more-about-cargo/no-listing-02-workspace-with-two-crates/add/adder/Cargo.toml:6:7}}
```

Cargo không giả định rằng các crate trong workspace sẽ phụ thuộc lẫn nhau, vì vậy chúng ta cần khai báo rõ các mối quan hệ phụ thuộc.

Tiếp theo, hãy dùng hàm `add_one` (từ crate `add_one`) trong crate `adder`. Mở tệp _adder/src/main.rs_ và sửa hàm `main` để gọi hàm `add_one`, như trong Liệt kê 14-7.

<Listing number="14-7" file-name="adder/src/main.rs" caption="Using the `add_one` library crate from the `adder` crate">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-07/add/adder/src/main.rs}}
```

</Listing>

Hãy build workspace bằng cách chạy `cargo build` trong thư mục _add_ cấp cao nhất!

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/listing-14-07/add
cargo build
sao chép kết quả bên dưới; script cập nhật kết quả không xử lý đúng các thư mục con trong đường dẫn
-->

```console
$ cargo build
   Compiling add_one v0.1.0 (file:///projects/add/add_one)
   Compiling adder v0.1.0 (file:///projects/add/adder)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.22s
```

Để chạy crate nhị phân từ thư mục _add_, chúng ta có thể chỉ định package trong workspace muốn chạy bằng cách dùng đối số `-p` cùng với tên package bằng `cargo run`:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/listing-14-07/add
cargo run -p adder
sao chép kết quả bên dưới; script cập nhật kết quả không xử lý đúng các thư mục con trong đường dẫn
-->

```console
$ cargo run -p adder
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running `target/debug/adder`
Hello, world! 10 plus one is 11!
```

Lệnh này chạy mã trong _adder/src/main.rs_, vốn phụ thuộc vào crate `add_one`.

<!-- Old headings. Do not remove or links may break. -->

<a id="depending-on-an-external-package-in-a-workspace"></a>

### Phụ Thuộc vào một Package Bên Ngoài

Lưu ý rằng workspace chỉ có một tệp _Cargo.lock_ ở cấp cao nhất, thay vì mỗi thư mục crate có một tệp _Cargo.lock_ riêng. Điều này đảm bảo tất cả các crate đều dùng cùng một phiên bản của mọi phần phụ thuộc. Nếu thêm package `rand` vào các tệp _adder/Cargo.toml_ và _add_one/Cargo.toml_, Cargo sẽ phân giải cả hai thành cùng một phiên bản của `rand` và ghi thông tin đó vào tệp _Cargo.lock_ duy nhất. Việc để tất cả crate trong workspace dùng cùng các phần phụ thuộc giúp chúng luôn tương thích với nhau. Hãy thêm crate `rand` vào phần `[dependencies]` trong tệp _add_one/Cargo.toml_ để chúng ta có thể dùng crate `rand` trong crate `add_one`:

<!-- Khi cập nhật phiên bản `rand` được sử dụng, hãy cập nhật cả phiên bản `rand` được sử dụng trong các tệp sau để chúng đồng nhất:

* ch01-01-installation.md
* ch02-00-guessing-game-tutorial.md
* ch07-04-bringing-paths-into-scope-with-the-use-keyword.md
-->

<span class="filename">Tên tệp: add_one/Cargo.toml</span>

```toml
{{#include ../listings/ch14-more-about-cargo/no-listing-03-workspace-with-external-dependency/add/add_one/Cargo.toml:6:7}}
```

Giờ đây, chúng ta có thể thêm `use rand;` vào tệp _add_one/src/lib.rs_. Khi build toàn bộ workspace bằng cách chạy `cargo build` trong thư mục _add_, Cargo sẽ tải về và biên dịch crate `rand`. Chúng ta sẽ nhận được một cảnh báo vì không tham chiếu đến `rand` mà chúng ta đã đưa vào phạm vi:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/no-listing-03-workspace-with-external-dependency/add
cargo build
sao chép kết quả bên dưới; script cập nhật kết quả không xử lý đúng các thư mục con trong đường dẫn
-->

```console
$ cargo build
    Updating crates.io index
  Downloaded rand v0.10.1
   --snip--
   Compiling rand v0.10.1
   Compiling add_one v0.1.0 (file:///projects/add/add_one)
warning: unused import: `rand`
 --> add_one/src/lib.rs:1:5
  |
1 | use rand;
  |     ^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `add_one` (lib) generated 1 warning (run `cargo fix --lib -p add_one` to apply 1 suggestion)
   Compiling adder v0.1.0 (file:///projects/add/adder)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.95s
```

Tệp _Cargo.lock_ cấp cao nhất giờ chứa thông tin về phần phụ thuộc của `add_one` vào `rand`. Tuy nhiên, dù `rand` được dùng ở đâu đó trong workspace, chúng ta không thể dùng nó trong các crate khác của workspace trừ khi cũng thêm `rand` vào tệp _Cargo.toml_ của chúng. Ví dụ, nếu thêm `use rand;` vào tệp _adder/src/main.rs_ của package `adder`, chúng ta sẽ gặp lỗi:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/output-only-03-use-rand/add
cargo build
sao chép kết quả bên dưới; script cập nhật kết quả không xử lý đúng các thư mục con trong đường dẫn
-->

```console
$ cargo build
  --snip--
   Compiling adder v0.1.0 (file:///projects/add/adder)
error[E0432]: unresolved import `rand`
 --> adder/src/main.rs:2:5
  |
2 | use rand;
  |     ^^^^ no external crate `rand`
```

Để khắc phục, hãy chỉnh sửa tệp _Cargo.toml_ của package `adder` và khai báo rằng `rand` cũng là một phần phụ thuộc của package đó. Việc build package `adder` sẽ thêm `rand` vào danh sách phần phụ thuộc của `adder` trong _Cargo.lock_, nhưng sẽ không tải thêm bản sao nào của `rand`. Cargo sẽ đảm bảo mọi crate trong mọi package của workspace có sử dụng package `rand` đều dùng cùng một phiên bản, miễn là chúng khai báo các phiên bản `rand` tương thích. Nhờ vậy, chúng ta tiết kiệm dung lượng và đảm bảo các crate trong workspace tương thích với nhau.

Nếu các crate trong workspace khai báo những phiên bản không tương thích của cùng một phần phụ thuộc, Cargo sẽ phân giải từng phiên bản nhưng vẫn cố gắng dùng số phiên bản ít nhất có thể.

### Thêm Bài Kiểm Tra vào Workspace

Để cải thiện thêm, hãy thêm một bài kiểm tra cho hàm `add_one::add_one` trong crate `add_one`:

<span class="filename">Tên tệp: add_one/src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch14-more-about-cargo/no-listing-04-workspace-with-tests/add/add_one/src/lib.rs}}
```

Giờ hãy chạy `cargo test` trong thư mục _add_ cấp cao nhất. Khi chạy `cargo test` trong một workspace có cấu trúc như thế này, Cargo sẽ chạy các bài kiểm tra cho tất cả crate trong workspace:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/no-listing-04-workspace-with-tests/add
cargo test
sao chép kết quả bên dưới; script cập nhật kết quả không xử lý đúng các thư mục con trong đường dẫn
-->

```console
$ cargo test
   Compiling add_one v0.1.0 (file:///projects/add/add_one)
   Compiling adder v0.1.0 (file:///projects/add/adder)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.20s
     Running unittests src/lib.rs (target/debug/deps/add_one-93c49ee75dc46543)

running 1 test
test tests::it_works ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/adder-3a47283c568d2b6a)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests add_one

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Phần đầu tiên của đầu ra cho thấy bài kiểm thử `it_works` trong
crate `add_one` đã chạy thành công. Phần tiếp theo cho thấy không tìm thấy bài kiểm thử nào trong
crate `adder`, rồi phần cuối cùng cho thấy không tìm thấy bài kiểm thử tài liệu nào
trong crate `add_one`.

Chúng ta cũng có thể chạy bài kiểm thử cho một crate cụ thể trong workspace từ
thư mục cấp cao nhất bằng cách sử dụng flag `-p` và chỉ định tên crate
mà chúng ta muốn kiểm thử:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/no-listing-04-workspace-with-tests/add
cargo test -p add_one
copy output below; the output updating script doesn't handle subdirectories in paths properly
-->

```console
$ cargo test -p add_one
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running unittests src/lib.rs (target/debug/deps/add_one-93c49ee75dc46543)

running 1 test
test tests::it_works ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests add_one

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Đầu ra này cho thấy `cargo test` chỉ chạy các bài kiểm thử cho crate `add_one` và
không chạy các bài kiểm thử của crate `adder`.

Nếu bạn phát hành các crate trong workspace lên
[crates.io](https://crates.io/)<!-- ignore -->, bạn sẽ cần phát hành riêng
từng crate trong workspace. Giống như `cargo test`, chúng ta có thể phát hành một
crate cụ thể trong workspace bằng cách sử dụng flag `-p` và chỉ định tên
crate mà chúng ta muốn phát hành.

Để luyện tập thêm, hãy thêm một crate `add_two` vào workspace này theo cách tương tự
như crate `add_one`!

Khi dự án phát triển, hãy cân nhắc sử dụng workspace: Nó cho phép bạn làm việc với
các thành phần nhỏ hơn, dễ hiểu hơn thay vì một khối mã lớn.
Ngoài ra, việc giữ các crate trong một workspace có thể giúp việc phối hợp giữa
các crate dễ dàng hơn nếu chúng thường được thay đổi cùng lúc.