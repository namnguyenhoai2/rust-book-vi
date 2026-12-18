# Lập trình trò chơi đoán số

Hãy cùng bắt đầu tìm hiểu Rust qua một dự án thực hành! Chương này giới thiệu một vài khái niệm Rust phổ biến bằng cách hướng dẫn bạn cách sử dụng chúng trong một chương trình thực tế. Bạn sẽ tìm hiểu về `let`, `match`, phương thức, hàm liên kết (associated function), external crate và nhiều nội dung khác! Trong các chương tiếp theo, chúng ta sẽ tìm hiểu những ý tưởng này chi tiết hơn. Trong chương này, bạn chỉ cần thực hành các kiến thức nền tảng.

Chúng ta sẽ triển khai một bài toán lập trình kinh điển dành cho người mới bắt đầu: trò chơi đoán số. Trò chơi hoạt động như sau: Chương trình sẽ tạo một số nguyên ngẫu nhiên trong khoảng từ 1 đến 100. Sau đó, chương trình nhắc người chơi nhập một số dự đoán. Khi người chơi nhập số, chương trình sẽ cho biết số đó quá thấp hay quá cao. Nếu đoán đúng, trò chơi sẽ in lời chúc mừng rồi kết thúc.

## Thiết lập dự án mới

Để thiết lập một dự án mới, hãy vào thư mục _projects_ mà bạn đã tạo ở Chương 1, rồi dùng Cargo tạo một dự án mới như sau:

```console
$ cargo new guessing_game
$ cd guessing_game
```

Lệnh đầu tiên, `cargo new`, nhận tên dự án (`guessing_game`) làm đối số thứ nhất. Lệnh thứ hai chuyển đến thư mục của dự án mới.

Hãy xem tệp _Cargo.toml_ vừa được tạo:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial
rm -rf no-listing-01-cargo-new
cargo new no-listing-01-cargo-new --name guessing_game
cd no-listing-01-cargo-new
cargo run > output.txt 2>&1
cd ../../..
-->

<span class="filename">Tên tệp: Cargo.toml</span>

```toml
{{#include ../listings/ch02-guessing-game-tutorial/no-listing-01-cargo-new/Cargo.toml}}
```

Như bạn đã thấy ở Chương 1, `cargo new` tạo chương trình “Hello, world!” cho bạn. Hãy xem tệp _src/main.rs_:

<span class="filename">Tên tệp: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-01-cargo-new/src/main.rs}}
```

Bây giờ, hãy biên dịch chương trình “Hello, world!” này và chạy nó trong cùng một bước bằng lệnh `cargo run`:

```console
{{#include ../listings/ch02-guessing-game-tutorial/no-listing-01-cargo-new/output.txt}}
```

Lệnh `run` rất hữu ích khi bạn cần nhanh chóng lặp lại các bước phát triển dự án, như chúng ta sẽ làm với trò chơi này: kiểm tra nhanh từng phiên bản trước khi chuyển sang phiên bản tiếp theo.

Mở lại tệp _src/main.rs_. Bạn sẽ viết toàn bộ mã trong tệp này.

## Xử lý một lần đoán

Phần đầu tiên của chương trình trò chơi đoán số sẽ yêu cầu người dùng nhập dữ liệu, xử lý dữ liệu đó và kiểm tra xem dữ liệu có đúng định dạng mong đợi hay không. Để bắt đầu, chúng ta sẽ cho phép người chơi nhập số dự đoán. Hãy nhập mã trong Danh sách 2-1 vào _src/main.rs_.

<Listing number="2-1" file-name="src/main.rs" caption="Code that gets a guess from the user and prints it">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:all}}
```

</Listing>

Đoạn mã này chứa khá nhiều thông tin, vậy hãy cùng xem qua từng dòng. Để nhận dữ liệu người dùng nhập rồi in kết quả ra, chúng ta cần đưa thư viện nhập/xuất `io` vào phạm vi sử dụng. Thư viện `io` thuộc thư viện chuẩn, được gọi là `std`:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:io}}
```

Theo mặc định, Rust có một tập hợp các thành phần được định nghĩa trong thư viện chuẩn và đưa vào phạm vi sử dụng của mọi chương trình. Tập hợp này được gọi là _prelude_ (các thành phần nhập sẵn); bạn có thể xem toàn bộ nội dung của nó [trong tài liệu về thư viện chuẩn][prelude].

Nếu kiểu bạn muốn sử dụng không có trong prelude, bạn phải đưa kiểu đó vào phạm vi sử dụng một cách tường minh bằng câu lệnh `use`. Sử dụng thư viện `std::io` cung cấp cho bạn nhiều tính năng hữu ích, trong đó có khả năng nhận dữ liệu người dùng nhập.

Như bạn đã thấy ở Chương 1, hàm `main` là điểm bắt đầu của chương trình:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:main}}
```

Cú pháp `fn` khai báo một hàm mới; cặp dấu ngoặc đơn `()` cho biết hàm không có tham số; còn dấu ngoặc nhọn `{` mở đầu phần thân hàm.

Như bạn cũng đã học ở Chương 1, `println!` là macro dùng để in một chuỗi ra màn hình:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:print}}
```

Đoạn mã này in ra lời nhắc cho biết trò chơi là gì và yêu cầu người dùng nhập dữ liệu.

### Lưu trữ giá trị bằng biến

Tiếp theo, chúng ta sẽ tạo một _biến_ để lưu dữ liệu người dùng nhập, như sau:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:string}}
```

Bây giờ chương trình bắt đầu thú vị rồi! Dòng lệnh ngắn này có khá nhiều điều đang diễn ra. Chúng ta dùng câu lệnh `let` để tạo biến. Đây là một ví dụ khác:

```rust,ignore
let apples = 5;
```

Dòng này tạo một biến mới có tên `apples` và gán giá trị `5` cho biến đó. Trong Rust, biến mặc định là bất biến, nghĩa là một khi đã gán giá trị cho biến thì giá trị đó sẽ không thay đổi. Chúng ta sẽ thảo luận chi tiết về khái niệm này trong phần [“Biến và tính khả biến”][variables-and-mutability]<!-- ignore --> ở Chương 3. Để biến có thể thay đổi, chúng ta thêm `mut` trước tên biến:

```rust,ignore
let apples = 5; // không thể thay đổi (bất biến)
let mut bananas = 5; // có thể thay đổi (khả biến)
```

> Lưu ý: Cú pháp `//` bắt đầu một chú thích kéo dài đến cuối dòng. Rust bỏ qua mọi nội dung trong chú thích. Chúng ta sẽ thảo luận chi tiết hơn về chú thích trong [Chương 3][comments]<!-- ignore -->.

Quay lại chương trình trò chơi đoán số, giờ bạn đã biết rằng `let mut guess` sẽ khai báo một biến có thể thay đổi tên là `guess`. Dấu bằng (`=`) cho Rust biết rằng chúng ta muốn gán một giá trị cho biến. Ở bên phải dấu bằng là giá trị được gán cho `guess`, tức kết quả của việc gọi `String::new`, một hàm trả về một thực thể mới thuộc kiểu `String`. [`String`][string]<!-- ignore --> là một kiểu chuỗi do thư viện chuẩn cung cấp; đây là một đoạn văn bản có thể mở rộng và được mã hóa bằng UTF-8.

Cú pháp `::` trong dòng `::new` cho biết `new` là một hàm liên kết của kiểu `String`. _Hàm liên kết_ là hàm được triển khai trên một kiểu; trong trường hợp này là `String`. Hàm `new` này tạo một chuỗi mới, rỗng. Bạn sẽ thấy hàm `new` xuất hiện trên nhiều kiểu vì đây là tên thường dùng cho hàm tạo một giá trị mới thuộc một loại nào đó.

Tóm lại, dòng `let mut guess = String::new();` đã tạo một biến có thể thay đổi và hiện đang được gán một thực thể mới, rỗng, thuộc kiểu `String`. Phù!

### Nhận dữ liệu người dùng nhập

Hãy nhớ rằng chúng ta đã đưa chức năng nhập/xuất từ thư viện chuẩn vào bằng `use std::io;` ở dòng đầu tiên của chương trình. Bây giờ, chúng ta sẽ gọi hàm `stdin` từ mô-đun `io`, hàm này cho phép chúng ta xử lý dữ liệu người dùng nhập:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:read}}
```

Nếu không nhập mô-đun `io` bằng `use std::io;` ở đầu chương trình, chúng ta vẫn có thể dùng hàm này bằng cách viết lời gọi hàm dưới dạng `std::io::stdin`. Hàm `stdin` trả về một thực thể của [`std::io::Stdin`][iostdin]<!-- ignore -->, một kiểu biểu thị handle đến đầu vào chuẩn của terminal.

Tiếp theo, dòng `.read_line(&mut guess)` gọi phương thức [`read_line`][read_line]<!-- ignore --> trên handle đầu vào chuẩn để nhận dữ liệu người dùng nhập. Chúng ta cũng truyền `&mut guess` làm đối số cho `read_line` để cho hàm biết cần lưu dữ liệu người dùng nhập vào chuỗi nào. Nhiệm vụ đầy đủ của `read_line` là lấy mọi thứ người dùng nhập vào đầu vào chuẩn rồi nối vào một chuỗi (mà không ghi đè nội dung hiện có), vì vậy chúng ta truyền chuỗi đó làm đối số. Đối số chuỗi phải có thể thay đổi để phương thức có thể sửa nội dung chuỗi.

Ký hiệu `&` cho biết đối số này là một _tham chiếu_, cung cấp cách để nhiều phần trong mã của bạn cùng truy cập một phần dữ liệu mà không cần sao chép dữ liệu đó nhiều lần vào bộ nhớ. Tham chiếu là một tính năng phức tạp, và một trong những ưu điểm lớn của Rust là việc sử dụng tham chiếu an toàn và dễ dàng. Bạn không cần nắm rõ nhiều chi tiết để hoàn thành chương trình này. Hiện tại, bạn chỉ cần biết rằng tham chiếu, giống như biến, mặc định là bất biến. Vì vậy, bạn cần viết `&mut guess` thay vì `&guess` để tham chiếu có thể thay đổi. (Chương 4 sẽ giải thích kỹ hơn về tham chiếu.)

<!-- Old headings. Do not remove or links may break. -->

<a id="handling-potential-failure-with-the-result-type"></a>

### Xử lý lỗi tiềm ẩn bằng `Result`

Chúng ta vẫn đang tìm hiểu dòng mã này. Giờ chúng ta sẽ thảo luận về dòng văn bản thứ ba, nhưng hãy lưu ý rằng nó vẫn thuộc cùng một dòng mã logic. Phần tiếp theo là phương thức này:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:expect}}
```

Chúng ta có thể viết đoạn mã này như sau:

```rust,ignore
io::stdin().read_line(&mut guess).expect("Failed to read line");
```

Tuy nhiên, một dòng quá dài sẽ khó đọc, vì vậy tốt nhất là tách dòng ra. Khi gọi một phương thức bằng cú pháp `.method_name()`, bạn thường nên xuống dòng và dùng khoảng trắng để chia nhỏ những dòng quá dài. Bây giờ, hãy cùng tìm hiểu dòng này làm gì.

Như đã đề cập trước đó, `read_line` đưa mọi nội dung người dùng nhập vào chuỗi mà chúng ta truyền cho nó, nhưng đồng thời cũng trả về một giá trị `Result`. [`Result`][result]<!--
ignore --> là một [_kiểu liệt kê_][enums]<!-- ignore -->, thường gọi là _enum_, tức một kiểu có thể ở một trong nhiều trạng thái khả dĩ. Chúng ta gọi mỗi trạng thái khả dĩ là một _biến thể_.

[Chương 6][enums]<!-- ignore --> sẽ trình bày chi tiết hơn về enum. Mục đích của các kiểu `Result` này là mã hóa thông tin xử lý lỗi.

Các biến thể của `Result` là `Ok` và `Err`. Biến thể `Ok` cho biết thao tác đã thành công và chứa giá trị được tạo ra thành công. Biến thể `Err` có nghĩa là thao tác thất bại và chứa thông tin về cách thức hoặc lý do thao tác thất bại.

Các giá trị thuộc kiểu `Result`, cũng như giá trị thuộc bất kỳ kiểu nào, đều có các phương thức được định nghĩa cho chúng. Một thực thể của `Result` có phương thức [`expect`][expect]<!-- ignore --> mà bạn có thể gọi. Nếu thực thể `Result` này là một giá trị `Err`, `expect` sẽ khiến chương trình gặp sự cố và hiển thị thông báo mà bạn đã truyền làm đối số cho `expect`. Nếu phương thức `read_line` trả về một `Err`, thì nhiều khả năng đó là kết quả của lỗi phát sinh từ hệ điều hành bên dưới. Nếu thực thể `Result` này là một giá trị `Ok`, `expect` sẽ lấy giá trị trả về mà `Ok` đang giữ và chỉ trả lại giá trị đó cho bạn để bạn có thể sử dụng. Trong trường hợp này, giá trị đó là số byte trong dữ liệu đầu vào của người dùng.

Nếu bạn không gọi `expect`, chương trình vẫn biên dịch được, nhưng bạn sẽ nhận được cảnh báo:

```console
{{#include ../listings/ch02-guessing-game-tutorial/no-listing-02-without-expect/output.txt}}
```

Rust cảnh báo rằng bạn chưa sử dụng giá trị `Result` được trả về từ `read_line`, cho thấy chương trình chưa xử lý một lỗi có thể xảy ra.

Cách đúng để loại bỏ cảnh báo là thực sự viết mã xử lý lỗi, nhưng trong trường hợp này, chúng ta chỉ muốn chương trình gặp sự cố khi có vấn đề, vì vậy ta có thể dùng `expect`. Bạn sẽ tìm hiểu cách khôi phục sau lỗi trong [Chương 9][recover]<!-- ignore -->.

### In giá trị bằng placeholder `println!`

Ngoài dấu ngoặc nhọn đóng, trong đoạn mã hiện tại chỉ còn một dòng cần thảo luận:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-01/src/main.rs:print_guess}}
```

Dòng này in chuỗi hiện chứa dữ liệu đầu vào của người dùng. Cặp dấu ngoặc nhọn `{}` là một placeholder: Hãy hình dung `{}` như những chiếc càng cua nhỏ giữ một giá trị tại chỗ. Khi in giá trị của một biến, bạn có thể đặt tên biến bên trong cặp dấu ngoặc nhọn. Khi in kết quả đánh giá một biểu thức, hãy đặt cặp dấu ngoặc nhọn trống trong chuỗi định dạng, sau đó theo sau chuỗi định dạng bằng một danh sách biểu thức được phân tách bằng dấu phẩy để in vào từng placeholder dấu ngoặc nhọn trống theo đúng thứ tự. In một biến và kết quả của một biểu thức trong cùng một lần gọi `println!` sẽ trông như sau:

```rust
let x = 5;
let y = 10;

println!("x = {x} and y + 2 = {}", y + 2);
```

Đoạn mã này sẽ in `x = 5 and y + 2 = 12`.

### Kiểm thử phần đầu tiên

Hãy kiểm thử phần đầu tiên của trò đoán số. Chạy chương trình bằng `cargo run`:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-01/
cargo clean
cargo run
input 6 -->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.44s
     Running `target/debug/guessing_game`
Guess the number!
Please input your guess.
6
You guessed: 6
```

Đến đây, phần đầu tiên của trò chơi đã hoàn tất: Chúng ta nhận dữ liệu đầu vào từ bàn phím rồi in dữ liệu đó ra.

## Tạo một số bí mật

Tiếp theo, chúng ta cần tạo một số bí mật để người dùng đoán. Số bí mật này nên thay đổi mỗi lần để trò chơi vẫn thú vị khi chơi nhiều lần. Chúng ta sẽ dùng một số ngẫu nhiên trong khoảng từ 1 đến 100 để trò chơi không quá khó. Rust hiện chưa có chức năng tạo số ngẫu nhiên trong thư viện chuẩn. Tuy nhiên, nhóm Rust cung cấp một [crate `rand`][randcrate] có chức năng này.

<!-- Old headings. Do not remove or links may break. -->
<a id="using-a-crate-to-get-more-functionality"></a>

### Mở rộng chức năng bằng crate

Hãy nhớ rằng crate là tập hợp các tệp mã nguồn Rust. Dự án chúng ta đang xây dựng là một binary crate, tức là một tệp thực thi. Crate `rand` là một library crate, chứa mã được thiết kế để dùng trong các chương trình khác và không thể tự chạy.

Khả năng Cargo điều phối các crate bên ngoài chính là điểm mạnh nổi bật của Cargo. Trước khi có thể viết mã sử dụng `rand`, chúng ta cần sửa đổi tệp _Cargo.toml_ để thêm crate `rand` làm dependency. Hãy mở tệp đó ngay bây giờ và thêm dòng sau vào cuối tệp, bên dưới tiêu đề phần `[dependencies]` mà Cargo đã tạo cho bạn. Hãy nhớ chỉ định chính xác `rand` như dưới đây, với số phiên bản này, nếu không các ví dụ mã trong hướng dẫn có thể không hoạt động:

<!-- When updating the version of `rand` used, also update the version of
`rand` used in these files so they all match:

* ch01-01-installation.md
* ch07-04-bringing-paths-into-scope-with-the-use-keyword.md
* ch14-03-cargo-workspaces.md
-->

<span class="filename">Filename: Cargo.toml</span>

```toml
{{#include ../listings/ch02-guessing-game-tutorial/listing-02-02/Cargo.toml:8:}}
```

Trong tệp _Cargo.toml_, mọi nội dung nằm sau một tiêu đề đều thuộc phần đó cho đến khi một phần khác bắt đầu. Trong `[dependencies]`, bạn cho Cargo biết dự án phụ thuộc vào những crate bên ngoài nào và cần những phiên bản nào của các crate đó. Trong trường hợp này, chúng ta chỉ định crate `rand` bằng bộ chỉ định phiên bản ngữ nghĩa `0.10.1`. Cargo hiểu [Semantic Versioning][semver]<!-- ignore --> (đôi khi được gọi là _SemVer_), một tiêu chuẩn dùng để ghi số phiên bản. Bộ chỉ định `0.10.1` thực ra là dạng viết tắt của `^0.10.1`, nghĩa là bất kỳ phiên bản nào từ 0.10.1 trở lên nhưng thấp hơn 0.11.0.

Cargo xem các phiên bản này có API công khai tương thích với phiên bản 0.10.1, và chỉ định này đảm bảo bạn sẽ nhận được bản phát hành vá mới nhất vẫn biên dịch được với mã trong chương này. Không có gì đảm bảo rằng phiên bản 0.11.0 trở lên sẽ có cùng API như API được dùng trong các ví dụ tiếp theo.

Giờ đây, hãy build dự án mà không thay đổi bất kỳ mã nào, như minh họa trong Liệt kê 2-2.

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-02/
rm Cargo.lock
cargo clean
cargo build -->

<Listing number="2-2" caption="The output from running `cargo build` after adding the `rand` crate as a dependency">

```console
$ cargo build
    Updating crates.io index
     Locking 8 packages to latest Rust 1.96.0 compatible versions
  Downloaded rand_core v0.10.1
  Downloaded chacha20 v0.10.1
  Downloaded rand v0.10.1
  Downloaded 3 crates (162.9KiB) in 0.59s
   Compiling libc v0.2.186
   Compiling rand_core v0.10.1
   Compiling getrandom v0.4.3
   Compiling cfg-if v1.0.4
   Compiling chacha20 v0.10.1
   Compiling rand v0.10.1
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.03s
```

</Listing>

Bạn có thể thấy các số phiên bản khác nhau (nhưng tất cả đều tương thích với mã nhờ SemVer!) và các dòng khác nhau (tùy hệ điều hành); các dòng cũng có thể xuất hiện theo thứ tự khác.

Khi thêm một dependency bên ngoài, Cargo sẽ tải phiên bản mới nhất của mọi thứ mà dependency đó cần từ _registry_, vốn là bản sao dữ liệu từ [Crates.io][cratesio]. Crates.io là nơi mọi người trong hệ sinh thái Rust đăng các dự án Rust nguồn mở để người khác sử dụng.

Sau khi cập nhật registry, Cargo kiểm tra phần `[dependencies]` và tải xuống mọi crate được liệt kê mà chưa có sẵn trên máy. Trong trường hợp này, dù chúng ta chỉ liệt kê `rand` làm dependency, Cargo cũng tải thêm các crate khác mà `rand` cần để hoạt động. Sau khi tải các crate xuống, Rust biên dịch chúng rồi biên dịch dự án với các dependency sẵn có.

Nếu chạy lại `cargo build` ngay lập tức mà không thay đổi gì, bạn sẽ không thấy kết quả nào ngoài dòng `Finished`. Cargo biết rằng nó đã tải xuống và biên dịch các dependency rồi, và bạn không thay đổi gì liên quan đến chúng trong tệp _Cargo.toml_. Cargo cũng biết bạn không thay đổi mã, nên nó cũng không biên dịch lại mã đó. Không có việc gì cần làm, Cargo chỉ đơn giản thoát.

Nếu mở tệp _src/main.rs_, thực hiện một thay đổi nhỏ, rồi lưu và build lại, bạn sẽ chỉ thấy hai dòng kết quả:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-02/
touch src/main.rs
cargo build -->

```console
$ cargo build
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
```

Các dòng này cho thấy Cargo chỉ cập nhật bản build để phản ánh thay đổi nhỏ của bạn trong tệp _src/main.rs_. Các dependency không thay đổi, nên Cargo biết có thể dùng lại những gì nó đã tải xuống và biên dịch trước đó.

<!-- Old headings. Do not remove or links may break. -->
<a id="ensuring-reproducible-builds-with-the-cargo-lock-file"></a>

#### Đảm bảo bản build có thể tái tạo

Cargo có cơ chế đảm bảo bạn hoặc bất kỳ ai khác đều có thể build lại cùng một artifact mỗi lần: Cargo chỉ dùng các phiên bản dependency bạn đã chỉ định cho đến khi bạn yêu cầu điều khác. Ví dụ, giả sử tuần tới phiên bản 0.10.2 của crate `rand` được phát hành, phiên bản này có một bản sửa lỗi quan trọng nhưng cũng có một lỗi hồi quy làm hỏng mã của bạn. Để xử lý việc này, Rust tạo tệp _Cargo.lock_ trong lần đầu tiên bạn chạy `cargo build`, nên giờ đây chúng ta có tệp này trong thư mục _guessing_game_.

Khi build dự án lần đầu, Cargo xác định tất cả phiên bản dependency đáp ứng các tiêu chí rồi ghi chúng vào tệp _Cargo.lock_. Trong những lần build dự án sau, Cargo sẽ thấy tệp _Cargo.lock_ tồn tại và dùng các phiên bản được chỉ định trong đó thay vì phải xác định lại các phiên bản từ đầu. Nhờ vậy, bản build có thể được tái tạo tự động. Nói cách khác, dự án của bạn sẽ tiếp tục dùng phiên bản 0.10.1 cho đến khi bạn chủ động nâng cấp, nhờ tệp _Cargo.lock_. Vì tệp _Cargo.lock_ rất quan trọng để có thể tái tạo bản build, tệp này thường được đưa vào hệ thống quản lý mã nguồn cùng với phần còn lại của mã dự án.

#### Cập nhật crate để nhận phiên bản mới

Khi muốn cập nhật một crate, Cargo cung cấp lệnh `update`, lệnh này bỏ qua tệp _Cargo.lock_ và tìm tất cả phiên bản mới nhất đáp ứng các chỉ định trong _Cargo.toml_. Sau đó, Cargo sẽ ghi các phiên bản đó vào tệp _Cargo.lock_. Nếu không, theo mặc định, Cargo chỉ tìm các phiên bản lớn hơn 0.10.1 và nhỏ hơn 0.11.0. Nếu crate `rand` đã phát hành hai phiên bản mới là 0.10.2 và 0.999.0, bạn sẽ thấy kết quả sau nếu chạy `cargo update`:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-02/
cargo update
assuming there is a new version of rand; otherwise use another update
as a guide to creating the hypothetical output shown here -->

```console
$ cargo update
    Updating crates.io index
     Locking 1 package to latest Rust 1.96.0 compatible version
    Updating rand v0.10.1 -> v0.10.2 (available: v0.999.0)
```

Cargo bỏ qua bản phát hành 0.999.0. Lúc này, bạn cũng sẽ thấy tệp _Cargo.lock_ ghi nhận rằng phiên bản crate `rand` bạn đang dùng là 0.10.2. Để dùng phiên bản `rand` 0.999.0 hoặc bất kỳ phiên bản nào trong dòng 0.999._x_, bạn sẽ phải cập nhật tệp _Cargo.toml_ như sau (đừng thực sự thay đổi tệp này vì các ví dụ tiếp theo giả định rằng bạn đang dùng `rand` 0.10):

```toml
[dependencies]
rand = "0.999.0"
```

Lần tiếp theo bạn chạy `cargo build`, Cargo sẽ cập nhật registry các crate hiện có và đánh giá lại các yêu cầu `rand` theo phiên bản mới mà bạn đã chỉ định.

Còn nhiều điều cần nói về [Cargo][doccargo]<!-- ignore --> và [hệ sinh thái của nó][doccratesio]<!-- ignore -->, chúng ta sẽ thảo luận trong Chương 14, nhưng hiện tại, đó là tất cả những gì bạn cần biết. Cargo giúp tái sử dụng thư viện rất dễ dàng, nhờ đó các Rustacean có thể viết những dự án nhỏ hơn được ghép từ nhiều package.

### Tạo số ngẫu nhiên

Hãy bắt đầu dùng `rand` để tạo một số cho người chơi đoán. Bước tiếp theo là cập nhật _src/main.rs_, như trong Danh sách 2-3.

<Listing number="2-3" file-name="src/main.rs" caption="Adding code to generate a random number">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-03/src/main.rs:all}}
```

</Listing>

Đầu tiên, chúng ta thêm dòng `use rand::prelude::*;`. Module `prelude` chứa những thành phần được dùng phổ biến nhất trong crate `rand`, còn `use` đưa các thành phần đó vào phạm vi của chương trình.

Tiếp theo, chúng ta thêm hai dòng ở giữa. Trong dòng đầu tiên, chúng ta gọi hàm `rand::rng`, hàm này cung cấp bộ tạo số ngẫu nhiên cụ thể mà chúng ta sẽ dùng: một bộ tạo cục bộ cho thread đang thực thi và được seed bởi hệ điều hành. Sau đó, chúng ta gọi phương thức `random_range` trên bộ tạo số ngẫu nhiên. Phương thức này được định nghĩa bởi trait `RngExt`, thuộc module `rand::prelude` mà chúng ta đã đưa vào phạm vi bằng câu lệnh `use
rand::prelude::*;` statement. The ` Phương thức random_range nhận một biểu thức phạm vi làm đối số và tạo ra một số ngẫu nhiên trong phạm vi đó. Biểu thức phạm vi chúng ta dùng ở đây có dạng `start..=end` và bao gồm cả giới hạn dưới lẫn giới hạn trên, vì vậy chúng ta cần chỉ định `1..=100` để yêu cầu một số từ 1 đến 100.

> Lưu ý: Bạn sẽ không thể tự biết cần đưa những gì vào phạm vi, cũng như cần gọi phương thức và hàm nào từ một crate, vì vậy mỗi crate đều có tài liệu hướng dẫn cách sử dụng. Một tính năng hữu ích khác của Cargo là khi chạy lệnh `cargo doc --open`, Cargo sẽ tạo tài liệu do tất cả dependency của bạn cung cấp trên máy và mở tài liệu đó trong trình duyệt. Chẳng hạn, nếu bạn muốn tìm hiểu thêm về chức năng khác trong crate `rand`, hãy chạy `cargo doc --open` rồi nhấp vào `rand` trong thanh bên trái.

Dòng mới thứ hai in ra số bí mật. Điều này hữu ích trong lúc phát triển chương trình để bạn có thể kiểm thử, nhưng chúng ta sẽ xóa dòng này khỏi phiên bản cuối cùng. Trò chơi sẽ chẳng còn thú vị nếu chương trình in đáp án ngay khi khởi chạy!

Thử chạy chương trình vài lần:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-03/
cargo run
4
cargo run
5
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 7
Please input your guess.
4
You guessed: 4

$ cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.02s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 83
Please input your guess.
5
You guessed: 5
```

Bạn sẽ nhận được các số ngẫu nhiên khác nhau và tất cả đều nằm trong khoảng từ 1 đến 100. Nếu có cảnh báo, bạn có thể bỏ qua. Nếu gặp lỗi, hãy kiểm tra xem bạn đã có `rand = "0.10.1"` trong *Cargo.toml* chưa, vì các phiên bản tương lai của `rand` có thể có API khác; tuy nhiên, mọi phiên bản trong dòng `0.10` đều sẽ hoạt động với mã trong chương này.

## So sánh giá trị đoán với số bí mật

Giờ đây chúng ta đã có dữ liệu đầu vào của người dùng và một số ngẫu nhiên, chúng ta có thể so sánh chúng. Bước này được trình bày trong Danh sách 2-4. Lưu ý rằng đoạn mã này chưa thể biên dịch, như chúng ta sẽ giải thích sau.

<Listing number="2-4" file-name="src/main.rs" caption="Handling the possible return values of comparing two numbers">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-04/src/main.rs:here}}
```

</Listing>

Đầu tiên, chúng ta thêm một câu lệnh `use` nữa, đưa một kiểu có tên là `std::cmp::Ordering` từ thư viện chuẩn vào phạm vi. Kiểu `Ordering` là một enum khác, có các biến thể `Less`, `Greater` và `Equal`. Đây là ba kết quả có thể xảy ra khi bạn so sánh hai giá trị.

Tiếp theo, chúng ta thêm năm dòng mới ở cuối, sử dụng kiểu `Ordering`. Phương thức `cmp` so sánh hai giá trị và có thể được gọi trên mọi thứ có thể so sánh. Phương thức này nhận tham chiếu đến giá trị bạn muốn so sánh với: ở đây, nó so sánh `guess` với `secret_number`. Sau đó, nó trả về một biến thể của enum `Ordering` mà chúng ta đã đưa vào phạm vi bằng câu lệnh `use`. Chúng ta dùng biểu thức [`match`][match]<!-- ignore --> để quyết định việc cần làm tiếp theo dựa trên biến thể nào của `Ordering` được trả về từ lời gọi `cmp` với các giá trị trong `guess` và `secret_number`.

Một biểu thức `match` gồm các _nhánh_. Mỗi nhánh bao gồm một _mẫu_ để so khớp và đoạn mã sẽ chạy nếu giá trị được truyền cho `match` khớp với mẫu của nhánh đó. Rust lấy giá trị được truyền cho `match` rồi lần lượt kiểm tra mẫu của từng nhánh. Mẫu và cấu trúc `match` là những tính năng mạnh mẽ của Rust: Chúng cho phép bạn diễn đạt nhiều tình huống mà mã có thể gặp phải, đồng thời đảm bảo bạn xử lý tất cả các tình huống đó. Các tính năng này sẽ được trình bày chi tiết lần lượt trong Chương 6 và Chương 19.

Hãy cùng đi qua một ví dụ với biểu thức `match` được dùng ở đây. Giả sử người dùng đoán 50 và số bí mật được tạo ngẫu nhiên lần này là 38.

Khi mã so sánh 50 với 38, phương thức `cmp` sẽ trả về `Ordering::Greater` vì 50 lớn hơn 38. Biểu thức `match` nhận giá trị `Ordering::Greater` rồi bắt đầu kiểm tra mẫu của từng nhánh. Nó xét mẫu của nhánh đầu tiên, `Ordering::Less`, và thấy giá trị `Ordering::Greater` không khớp với `Ordering::Less`, nên bỏ qua đoạn mã trong nhánh đó và chuyển sang nhánh tiếp theo. Mẫu của nhánh tiếp theo là `Ordering::Greater`, và mẫu này _có_ khớp với `Ordering::Greater`! Đoạn mã tương ứng trong nhánh đó sẽ chạy và in `Too big!` ra màn hình. Biểu thức `match` kết thúc sau lần khớp đầu tiên, vì vậy trong trường hợp này, nó sẽ không xét đến nhánh cuối cùng.

Tuy nhiên, mã trong Danh sách 2-4 vẫn chưa biên dịch được. Hãy thử xem:

<!--
The error numbers in this output should be that of the code **WITHOUT** the
anchor or snip comments
-->

```console
{{#include ../listings/ch02-guessing-game-tutorial/listing-02-04/output.txt}}
```

Nội dung chính của lỗi cho biết các kiểu _không khớp_. Rust có hệ thống kiểu tĩnh, chặt chẽ. Tuy nhiên, Rust cũng có khả năng suy luận kiểu. Khi viết `let mut guess = String::new()`, Rust có thể suy luận rằng `guess` phải là kiểu `String`, nên không bắt chúng ta phải viết kiểu đó ra. Còn `secret_number` là một kiểu số. Một số kiểu số của Rust có thể biểu diễn giá trị từ 1 đến 100: `i32`, số 32 bit; `u32`, số nguyên không dấu 32 bit; `i64`, số 64 bit; cùng một số kiểu khác. Nếu không được chỉ định, Rust mặc định dùng kiểu `i32`, cũng là kiểu của `secret_number`, trừ khi bạn thêm thông tin kiểu ở nơi khác khiến Rust suy luận ra một kiểu số khác. Lỗi xảy ra vì Rust không thể so sánh chuỗi với kiểu số.

Cuối cùng, chúng ta muốn chuyển đổi `String` mà chương trình đọc làm đầu vào sang một kiểu số để có thể so sánh giá trị đó bằng số với số bí mật. Chúng ta thực hiện việc này bằng cách thêm dòng sau vào phần thân hàm `main`:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-03-convert-string-to-number/src/main.rs:here}}
```

Dòng này là:

```rust,ignore
let guess: u32 = guess.trim().parse().expect("Please type a number!");
```

Chúng ta tạo một biến có tên `guess`. Nhưng chờ đã, chẳng phải chương trình đã có một biến tên là `guess` rồi sao? Đúng vậy, nhưng Rust cho phép chúng ta che khuất giá trị trước đó của `guess` bằng một giá trị mới. _Shadowing_ cho phép chúng ta dùng lại tên biến `guess` thay vì buộc phải tạo hai biến có tên riêng biệt, chẳng hạn như `guess_str` và `guess`. Chúng ta sẽ tìm hiểu kỹ hơn về điều này trong [Chương 3][shadowing]<!-- ignore -->, nhưng hiện tại, bạn chỉ cần biết rằng tính năng này thường được dùng khi muốn chuyển một giá trị từ kiểu này sang kiểu khác.

Chúng ta gán cho biến mới này biểu thức `guess.trim().parse()`. `guess` trong biểu thức tham chiếu đến biến `guess` ban đầu, vốn chứa dữ liệu đầu vào dưới dạng chuỗi. Phương thức `trim` trên một đối tượng `String` sẽ loại bỏ khoảng trắng ở đầu và cuối. Chúng ta cần làm vậy trước khi có thể chuyển chuỗi thành `u32`, kiểu chỉ có thể chứa dữ liệu dạng số. Người dùng phải nhấn <kbd>enter</kbd> để đáp ứng yêu cầu `read_line` và nhập giá trị đoán; thao tác này thêm ký tự xuống dòng vào chuỗi. Ví dụ, nếu người dùng nhập <kbd>5</kbd> rồi nhấn <kbd>enter</kbd>, `guess` sẽ trông như sau: `5\n`. `\n` biểu thị “ký tự xuống dòng”. (Trên Windows, nhấn <kbd>enter</kbd> sẽ tạo ký tự carriage return và ký tự xuống dòng, `\r\n`.) Phương thức `trim` loại bỏ `\n` hoặc `\r\n`, chỉ còn lại `5`.

Phương thức [`parse` trên chuỗi][parse]<!-- ignore --> chuyển đổi một chuỗi sang
kiểu khác. Ở đây, chúng ta dùng phương thức này để chuyển từ chuỗi sang số. Chúng ta cần
cho Rust biết chính xác kiểu số mình muốn bằng cách sử dụng `let guess: u32`. Dấu hai chấm
(`:`) sau `guess` cho Rust biết rằng chúng ta sẽ chú thích kiểu của biến. Rust có
một số kiểu số dựng sẵn; `u32` được dùng ở đây là số nguyên không dấu 32 bit.
Đây là lựa chọn mặc định phù hợp cho một số dương nhỏ. Bạn sẽ tìm hiểu về
các kiểu số khác trong [Chương 3][integers]<!-- ignore -->.

Ngoài ra, chú thích `u32` trong chương trình ví dụ này và phép so sánh
với `secret_number` có nghĩa là Rust sẽ suy luận rằng `secret_number` cũng phải là
`u32`. Vì vậy, phép so sánh giờ đây sẽ thực hiện giữa hai giá trị cùng
kiểu!

Phương thức `parse` chỉ hoạt động với những ký tự có thể được chuyển đổi
một cách hợp lý thành số, nên rất dễ gây ra lỗi. Ví dụ, nếu chuỗi
chứa `A👍%`, sẽ không có cách nào chuyển chuỗi đó thành số. Vì việc này
có thể thất bại, phương thức `parse` trả về kiểu `Result`, tương tự như phương thức `read_line`
(đã được thảo luận trước đó trong [“Xử lý khả năng thất bại với
`Result`”](#handling-potential-failure-with-result)<!-- ignore -->). Chúng ta sẽ xử lý
`Result` này theo cách tương tự bằng cách dùng lại phương thức `expect`. Nếu `parse`
trả về biến thể `Result` của `Err` vì không thể tạo số từ
chuỗi, lệnh gọi `expect` sẽ làm chương trình bị crash và in ra thông báo chúng ta truyền vào.
Nếu `parse` có thể chuyển đổi chuỗi thành số thành công, nó sẽ trả về
biến thể `Ok` của `Result`, và `expect` sẽ trả về số chúng ta cần từ
giá trị `Ok`.

Giờ hãy chạy chương trình:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/no-listing-03-convert-string-to-number/
touch src/main.rs
cargo run
  76
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.26s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 58
Please input your guess.
  76
You guessed: 76
Too big!
```

Tuyệt! Dù có thêm khoảng trắng trước số dự đoán, chương trình vẫn nhận ra
người dùng đã đoán 76. Hãy chạy chương trình vài lần để kiểm tra
các hành vi khác nhau với những kiểu dữ liệu đầu vào khác nhau: Đoán đúng số,
đoán một số quá cao và đoán một số quá thấp.

Đến đây, phần lớn trò chơi đã hoạt động, nhưng người dùng chỉ có thể đoán một lần.
Hãy thay đổi điều đó bằng cách thêm một vòng lặp!

## Cho phép đoán nhiều lần bằng vòng lặp

Từ khóa `loop` tạo một vòng lặp vô hạn. Chúng ta sẽ thêm vòng lặp để người dùng
có thêm cơ hội đoán số:

<span class="filename">Tên tệp: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-04-looping/src/main.rs:here}}
```

Như bạn thấy, chúng ta đã chuyển tất cả nội dung từ lời nhắc nhập số dự đoán trở đi vào
một vòng lặp. Hãy nhớ thụt lề các dòng bên trong vòng lặp thêm bốn dấu cách
và chạy lại chương trình. Giờ chương trình sẽ hỏi số dự đoán tiếp theo mãi mãi,
điều này thực ra lại dẫn đến một vấn đề mới. Có vẻ như người dùng không thể thoát!

Người dùng luôn có thể ngắt chương trình bằng phím tắt
<kbd>ctrl</kbd>-<kbd>C</kbd>. Nhưng còn có một cách khác để thoát khỏi
con quái vật không biết thỏa mãn này, như đã đề cập trong phần thảo luận về `parse` ở
[“So sánh số dự đoán với số bí mật”](#comparing-the-guess-to-the-secret-number)<!-- ignore -->: Nếu
người dùng nhập câu trả lời không phải là số, chương trình sẽ bị crash. Chúng ta có thể
tận dụng điều đó để cho phép người dùng thoát, như minh họa dưới đây:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/no-listing-04-looping/
touch src/main.rs
cargo run
(too small guess)
(too big guess)
(correct guess)
quit
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.23s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 59
Please input your guess.
45
You guessed: 45
Too small!
Please input your guess.
60
You guessed: 60
Too big!
Please input your guess.
59
You guessed: 59
You win!
Please input your guess.
quit

thread 'main' (6694925) panicked at src/main.rs:28:47:
Please type a number!: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Nhập `quit` sẽ thoát trò chơi, nhưng như bạn sẽ thấy, nhập bất kỳ
dữ liệu nào khác không phải là số cũng sẽ thoát. Nói một cách nhẹ nhàng thì cách này chưa tối ưu;
chúng ta muốn trò chơi cũng dừng lại khi người dùng đoán đúng số.

### Thoát sau khi đoán đúng

Hãy lập trình để trò chơi thoát khi người dùng thắng bằng cách thêm câu lệnh `break`:

<span class="filename">Tên tệp: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/no-listing-05-quitting/src/main.rs:here}}
```

Thêm dòng `break` sau `You win!` sẽ khiến chương trình thoát khỏi vòng lặp khi
người dùng đoán đúng số bí mật. Thoát khỏi vòng lặp cũng đồng nghĩa với
thoát khỏi chương trình, vì vòng lặp là phần cuối cùng của `main`.

### Xử lý dữ liệu đầu vào không hợp lệ

Để tinh chỉnh thêm cách trò chơi hoạt động, thay vì làm chương trình bị crash khi
người dùng nhập dữ liệu không phải là số, hãy để trò chơi bỏ qua dữ liệu đó để
người dùng có thể tiếp tục đoán. Chúng ta có thể làm điều này bằng cách thay đổi dòng chuyển
`guess` từ `String` thành `u32`, như minh họa trong Danh sách 2-5.

<Listing number="2-5" file-name="src/main.rs" caption="Ignoring a non-number guess and asking for another guess instead of crashing the program">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-05/src/main.rs:here}}
```

</Listing>

Chúng ta chuyển từ lệnh gọi `expect` sang biểu thức `match` để thay vì làm chương trình bị crash
khi gặp lỗi, ta sẽ xử lý lỗi đó. Hãy nhớ rằng `parse` trả về kiểu `Result`
và `Result` là một enum có các biến thể `Ok` và `Err`. Ở đây, chúng ta dùng
biểu thức `match`, như đã làm với kết quả `Ordering` của phương thức `cmp`.

Nếu `parse` có thể chuyển đổi chuỗi thành số thành công, nó sẽ
trả về giá trị `Ok` chứa số thu được. Giá trị `Ok` đó sẽ khớp với mẫu của nhánh đầu tiên,
và biểu thức `match` chỉ trả về giá trị `num` mà `parse` đã tạo ra
và đặt bên trong giá trị `Ok`. Số đó sẽ nằm đúng vị trí chúng ta cần trong biến
`guess` mới mà chúng ta đang tạo.

Nếu `parse` _không_ thể chuyển đổi chuỗi thành số, nó sẽ trả về giá trị
`Err` chứa thêm thông tin về lỗi. Giá trị `Err` không khớp với mẫu
`Ok(num)` trong nhánh `match` đầu tiên, nhưng lại khớp với mẫu `Err(_)`
trong nhánh thứ hai. Dấu gạch dưới, `_`, là một giá trị khớp với mọi trường hợp; trong ví dụ này,
chúng ta muốn khớp với tất cả giá trị `Err`,
bất kể chúng chứa thông tin gì bên trong. Vì vậy, chương trình sẽ
thực thi mã của nhánh thứ hai, `continue`, để chuyển sang lần lặp tiếp theo của `loop`
và yêu cầu người dùng đoán lại. Như vậy, chương trình sẽ bỏ qua tất cả lỗi mà `parse` có thể gặp phải!

Giờ mọi thứ trong chương trình sẽ hoạt động như mong đợi. Hãy thử chạy:

<!-- manual-regeneration
cd listings/ch02-guessing-game-tutorial/listing-02-05/
cargo run
(too small guess)
(too big guess)
foo
(correct guess)
-->

```console
$ cargo run
   Compiling guessing_game v0.1.0 (file:///projects/guessing_game)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
     Running `target/debug/guessing_game`
Guess the number!
The secret number is: 61
Please input your guess.
10
You guessed: 10
Too small!
Please input your guess.
99
You guessed: 99
Too big!
Please input your guess.
foo
Please input your guess.
61
You guessed: 61
You win!
```

Tuyệt vời! Chỉ cần một chỉnh sửa nhỏ cuối cùng nữa là chúng ta sẽ hoàn thành trò chơi đoán số. Hãy nhớ rằng
chương trình vẫn đang in ra số bí mật. Điều đó rất hữu ích khi thử nghiệm,
nhưng lại làm hỏng trò chơi. Hãy xóa `println!` dùng để xuất số bí mật. Danh sách 2-6 cho thấy mã hoàn chỉnh.

<Listing number="2-6" file-name="src/main.rs" caption="Complete guessing game code">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-06/src/main.rs}}
```

</Listing>

Đến đây, bạn đã xây dựng thành công trò chơi đoán số. Xin chúc mừng!

## Tóm tắt

Dự án này là cách thực hành trực tiếp giúp bạn làm quen với nhiều khái niệm mới của Rust:
`let`, `match`, hàm, cách sử dụng crate bên ngoài và nhiều nội dung khác. Trong vài
chương tiếp theo, bạn sẽ tìm hiểu chi tiết hơn về các khái niệm này. Chương 3
đề cập đến những khái niệm có trong hầu hết ngôn ngữ lập trình, chẳng hạn như biến, kiểu dữ liệu
và hàm, đồng thời hướng dẫn cách sử dụng chúng trong Rust. Chương 4 tìm hiểu về
ownership, một tính năng khiến Rust khác biệt với các ngôn ngữ khác. Chương 5
thảo luận về struct và cú pháp method, còn Chương 6 giải thích cách enum hoạt động.

[prelude]: ../std/prelude/index.html
[variables-and-mutability]: ch03-01-variables-and-mutability.html#variables-and-mutability
[comments]: ch03-04-comments.html
[string]: ../std/string/struct.String.html
[iostdin]: ../std/io/struct.Stdin.html
[read_line]: ../std/io/struct.Stdin.html#method.read_line
[result]: ../std/result/enum.Result.html
[enums]: ch06-00-enums.html
[expect]: ../std/result/enum.Result.html#method.expect
[recover]: ch09-02-recoverable-errors-with-result.html
[randcrate]: https://crates.io/crates/rand
[semver]: http://semver.org
[cratesio]: https://crates.io/
[doccargo]: https://doc.rust-lang.org/cargo/
[doccratesio]: https://doc.rust-lang.org/cargo/reference/publishing.html
[match]: ch06-02-match.html
[shadowing]: ch03-01-variables-and-mutability.html#shadowing
[parse]: ../std/primitive.str.html#method.parse
[integers]: ch03-02-data-types.html#integer-types
