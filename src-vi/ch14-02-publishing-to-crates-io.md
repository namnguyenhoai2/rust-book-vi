## Đăng tải Crate lên Crates.io

Chúng ta đã sử dụng các package từ [crates.io](https://crates.io/)<!-- ignore --> làm
dependencies cho dự án, nhưng bạn cũng có thể chia sẻ mã của mình với người khác
bằng cách đăng tải các package của riêng mình. Registry crate tại
[crates.io](https://crates.io/)<!-- ignore --> phân phối mã nguồn của
các package, vì vậy nơi này chủ yếu lưu trữ mã nguồn mở.

Rust và Cargo có các tính năng giúp mọi người dễ tìm và sử dụng package mà bạn
đăng tải hơn. Tiếp theo, chúng ta sẽ tìm hiểu một số tính năng này rồi giải thích
cách đăng tải package.

### Viết các chú thích tài liệu hữu ích

Tài liệu chính xác cho package sẽ giúp người dùng khác biết cách thức và thời điểm
sử dụng package, vì vậy bạn nên dành thời gian viết tài liệu. Trong Chương
3, chúng ta đã thảo luận về cách chú thích mã Rust bằng hai dấu gạch chéo, `//`. Rust cũng có
một loại chú thích riêng dành cho tài liệu, thường được gọi là
_chú thích tài liệu_, có thể tạo tài liệu HTML. HTML
hiển thị nội dung của chú thích tài liệu cho các mục API công khai, dành cho
lập trình viên muốn tìm hiểu cách _sử dụng_ crate của bạn, chứ không phải cách
crate được _triển khai_.

Chú thích tài liệu dùng ba dấu gạch chéo, `///`, thay vì hai dấu, đồng thời hỗ trợ
cú pháp Markdown để định dạng văn bản. Đặt chú thích tài liệu ngay trước mục mà chúng
mô tả. Listing 14-1 cho thấy chú thích tài liệu cho một hàm `add_one` trong crate có tên là `my_crate`.

<Listing number="14-1" file-name="src/lib.rs" caption="A documentation comment for a function">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-01/src/lib.rs}}
```

</Listing>

Ở đây, chúng ta mô tả chức năng của hàm `add_one`, bắt đầu một
phần có tiêu đề `Examples`, rồi cung cấp mã minh họa cách sử dụng
hàm `add_one`. Ta có thể tạo tài liệu HTML từ chú thích tài liệu này bằng cách chạy `cargo doc`. Lệnh này chạy công cụ `rustdoc` được phân phối cùng Rust và đặt tài liệu HTML đã tạo vào thư mục _target/doc_.

Để tiện lợi, chạy `cargo doc --open` sẽ tạo HTML cho tài liệu của crate hiện tại
(cũng như tài liệu của tất cả các dependencies của crate) và mở kết quả trong
trình duyệt web. Truy cập hàm `add_one`, bạn sẽ thấy văn bản trong chú thích tài liệu được
hiển thị như thế nào, như trong Hình 14-1.

<img alt="Rendered HTML documentation for the `add_one` function of `my_crate`" src="img/trpl14-01.png" class="center" />

<span class="caption">Hình 14-1: Tài liệu HTML cho hàm `add_one`</span>

#### Các phần thường dùng

Chúng ta đã dùng tiêu đề Markdown `# Examples` trong Listing 14-1 để tạo một phần
trong HTML có tiêu đề “Examples”. Sau đây là một số phần khác mà tác giả crate
thường dùng trong tài liệu:

- **Panics**: Đây là những tình huống mà hàm được mô tả có thể gây panic. Những người gọi hàm không muốn chương trình của mình bị panic nên đảm bảo không gọi hàm trong các tình huống này.
- **Errors**: Nếu hàm trả về `Result`, việc mô tả các loại lỗi có thể xảy ra và những điều kiện có thể khiến các lỗi đó được trả về sẽ giúp người gọi viết mã để xử lý từng loại lỗi theo những cách khác nhau.
- **Safety**: Nếu việc gọi hàm `unsafe` là không an toàn (chúng ta sẽ thảo luận về tính không an toàn trong Chương 20), cần có một phần giải thích lý do hàm không an toàn và nêu rõ các bất biến mà hàm yêu cầu người gọi phải duy trì.

Hầu hết chú thích tài liệu không cần tất cả các phần này, nhưng đây là danh sách
kiểm tra hữu ích để nhắc bạn về những khía cạnh trong mã mà người dùng sẽ muốn
tìm hiểu.

#### Chú thích tài liệu dùng làm bài kiểm tra

Thêm các khối mã ví dụ vào chú thích tài liệu có thể giúp minh họa cách sử dụng
thư viện của bạn, đồng thời còn có một lợi ích khác: Chạy `cargo test` sẽ
chạy các ví dụ mã trong tài liệu của bạn như các bài kiểm tra! Không gì tốt hơn
tài liệu có kèm ví dụ. Nhưng cũng không gì tệ hơn những ví dụ không chạy được
vì mã đã thay đổi kể từ khi tài liệu được viết. Nếu chạy
`cargo test` với tài liệu cho hàm `add_one` trong Listing
14-1, chúng ta sẽ thấy một phần trong kết quả kiểm tra trông như sau:

<!-- manual-regeneration
cd listings/ch14-more-about-cargo/listing-14-01/
cargo test
copy just the doc-tests section below
-->

```text
   Doc-tests my_crate

running 1 test
test src/lib.rs - add_one (line 5) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
```

Giờ đây, nếu chúng ta thay đổi hàm hoặc ví dụ khiến `assert_eq!`
trong ví dụ bị panic, rồi chạy lại `cargo test`, ta sẽ thấy các bài kiểm tra tài liệu phát hiện ví dụ và mã không còn đồng bộ với nhau!

<!-- Old headings. Do not remove or links may break. -->

<a id="commenting-contained-items"></a>

#### Chú thích cho mục chứa

Kiểu chú thích tài liệu `//!` thêm tài liệu cho mục *chứa*
chú thích, thay vì các mục *theo sau* chú thích. Thông thường, chúng ta dùng
loại chú thích này bên trong tệp gốc của crate (theo quy ước là _src/lib.rs_)
hoặc bên trong một module để mô tả toàn bộ crate hoặc module.

Ví dụ, để thêm tài liệu mô tả mục đích của crate `my_crate`
chứa hàm `add_one`, chúng ta thêm chú thích tài liệu bắt đầu bằng `//!` vào đầu tệp _src/lib.rs_, như trong Listing
14-2.

<Listing number="14-2" file-name="src/lib.rs" caption="The documentation for the `my_crate` crate as a whole">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-02/src/lib.rs:here}}
```

</Listing>

Hãy chú ý rằng không có mã nào sau dòng cuối cùng bắt đầu bằng `//!`. Vì
chúng ta bắt đầu chú thích bằng `//!` thay vì `///`, nên chúng ta đang mô tả mục
chứa chú thích này chứ không phải một mục theo sau chú thích. Trong
trường hợp này, mục đó là tệp _src/lib.rs_, tức gốc của crate. Các chú thích
này mô tả toàn bộ crate.

Khi chạy `cargo doc --open`, các chú thích này sẽ hiển thị ở trang đầu
của tài liệu cho `my_crate`, phía trên danh sách các mục công khai trong
crate, như trong Hình 14-2.

Chú thích tài liệu bên trong các mục đặc biệt hữu ích khi mô tả crate và
module. Hãy dùng chúng để giải thích mục đích tổng thể của phần chứa, giúp
người dùng hiểu cách tổ chức crate.

<img alt="Rendered HTML documentation with a comment for the crate as a whole" src="img/trpl14-02.png" class="center" />

<span class="caption">Hình 14-2: Tài liệu đã được kết xuất cho `my_crate`,
bao gồm chú thích mô tả toàn bộ crate</span>

<!-- Old headings. Do not remove or links may break. -->

<a id="exporting-a-convenient-public-api-with-pub-use"></a>

### Xuất API công khai thuận tiện

Cấu trúc API công khai là một điều cần cân nhắc kỹ khi đăng tải
crate. Những người sử dụng crate của bạn không quen thuộc với cấu trúc này như bạn,
và có thể gặp khó khăn khi tìm những thành phần họ muốn dùng nếu crate có hệ
thống phân cấp module phức tạp.

Trong Chương 7, chúng ta đã tìm hiểu cách công khai các mục bằng từ khóa `pub`, và
cách đưa các mục vào phạm vi bằng từ khóa `use`. Tuy nhiên, cấu trúc
phù hợp với bạn khi phát triển crate có thể không thuận tiện cho người dùng.
Bạn có thể muốn sắp xếp các struct theo một hệ thống phân cấp nhiều cấp, nhưng
khi đó những người muốn dùng một kiểu bạn đã định nghĩa sâu trong hệ thống phân cấp
có thể khó nhận ra kiểu đó tồn tại. Họ cũng có thể thấy phiền khi phải nhập `use
my_crate::some_module::another_module::UsefulType;` rather than `use
my_crate::UsefulType;`.

Tin tốt là nếu cấu trúc _không_ thuận tiện để người khác sử dụng từ một thư viện
khác, bạn không cần sắp xếp lại cấu trúc nội bộ: Thay vào đó, bạn có thể tái xuất
các mục để tạo ra cấu trúc công khai khác với cấu trúc riêng tư bằng cách dùng `pub use`. *Tái xuất* là đưa một mục công khai ở vị trí này ra công khai tại một vị trí khác, như thể mục đó được định nghĩa ngay tại vị trí kia.

Ví dụ, giả sử chúng ta tạo một thư viện có tên là `art` để mô hình hóa các khái niệm nghệ thuật.
Thư viện này có hai module: module `kinds` chứa hai enum
có tên là `PrimaryColor` và `SecondaryColor`, còn module `utils` chứa một
hàm có tên là `mix`, như trong Listing 14-3.

<Listing number="14-3" file-name="src/lib.rs" caption="An `art` library with items organized into `kinds` and `utils` modules">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-03/src/lib.rs:here}}
```

</Listing>

Hình 14-3 cho thấy trang đầu tài liệu cho crate này do `cargo doc` tạo ra sẽ trông như thế nào.

<img alt="Rendered documentation for the `art` crate that lists the `kinds` and `utils` modules" src="img/trpl14-03.png" class="center" />

<span class="caption">Hình 14-3: Trang đầu tài liệu cho `art`, liệt kê các module `kinds` và `utils`</span>

Lưu ý rằng các kiểu `PrimaryColor` và `SecondaryColor` không được liệt kê trên
trang đầu, hàm `mix` cũng vậy. Chúng ta phải nhấp vào `kinds` và `utils` để
xem các mục này.

Một crate khác phụ thuộc vào thư viện này sẽ cần các câu lệnh `use` để
đưa các mục từ `art` vào phạm vi, đồng thời chỉ rõ cấu trúc module hiện
đang được định nghĩa. Listing 14-4 cho thấy ví dụ về một crate sử dụng các mục
`PrimaryColor` và `mix` từ crate `art`.

<Listing number="14-4" file-name="src/main.rs" caption="A crate using the `art` crate’s items with its internal structure exported">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-04/src/main.rs}}
```

</Listing>

Tác giả của đoạn mã trong Listing 14-4, sử dụng crate `art`, đã phải tìm hiểu rằng `PrimaryColor` nằm trong module `kinds` và `mix` nằm trong module `utils`. Cấu trúc module của crate `art` phù hợp với các nhà phát triển làm việc trên crate `art` hơn là những người sử dụng crate đó. Cấu trúc nội bộ không cung cấp thông tin hữu ích nào cho người muốn tìm hiểu cách sử dụng crate `art`, mà còn gây nhầm lẫn vì những nhà phát triển sử dụng crate phải tự tìm xem cần tra cứu ở đâu và phải chỉ định tên module trong các câu lệnh `use`.

Để loại bỏ tổ chức nội bộ khỏi API công khai, ta có thể sửa mã crate `art` trong Listing 14-3 bằng cách thêm các câu lệnh `pub use` để tái xuất các mục ở cấp cao nhất, như trong Listing 14-5.

<Listing number="14-5" file-name="src/lib.rs" caption="Adding `pub use` statements to re-export items">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-05/src/lib.rs:here}}
```

</Listing>

Tài liệu API mà `cargo doc` tạo cho crate này giờ sẽ liệt kê và liên kết đến các mục được tái xuất ngay trên trang đầu, như trong Figure 14-4, giúp tìm các kiểu `PrimaryColor` và `SecondaryColor`, cũng như hàm `mix`, dễ dàng hơn.

<img alt="Rendered documentation for the `art` crate with the re-exports on the front page" src="img/trpl14-04.png" class="center" />

<span class="caption">Figure 14-4: Trang đầu của tài liệu cho `art`
liệt kê các mục được tái xuất</span>

Người dùng crate `art` vẫn có thể xem và sử dụng cấu trúc nội bộ trong Listing 14-3 như minh họa ở Listing 14-4, hoặc dùng cấu trúc thuận tiện hơn trong Listing 14-5 như minh họa ở Listing 14-6.

<Listing number="14-6" file-name="src/main.rs" caption="A program using the re-exported items from the `art` crate">

```rust,ignore
{{#rustdoc_include ../listings/ch14-more-about-cargo/listing-14-06/src/main.rs:here}}
```

</Listing>

Trong trường hợp có nhiều module lồng nhau, việc tái xuất các kiểu ở cấp cao nhất bằng `pub use` có thể cải thiện đáng kể trải nghiệm của người dùng crate. Một cách sử dụng phổ biến khác của `pub use` là tái xuất các định nghĩa của dependency trong crate hiện tại, để đưa những định nghĩa đó vào API công khai của crate bạn.

Tạo một cấu trúc API công khai hữu ích thiên về nghệ thuật hơn là khoa học, và bạn có thể lặp lại quá trình này để tìm ra API phù hợp nhất với người dùng. Việc chọn `pub use` giúp bạn linh hoạt trong cách tổ chức crate nội bộ và tách biệt cấu trúc nội bộ đó khỏi những gì bạn cung cấp cho người dùng. Hãy xem mã nguồn của một số crate bạn đã cài đặt để biết cấu trúc nội bộ của chúng có khác với API công khai hay không.

### Thiết lập tài khoản Crates.io

Trước khi có thể xuất bản crate, bạn cần tạo tài khoản trên
[crates.io](https://crates.io/)<!-- ignore --> và lấy API token. Để làm vậy,
hãy truy cập trang chủ tại [crates.io](https://crates.io/)<!-- ignore --> rồi đăng nhập
bằng tài khoản GitHub. (Hiện tại, tài khoản GitHub là yêu cầu bắt buộc, nhưng
trang web có thể hỗ trợ các cách tạo tài khoản khác trong tương lai.) Sau khi
đăng nhập, hãy truy cập phần cài đặt tài khoản tại
[https://crates.io/me/](https://crates.io/me/)<!-- ignore --> và lấy
API key. Sau đó, chạy lệnh `cargo login` và dán API key khi được nhắc, như sau:

```console
$ cargo login
abcdefghijklmnopqrstuvwxyz012345
```

Lệnh này sẽ thông báo API token cho Cargo và lưu token trên máy của bạn trong
_~/.cargo/credentials.toml_. Lưu ý rằng token này là bí mật: Đừng chia sẻ
nó với bất kỳ ai. Nếu vì bất kỳ lý do gì mà bạn chia sẻ token, hãy thu hồi
token đó và tạo token mới trên [crates.io](https://crates.io/)<!-- ignore
-->.

### Thêm metadata vào crate mới

Giả sử bạn có một crate muốn xuất bản. Trước khi xuất bản, bạn cần thêm một số
metadata vào phần `[package]` trong tệp _Cargo.toml_ của crate.

Crate của bạn cần có một tên duy nhất. Khi phát triển crate trên máy, bạn có
thể đặt tên tùy ý. Tuy nhiên, tên crate trên
[crates.io](https://crates.io/)<!-- ignore --> được cấp theo nguyên tắc ai đến trước
được phục vụ trước. Khi một tên crate đã được sử dụng, không ai khác có thể
xuất bản crate với tên đó. Trước khi thử xuất bản crate, hãy tìm kiếm tên bạn
muốn dùng. Nếu tên đó đã được sử dụng, bạn cần tìm một tên khác và sửa trường
`name` trong tệp _Cargo.toml_ ở phần `[package]` để dùng tên mới khi xuất bản, như sau:

<span class="filename">Tên tệp: Cargo.toml</span>

```toml
[package]
name = "guessing_game"
```

Ngay cả khi đã chọn một tên duy nhất, khi chạy `cargo publish` để xuất bản
crate lúc này, bạn vẫn sẽ nhận được cảnh báo rồi đến lỗi:

<!-- manual-regeneration
Create a new package with an unregistered name, making no further modifications
  to the generated package, so it is missing the description and license fields.
cargo publish
copy just the relevant lines below
-->

```console
$ cargo publish
    Updating crates.io index
warning: manifest has no description, license, license-file, documentation, homepage or repository.
See https://doc.rust-lang.org/cargo/reference/manifest.html#package-metadata for more info.
--snip--
error: failed to publish to registry at https://crates.io

Caused by:
  the remote server responded with an error (status 400 Bad Request): missing or empty metadata fields: description, license. Please see https://doc.rust-lang.org/cargo/reference/manifest.html for more information on configuring these fields
```

Lỗi xảy ra vì bạn đang thiếu một số thông tin thiết yếu: Cần có phần mô tả và
giấy phép để mọi người biết crate của bạn làm gì và họ có thể sử dụng crate
theo những điều khoản nào. Trong _Cargo.toml_, hãy thêm phần mô tả dài một
hoặc hai câu, vì phần này sẽ xuất hiện cùng crate trong kết quả tìm kiếm. Với
trường `license`, bạn cần cung cấp _giá trị định danh giấy phép_.
[Danh sách Software Package Data Exchange (SPDX) của Linux Foundation][spdx]
liệt kê các định danh bạn có thể dùng làm giá trị này. Ví dụ: để chỉ định rằng
bạn cấp phép cho crate theo MIT License, hãy thêm định danh `MIT`:

<span class="filename">Tên tệp: Cargo.toml</span>

```toml
[package]
name = "guessing_game"
license = "MIT"
```

Nếu muốn sử dụng giấy phép không có trong SPDX, bạn cần đặt nội dung giấy phép
vào một tệp, thêm tệp đó vào dự án, rồi dùng `license-file` để chỉ định tên tệp đó thay vì dùng khóa
`license`.

Hướng dẫn chọn giấy phép phù hợp cho dự án nằm ngoài phạm vi của cuốn sách
này. Nhiều người trong cộng đồng Rust cấp phép cho dự án theo cách tương tự
như Rust, bằng cách sử dụng giấy phép kép `MIT OR Apache-2.0`. Cách làm này
cho thấy bạn cũng có thể chỉ định nhiều định danh giấy phép, phân tách bằng
`OR`, để dùng nhiều giấy phép cho dự án.

Sau khi thêm tên duy nhất, phiên bản, phần mô tả và giấy phép, tệp
_Cargo.toml_ của một dự án sẵn sàng xuất bản có thể trông như sau:

<span class="filename">Tên tệp: Cargo.toml</span>

```toml
[package]
name = "guessing_game"
version = "0.1.0"
edition = "2024"
description = "A fun game where you guess what number the computer has chosen."
license = "MIT OR Apache-2.0"

[dependencies]
```

[Tài liệu của Cargo](https://doc.rust-lang.org/cargo/) mô tả các metadata khác mà bạn có thể chỉ định để giúp người khác dễ tìm và sử dụng crate hơn.

### Xuất bản lên Crates.io

Giờ đây, khi đã tạo tài khoản, lưu API token, chọn tên cho crate và chỉ định
metadata bắt buộc, bạn đã sẵn sàng xuất bản!
Việc xuất bản crate sẽ tải một phiên bản cụ thể lên
[crates.io](https://crates.io/)<!-- ignore --> để người khác sử dụng.

Hãy cẩn thận, vì việc xuất bản là _vĩnh viễn_. Phiên bản đã xuất bản không thể
bị ghi đè, và mã nguồn không thể bị xóa trừ một số trường hợp nhất định. Một
mục tiêu quan trọng của Crates.io là lưu trữ mã nguồn lâu dài để các bản build
của mọi dự án phụ thuộc vào crate từ
[crates.io](https://crates.io/)<!-- ignore --> vẫn tiếp tục hoạt động. Cho phép xóa
phiên bản sẽ khiến mục tiêu đó không thể thực hiện được. Tuy nhiên, không có
giới hạn về số phiên bản crate bạn có thể xuất bản.

Chạy lại lệnh `cargo publish`. Lần này lệnh sẽ chạy thành công:

<!-- manual-regeneration
go to some valid crate, publish a new version
cargo publish
copy just the relevant lines below
-->

```console
$ cargo publish
    Updating crates.io index
   Packaging guessing_game v0.1.0 (file:///projects/guessing_game)
    Packaged 6 files, 1.2KiB (895.0B compressed)
   Verifying guessing_game v0.1.0 (file:///projects/guessing_game)
   Compiling guessing_game v0.1.0
(file:///projects/guessing_game/target/package/guessing_game-0.1.0)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.19s
   Uploading guessing_game v0.1.0 (file:///projects/guessing_game)
    Uploaded guessing_game v0.1.0 to registry `crates-io`
note: waiting for `guessing_game v0.1.0` to be available at registry
`crates-io`.
You may press ctrl-c to skip waiting; the crate should be available shortly.
   Published guessing_game v0.1.0 at registry `crates-io`
```

Xin chúc mừng! Giờ đây bạn đã chia sẻ mã nguồn của mình với cộng đồng Rust,
và bất kỳ ai cũng có thể dễ dàng thêm crate của bạn làm dependency trong dự án
của họ.

### Xuất bản phiên bản mới của crate hiện có

Khi đã thay đổi crate và sẵn sàng phát hành phiên bản mới, bạn hãy thay đổi
giá trị `version` được chỉ định trong tệp _Cargo.toml_ rồi xuất bản
lại. Dùng [các quy tắc Semantic Versioning][semver] để xác định số phiên bản
tiếp theo phù hợp dựa trên loại thay đổi bạn đã thực hiện. Sau đó, chạy
`cargo publish` để tải phiên bản mới lên.

<!-- Old headings. Do not remove or links may break. -->

<a id="removing-versions-from-cratesio-with-cargo-yank"></a>
<a id="deprecating-versions-from-cratesio-with-cargo-yank"></a>

### Ngừng sử dụng phiên bản trên Crates.io

Mặc dù không thể xóa các phiên bản crate trước đó, bạn có thể ngăn các dự án
mới thêm chúng làm dependency. Điều này hữu ích khi một phiên bản crate bị lỗi
vì lý do nào đó. Trong những trường hợp như vậy, Cargo hỗ trợ đánh dấu một
phiên bản crate là yanked.

_Đánh dấu phiên bản là yanked_ sẽ ngăn các dự án mới phụ thuộc vào phiên bản
đó, đồng thời cho phép mọi dự án hiện có đang phụ thuộc vào phiên bản đó tiếp
tục hoạt động. Về cơ bản, việc này có nghĩa là các dự án có tệp _Cargo.lock_
sẽ không bị ảnh hưởng, còn các tệp _Cargo.lock_ được tạo trong tương lai sẽ
không sử dụng phiên bản đã bị đánh dấu yanked.

Để đánh dấu một phiên bản crate là yanked, hãy chạy `cargo yank` trong thư mục của
crate mà bạn đã xuất bản trước đó và chỉ định phiên bản muốn đánh dấu. Ví dụ,
nếu chúng ta đã xuất bản crate tên `guessing_game` phiên bản
1.0.1 và muốn đánh dấu phiên bản đó là yanked, ta sẽ chạy lệnh sau trong thư
mục dự án của `guessing_game`:

<!-- manual-regeneration:
cargo yank carol-test --version 2.1.0
cargo yank carol-test --version 2.1.0 --undo
-->

```console
$ cargo yank --vers 1.0.1
    Updating crates.io index
        Yank guessing_game@1.0.1
```

Bằng cách thêm `--undo` vào lệnh, bạn cũng có thể hoàn tác thao tác rút phiên bản và cho phép các dự án lại phụ thuộc vào phiên bản đó:

```console
$ cargo yank --vers 1.0.1 --undo
    Updating crates.io index
      Unyank guessing_game@1.0.1
```

Thao tác rút phiên bản _không_ xóa bất kỳ đoạn mã nào. Ví dụ, thao tác này không thể xóa các bí mật vô tình được tải lên. Nếu điều đó xảy ra, bạn phải đặt lại các bí mật đó ngay lập tức.

[spdx]: https://spdx.org/licenses/
[semver]: https://semver.org/