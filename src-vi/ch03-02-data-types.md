## Kiểu dữ liệu

Mọi giá trị trong Rust đều thuộc một _kiểu dữ liệu_ nhất định. Kiểu dữ liệu cho Rust biết loại dữ liệu đang được chỉ định, để Rust biết cách xử lý dữ liệu đó. Chúng ta sẽ tìm hiểu hai nhóm kiểu dữ liệu: kiểu vô hướng và kiểu phức hợp.

Hãy nhớ rằng Rust là ngôn ngữ _định kiểu tĩnh_, nghĩa là Rust phải biết kiểu của tất cả các biến tại thời điểm biên dịch. Trình biên dịch thường có thể suy ra kiểu mà chúng ta muốn dùng dựa trên giá trị và cách chúng ta sử dụng giá trị đó. Trong những trường hợp có thể có nhiều kiểu, chẳng hạn như khi chúng ta chuyển đổi một `String` sang kiểu số bằng `parse` trong phần [“So sánh dự đoán với số bí mật”][comparing-the-guess-to-the-secret-number]<!-- ignore --> ở Chương 2, chúng ta phải thêm chú thích kiểu như sau:

```rust
let guess: u32 = "42".parse().expect("Not a number!");
```

Nếu không thêm chú thích kiểu `: u32` được hiển thị trong đoạn mã phía trên, Rust sẽ hiển thị lỗi sau. Lỗi này có nghĩa là trình biên dịch cần chúng ta cung cấp thêm thông tin để biết kiểu nào cần dùng:

```console
{{#include ../listings/ch03-common-programming-concepts/output-only-01-no-type-annotations/output.txt}}
```

Bạn sẽ thấy các chú thích kiểu khác dành cho những kiểu dữ liệu khác.

### Kiểu vô hướng

Kiểu _vô hướng_ biểu diễn một giá trị đơn. Rust có bốn kiểu vô hướng chính: số nguyên, số dấu phẩy động, giá trị Boolean và ký tự. Có thể bạn đã biết các kiểu này từ những ngôn ngữ lập trình khác. Hãy cùng tìm hiểu cách chúng hoạt động trong Rust.

#### Kiểu số nguyên

_Số nguyên_ là số không có phần thập phân. Trong Chương 2, chúng ta đã dùng một kiểu số nguyên là kiểu `u32`. Khai báo kiểu này cho biết giá trị liên kết với nó phải là số nguyên không dấu (các kiểu số nguyên có dấu bắt đầu bằng `i` thay vì `u`) và chiếm 32 bit bộ nhớ. Bảng 3-1 cho thấy các kiểu số nguyên dựng sẵn trong Rust. Chúng ta có thể dùng bất kỳ biến thể nào trong số này để khai báo kiểu cho một giá trị số nguyên.

<span class="caption">Bảng 3-1: Các kiểu số nguyên trong Rust</span>

| Độ dài | Có dấu | Không dấu |
| ------- | ------- | -------- |
| 8-bit   | `i8`    | `u8`     |
| 16-bit  | `i16`   | `u16`    |
| 32-bit  | `i32`   | `u32`    |
| 64-bit  | `i64`   | `u64`    |
| 128-bit | `i128`  | `u128`   |
| Phụ thuộc vào kiến trúc | `isize` | `usize`  |

Mỗi biến thể có thể là có dấu hoặc không dấu, đồng thời có kích thước xác định. _Có dấu_ và _không dấu_ cho biết số đó có thể âm hay không—nói cách khác, số đó có cần có dấu đi kèm hay không (có dấu), hay số đó luôn dương và vì vậy có thể được biểu diễn mà không cần dấu (không dấu). Điều này giống như cách viết số trên giấy: Khi dấu có ý nghĩa, số được viết kèm dấu cộng hoặc dấu trừ; còn khi có thể mặc định số đó là dương, ta viết số không có dấu. Các số có dấu được lưu trữ bằng biểu diễn [bù hai][twos-complement]<!-- ignore
-->.

Mỗi biến thể có dấu có thể lưu các số trong khoảng từ −(2<sup>n − 1</sup>) đến 2<sup>n −
1</sup> − 1, tính cả hai đầu mút, trong đó _n_ là số bit mà biến thể đó sử dụng. Vì vậy, kiểu `i8` có thể lưu các số từ −(2<sup>7</sup>) đến 2<sup>7</sup> − 1, tương đương từ −128 đến 127. Các biến thể không dấu có thể lưu các số từ 0 đến 2<sup>n</sup> − 1, nên kiểu `u8` có thể lưu các số từ 0 đến 2<sup>8</sup> − 1, tương đương từ 0 đến 255.

Ngoài ra, các kiểu `isize` và `usize` phụ thuộc vào kiến trúc của máy tính đang chạy chương trình: 64 bit nếu máy tính dùng kiến trúc 64 bit và 32 bit nếu máy tính dùng kiến trúc 32 bit.

Bạn có thể viết các literal số nguyên theo bất kỳ dạng nào trong Bảng 3-2. Lưu ý rằng các literal số có thể thuộc nhiều kiểu số khác nhau cho phép dùng hậu tố kiểu, chẳng hạn như `57u8`, để chỉ định kiểu. Literal số cũng có thể dùng `_` làm dấu phân cách trực quan giúp số dễ đọc hơn, chẳng hạn như `1_000`, có cùng giá trị với `1000`.

<span class="caption">Bảng 3-2: Các literal số nguyên trong Rust</span>

| Literal số | Ví dụ |
| ---------------- | ------------- |
| Thập phân | `98_222`      |
| Thập lục phân | `0xff`        |
| Bát phân | `0o77`        |
| Nhị phân | `0b1111_0000` |
| Byte (chỉ `u8`) | `b'A'`        |

Vậy làm thế nào để biết nên dùng kiểu số nguyên nào? Nếu chưa chắc, các kiểu mặc định của Rust thường là lựa chọn phù hợp để bắt đầu: kiểu số nguyên mặc định là `i32`. Trường hợp chính bạn sẽ dùng `isize` hoặc `usize` là khi lập chỉ mục một loại collection nào đó.

> ##### Tràn số nguyên
>
> Giả sử bạn có một biến kiểu `u8` có thể chứa các giá trị từ 0 đến 255. Nếu bạn cố đổi biến này thành một giá trị nằm ngoài phạm vi đó, chẳng hạn như 256, hiện tượng _tràn số nguyên_ sẽ xảy ra và có thể dẫn đến một trong hai cách xử lý.
> Khi biên dịch ở chế độ debug, Rust có các bước kiểm tra tràn số nguyên, khiến chương trình _panic_ khi chạy nếu hiện tượng này xảy ra. Rust dùng thuật ngữ _panicking_ khi một chương trình thoát với lỗi; chúng ta sẽ thảo luận kỹ hơn về panic trong phần [“Lỗi không thể khôi phục với
> `panic!`”][unrecoverable-errors-with-panic]<!-- ignore --> ở Chương
> 9.
>
> Khi biên dịch ở chế độ release với cờ `--release`, Rust _không_ thực hiện các bước kiểm tra tràn số nguyên có thể gây panic. Thay vào đó, nếu xảy ra tràn, Rust thực hiện thao tác _quấn vòng bù hai_. Nói ngắn gọn, các giá trị lớn hơn giá trị tối đa mà kiểu có thể chứa sẽ “quấn vòng” về giá trị nhỏ nhất mà kiểu có thể chứa. Với kiểu `u8`, giá trị 256 trở thành 0, giá trị 257 trở thành 1, v.v. Chương trình sẽ không panic, nhưng biến sẽ có giá trị có thể không phải giá trị bạn mong đợi. Dựa vào hành vi quấn vòng khi tràn số nguyên được xem là một lỗi.
>
> Để xử lý tường minh khả năng tràn, bạn có thể dùng các nhóm phương thức sau do thư viện chuẩn cung cấp cho các kiểu số nguyên thủy:
>
> - Quấn vòng ở mọi chế độ biên dịch bằng các phương thức `wrapping_*`, chẳng hạn như
>   `wrapping_add`.
> - Trả về giá trị `None` nếu xảy ra tràn bằng các phương thức `checked_*`.
> - Trả về giá trị cùng một Boolean cho biết có xảy ra tràn hay không bằng các phương thức `overflowing_*`.
> - Giới hạn giá trị ở mức tối thiểu hoặc tối đa bằng các phương thức `saturating_*`.

#### Kiểu số dấu phẩy động

Rust cũng có hai kiểu nguyên thủy dành cho _số dấu phẩy động_, tức là các số có dấu thập phân. Các kiểu số dấu phẩy động của Rust là `f32` và `f64`, lần lượt có kích thước 32 bit và 64 bit. Kiểu mặc định là `f64` vì trên các CPU hiện đại, kiểu này có tốc độ gần như tương đương `f32` nhưng có độ chính xác cao hơn. Tất cả các kiểu số dấu phẩy động đều có dấu.

Dưới đây là ví dụ minh họa cách hoạt động của số dấu phẩy động:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-06-floating-point/src/main.rs}}
```

Số dấu phẩy động được biểu diễn theo tiêu chuẩn IEEE-754.

#### Các phép toán số học

Rust hỗ trợ các phép toán cơ bản mà bạn mong đợi trên mọi kiểu số: cộng, trừ, nhân, chia và chia lấy dư. Phép chia số nguyên làm tròn về 0 đến số nguyên gần nhất. Đoạn mã sau cho thấy cách dùng từng phép toán số học trong câu lệnh `let`:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-07-numeric-operations/src/main.rs}}
```

Mỗi biểu thức trong các câu lệnh này sử dụng một toán tử toán học và cho ra một giá trị đơn, sau đó giá trị này được gán cho một biến. [Phụ lục
B][appendix_b]<!-- ignore --> liệt kê tất cả toán tử mà Rust cung cấp.

#### Kiểu Boolean

Cũng như hầu hết các ngôn ngữ lập trình khác, kiểu Boolean trong Rust có hai giá trị có thể có: `true` và `false`. Boolean có kích thước một byte. Kiểu Boolean trong Rust được chỉ định bằng `bool`. Ví dụ:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-08-boolean/src/main.rs}}
```

Cách dùng giá trị Boolean phổ biến nhất là trong các cấu trúc điều kiện, chẳng hạn như biểu thức `if`. Chúng ta sẽ tìm hiểu cách biểu thức `if` hoạt động trong Rust ở phần [“Luồng điều khiển”][control-flow]<!-- ignore -->.

#### Kiểu ký tự

Kiểu `char` của Rust là kiểu chữ cái nguyên thủy nhất của ngôn ngữ này. Dưới đây là một số ví dụ khai báo giá trị `char`:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-09-char/src/main.rs}}
```

Lưu ý rằng chúng ta viết các literal `char` bằng dấu nháy đơn, khác với literal chuỗi, vốn dùng dấu nháy kép. Kiểu `char` của Rust có kích thước 4 byte và biểu diễn một giá trị vô hướng Unicode, nghĩa là nó có thể biểu diễn nhiều thứ hơn ASCII. Các chữ cái có dấu; ký tự tiếng Trung, tiếng Nhật và tiếng Hàn; emoji; và dấu cách độ rộng bằng không đều là các giá trị `char` hợp lệ trong Rust. Các giá trị vô hướng Unicode nằm trong phạm vi từ `U+0000` đến `U+D7FF` và từ `U+E000` đến `U+10FFFF`, bao gồm cả hai đầu mút. Tuy nhiên, “ký tự” không thực sự là một khái niệm trong Unicode, vì vậy trực giác của bạn về “ký tự” có thể không khớp với ý nghĩa của `char` trong Rust. Chúng ta sẽ thảo luận chi tiết về chủ đề này trong [“Lưu trữ văn bản được mã hóa UTF-8 bằng chuỗi”][strings]<!-- ignore --> ở Chương 8.

### Kiểu phức hợp

_Các kiểu phức hợp_ có thể nhóm nhiều giá trị vào một kiểu. Rust có hai kiểu phức hợp nguyên thủy: tuple và array.

#### Kiểu tuple

Một _tuple_ là cách tổng quát để nhóm một số giá trị thuộc nhiều kiểu khác nhau thành một kiểu phức hợp. Tuple có độ dài cố định: Sau khi được khai báo, chúng không thể tăng hoặc giảm kích thước.

Chúng ta tạo tuple bằng cách viết một danh sách các giá trị, phân tách bằng dấu phẩy, bên trong dấu ngoặc đơn. Mỗi vị trí trong tuple có một kiểu, và các giá trị khác nhau trong tuple không nhất thiết phải cùng kiểu. Trong ví dụ này, chúng ta đã thêm phần chú thích kiểu không bắt buộc:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-10-tuples/src/main.rs}}
```

Biến `tup` liên kết với toàn bộ tuple vì tuple được xem là một phần tử phức hợp duy nhất. Để lấy từng giá trị riêng lẻ từ tuple, chúng ta có thể dùng pattern matching để phân rã một giá trị tuple như sau:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-11-destructuring-tuples/src/main.rs}}
```

Trước tiên, chương trình này tạo một tuple và liên kết nó với biến `tup`. Sau đó, chương trình dùng một pattern với `let` để lấy `tup` và chuyển nó thành ba biến riêng biệt: `x`, `y` và `z`. Đây được gọi là _phân rã_ vì thao tác này tách tuple duy nhất thành ba phần. Cuối cùng, chương trình in giá trị của `y`, tức là `6.4`.

Chúng ta cũng có thể truy cập trực tiếp một phần tử của tuple bằng cách dùng dấu chấm (`.`), theo sau là chỉ số của giá trị muốn truy cập. Ví dụ:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-12-tuple-indexing/src/main.rs}}
```

Chương trình này tạo tuple `x`, sau đó truy cập từng phần tử của tuple bằng chỉ số tương ứng. Cũng như trong hầu hết ngôn ngữ lập trình, chỉ số đầu tiên trong tuple là 0.

Tuple không chứa giá trị nào có tên đặc biệt là _unit_. Giá trị này và kiểu tương ứng đều được viết là `()`, biểu thị một giá trị rỗng hoặc kiểu trả về rỗng. Biểu thức ngầm trả về giá trị unit nếu không trả về giá trị nào khác.

#### Kiểu array

Một cách khác để chứa một tập hợp nhiều giá trị là dùng _array_. Không giống tuple, mọi phần tử của array phải có cùng kiểu. Khác với array trong một số ngôn ngữ khác, array trong Rust có độ dài cố định.

Chúng ta viết các giá trị trong array dưới dạng danh sách phân tách bằng dấu phẩy, đặt trong dấu ngoặc vuông:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-13-arrays/src/main.rs}}
```

Array hữu ích khi bạn muốn dữ liệu được cấp phát trên stack, giống như các kiểu khác mà chúng ta đã tìm hiểu đến nay, thay vì trên heap (chúng ta sẽ tìm hiểu thêm về stack và heap trong [Chương 4][stack-and-heap]<!-- ignore -->), hoặc khi bạn muốn đảm bảo luôn có số lượng phần tử cố định. Tuy nhiên, array không linh hoạt bằng kiểu vector. Vector là một kiểu tập hợp tương tự do thư viện chuẩn cung cấp, có thể tăng hoặc giảm kích thước vì nội dung của nó nằm trên heap. Nếu bạn không chắc nên dùng array hay vector, nhiều khả năng bạn nên dùng vector. [Chương 8][vectors]<!-- ignore --> sẽ thảo luận chi tiết hơn về vector.

Tuy nhiên, array hữu ích hơn khi bạn biết số lượng phần tử sẽ không thay đổi. Ví dụ, nếu dùng tên các tháng trong một chương trình, có lẽ bạn sẽ dùng array thay vì vector vì biết rằng nó sẽ luôn chứa 12 phần tử:

```rust
let months = ["January", "February", "March", "April", "May", "June", "July",
              "August", "September", "October", "November", "December"];
```

Bạn viết kiểu của array bằng dấu ngoặc vuông, trong đó có kiểu của mỗi phần tử, dấu chấm phẩy, rồi đến số lượng phần tử trong array, như sau:

```rust
let a: [i32; 5] = [1, 2, 3, 4, 5];
```

Ở đây, `i32` là kiểu của mỗi phần tử. Sau dấu chấm phẩy, số `5` cho biết array chứa năm phần tử.

Bạn cũng có thể khởi tạo một array sao cho mọi phần tử đều có cùng giá trị bằng cách chỉ định giá trị ban đầu, theo sau là dấu chấm phẩy, rồi đến độ dài của array trong dấu ngoặc vuông, như minh họa dưới đây:

```rust
let a = [3; 5];
```

Array có tên `a` sẽ chứa `5` phần tử, ban đầu tất cả đều được đặt thành giá trị `3`. Cách này tương đương với việc viết `let a = [3, 3, 3, 3, 3];`, nhưng ngắn gọn hơn.

<!-- Old headings. Do not remove or links may break. -->
<a id="accessing-array-elements"></a>

#### Truy cập phần tử array

Array là một vùng nhớ liền mạch có kích thước xác định và cố định, có thể được cấp phát trên stack. Bạn có thể truy cập các phần tử của array bằng chỉ số như sau:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-14-array-indexing/src/main.rs}}
```

Trong ví dụ này, biến có tên `first` sẽ nhận giá trị `1` vì đó là giá trị tại chỉ số `[0]` trong array. Biến có tên `second` sẽ nhận giá trị `2` tại chỉ số `[1]` trong array.

#### Truy cập phần tử array không hợp lệ

Hãy xem điều gì xảy ra nếu bạn cố truy cập một phần tử nằm ngoài phạm vi của array. Giả sử bạn chạy đoạn mã này, tương tự trò chơi đoán số ở Chương 2, để lấy chỉ số array từ người dùng:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore,panics
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-15-invalid-array-access/src/main.rs}}
```

Đoạn mã này biên dịch thành công. Nếu chạy đoạn mã bằng `cargo run` và nhập `0`, `1`, `2`, `3` hoặc `4`, chương trình sẽ in giá trị tương ứng tại chỉ số đó trong array. Nếu thay vào đó bạn nhập một số vượt quá giới hạn của array, chẳng hạn `10`, bạn sẽ thấy kết quả như sau:

<!-- manual-regeneration
cd listings/ch03-common-programming-concepts/no-listing-15-invalid-array-access
cargo run
10
-->

```console
thread 'main' panicked at src/main.rs:19:19:
index out of bounds: the len is 5 but the index is 10
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Chương trình gặp lỗi runtime khi sử dụng một giá trị không hợp lệ trong thao tác truy cập bằng chỉ số. Chương trình thoát kèm thông báo lỗi và không thực thi câu lệnh `println!` cuối cùng. Khi bạn cố truy cập một phần tử bằng chỉ số, Rust sẽ kiểm tra xem chỉ số bạn chỉ định có nhỏ hơn độ dài của array hay không. Nếu chỉ số lớn hơn hoặc bằng độ dài, Rust sẽ panic. Việc kiểm tra này phải diễn ra khi runtime chạy, đặc biệt trong trường hợp này, vì compiler không thể biết người dùng sẽ nhập giá trị nào khi chạy mã sau đó.

Đây là ví dụ về cách các nguyên tắc an toàn bộ nhớ của Rust được áp dụng. Trong nhiều ngôn ngữ cấp thấp, loại kiểm tra này không được thực hiện, và khi bạn cung cấp chỉ số không chính xác, bộ nhớ không hợp lệ có thể bị truy cập. Rust bảo vệ bạn khỏi loại lỗi này bằng cách thoát ngay lập tức thay vì cho phép truy cập bộ nhớ rồi tiếp tục chạy. Chương 9 sẽ thảo luận thêm về cách Rust xử lý lỗi và cách bạn có thể viết mã dễ đọc, an toàn, không panic cũng như không cho phép truy cập bộ nhớ không hợp lệ.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.html#comparing-the-guess-to-the-secret-number
[twos-complement]: https://en.wikipedia.org/wiki/Two%27s_complement
[control-flow]: ch03-05-control-flow.html#control-flow
[strings]: ch08-02-strings.html#storing-utf-8-encoded-text-with-strings
[stack-and-heap]: ch04-01-what-is-ownership.html#the-stack-and-the-heap
[vectors]: ch08-01-vectors.html
[unrecoverable-errors-with-panic]: ch09-01-unrecoverable-errors-with-panic.html
[appendix_b]: appendix-02-operators.md