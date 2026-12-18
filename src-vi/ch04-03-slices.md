## Kiểu Slice

_Slice_ cho phép bạn tham chiếu đến một chuỗi phần tử liên tiếp trong một
[collection](ch08-00-common-collections.md)<!-- ignore -->. Slice là một loại tham chiếu, nên nó không sở hữu dữ liệu.

Sau đây là một bài toán lập trình nhỏ: Viết một hàm nhận vào một chuỗi gồm các từ được phân tách bằng dấu cách và trả về từ đầu tiên tìm thấy trong chuỗi đó. Nếu hàm không tìm thấy dấu cách nào trong chuỗi, thì toàn bộ chuỗi phải là một từ, vì vậy cần trả về cả chuỗi.

> Lưu ý: Để giới thiệu về slice, trong phần này chúng ta giả định chỉ dùng ASCII; nội dung thảo luận kỹ hơn về cách xử lý UTF-8 nằm trong phần [“Lưu trữ văn bản được mã hóa UTF-8 bằng String”][strings]<!-- ignore --> ở Chương 8.

Hãy cùng tìm hiểu cách viết chữ ký của hàm này mà không dùng slice, để hiểu vấn đề mà slice sẽ giải quyết:

```rust,ignore
fn first_word(s: &String) -> ?
```

Hàm `first_word` có một tham số thuộc kiểu `&String`. Chúng ta không cần quyền sở hữu, nên cách này ổn. (Trong Rust theo phong cách idiomatic, các hàm không nhận quyền sở hữu đối số trừ khi cần thiết; lý do sẽ dần trở nên rõ ràng khi chúng ta tiếp tục.) Nhưng nên trả về gì? Thực ra, chúng ta không có cách nào để diễn đạt *một phần* của chuỗi. Tuy nhiên, ta có thể trả về chỉ số kết thúc của từ, được đánh dấu bằng dấu cách. Hãy thử cách đó, như minh họa trong Listing 4-7.

<Listing number="4-7" file-name="src/main.rs" caption="The `first_word` function that returns a byte index value into the `String` parameter">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-07/src/main.rs:here}}
```

</Listing>

Vì cần duyệt từng phần tử của `String` và kiểm tra xem giá trị có phải là dấu cách hay không, chúng ta sẽ chuyển `String` thành một mảng byte bằng phương thức `as_bytes`.

```rust,ignore
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-07/src/main.rs:as_bytes}}
```

Tiếp theo, chúng ta tạo một iterator trên mảng byte bằng phương thức `iter`:

```rust,ignore
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-07/src/main.rs:iter}}
```

Chúng ta sẽ tìm hiểu kỹ hơn về iterator trong [Chương 13][ch13]<!-- ignore -->. Tạm thời, chỉ cần biết rằng `iter` là một phương thức trả về từng phần tử trong một collection, còn `enumerate` bao bọc kết quả của `iter` và trả về từng phần tử dưới dạng một phần của tuple. Phần tử đầu tiên trong tuple do `enumerate` trả về là chỉ số, còn phần tử thứ hai là tham chiếu đến phần tử đó. Cách này tiện hơn một chút so với việc tự tính chỉ số.

Vì phương thức `enumerate` trả về một tuple, chúng ta có thể dùng pattern để phân rã tuple đó. Chúng ta sẽ tìm hiểu thêm về pattern trong [Chương 6][ch6]<!-- ignore -->. Trong vòng lặp `for`, chúng ta chỉ định một pattern gồm `i` cho chỉ số trong tuple và `&item` cho byte duy nhất trong tuple. Vì nhận được một tham chiếu đến phần tử từ `.iter().enumerate()`, nên chúng ta dùng `&` trong pattern.

Bên trong vòng lặp `for`, chúng ta tìm byte biểu thị dấu cách bằng cú pháp byte literal. Nếu tìm thấy dấu cách, chúng ta trả về vị trí đó. Nếu không, chúng ta trả về độ dài của chuỗi bằng cách dùng `s.len()`.

```rust,ignore
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-07/src/main.rs:inside_for}}
```

Giờ đây, chúng ta đã có cách tìm chỉ số kết thúc của từ đầu tiên trong chuỗi, nhưng có một vấn đề. Chúng ta chỉ trả về một `usize`, nhưng con số đó chỉ có ý nghĩa trong ngữ cảnh của `&String`. Nói cách khác, vì nó là một giá trị tách biệt khỏi `String`, nên không có gì đảm bảo rằng nó vẫn hợp lệ trong tương lai. Hãy xem chương trình trong Listing 4-8, sử dụng hàm `first_word` từ Listing 4-7.

<Listing number="4-8" file-name="src/main.rs" caption="Storing the result from calling the `first_word` function and then changing the `String` contents">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-08/src/main.rs:here}}
```

</Listing>

Chương trình này biên dịch mà không có lỗi và cũng sẽ làm vậy nếu chúng ta dùng `word` sau khi gọi `s.clear()`. Vì `word` hoàn toàn không liên kết với trạng thái của `s`, nên `word` vẫn chứa giá trị `5`. Chúng ta có thể dùng giá trị đó `5` cùng với biến `s` để thử lấy từ đầu tiên, nhưng đây sẽ là một lỗi vì nội dung của `s` đã thay đổi kể từ khi chúng ta lưu `5` trong `word`.

Việc phải lo chỉ số trong `word` bị lệch so với dữ liệu trong `s` thật rườm rà và dễ gây lỗi! Việc quản lý các chỉ số này còn mong manh hơn nếu chúng ta viết một hàm `second_word`. Chữ ký của hàm sẽ phải như sau:

```rust,ignore
fn second_word(s: &String) -> (usize, usize) {
```

Giờ đây, chúng ta phải theo dõi cả chỉ số bắt đầu _và_ chỉ số kết thúc, đồng thời có thêm nhiều giá trị được tính từ dữ liệu ở một trạng thái cụ thể nhưng lại không gắn với trạng thái đó. Chúng ta có ba biến không liên quan gì đến nhau, cần được giữ đồng bộ.

May mắn thay, Rust có cách giải quyết vấn đề này: string slice.

### String Slice

Một _string slice_ là tham chiếu đến một chuỗi phần tử liên tiếp của một
`String`, và trông như sau:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-17-slice/src/main.rs:here}}
```

Thay vì tham chiếu đến toàn bộ `String`, `hello` tham chiếu đến một phần của `String`, được chỉ định trong phần `[0..5]` bổ sung. Chúng ta tạo slice bằng cách dùng một khoảng trong dấu ngoặc vuông, chỉ định
`[starting_index..ending_index]`, trong đó _`starting_index`_ là vị trí đầu tiên trong slice và _`ending_index`_ lớn hơn vị trí cuối cùng trong slice một đơn vị. Bên trong, cấu trúc dữ liệu slice lưu vị trí bắt đầu và độ dài của slice, tương ứng với _`ending_index`_ trừ đi _`starting_index`_. Vì vậy, trong trường hợp `let world = &s[6..11];`, `world` sẽ là một slice chứa con trỏ đến byte ở chỉ số 6 của `s` với giá trị độ dài là `5`.

Hình 4-7 minh họa điều này.

<img alt="Three tables: a table representing the stack data of s, which points
to the byte at index 0 in a table of the string data &quot;hello world&quot; on
the heap. The third table represents the stack data of the slice world, which
has a length value of 5 and points to byte 6 of the heap data table."
src="img/trpl04-07.svg" class="center" style="width: 50%;" />

<span class="caption">Hình 4-7: Một string slice tham chiếu đến một phần của
`String`</span>

Với cú pháp khoảng của Rust, `..`, nếu muốn bắt đầu từ chỉ số 0, bạn có thể bỏ giá trị trước hai dấu chấm. Nói cách khác, các cách viết sau tương đương:

```rust
let s = String::from("hello");

let slice = &s[0..2];
let slice = &s[..2];
```

Tương tự, nếu slice của bạn bao gồm byte cuối cùng của `String`, bạn có thể bỏ số ở cuối. Điều đó có nghĩa là các cách viết sau tương đương:

```rust
let s = String::from("hello");

let len = s.len();

let slice = &s[3..len];
let slice = &s[3..];
```

Bạn cũng có thể bỏ cả hai giá trị để lấy slice của toàn bộ chuỗi. Vì vậy, các cách viết sau tương đương:

```rust
let s = String::from("hello");

let len = s.len();

let slice = &s[0..len];
let slice = &s[..];
```

> Lưu ý: Chỉ số khoảng của string slice phải nằm ở ranh giới ký tự UTF-8 hợp lệ. Nếu bạn cố tạo string slice ở giữa một ký tự nhiều byte, chương trình sẽ thoát với lỗi.

Với những thông tin này, hãy viết lại `first_word` để trả về một slice. Kiểu biểu thị “string slice” được viết là `&str`:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-18-first-word-slice/src/main.rs:here}}
```

</Listing>

Chúng ta lấy chỉ số kết thúc của từ theo cách giống Listing 4-7: tìm lần xuất hiện đầu tiên của dấu cách. Khi tìm thấy dấu cách, chúng ta trả về một string slice bằng cách dùng điểm bắt đầu của chuỗi và chỉ số của dấu cách làm chỉ số bắt đầu và kết thúc.

Giờ đây, khi gọi `first_word`, chúng ta nhận được một giá trị duy nhất gắn với dữ liệu bên dưới. Giá trị này gồm một tham chiếu đến điểm bắt đầu của slice và số phần tử trong slice.

Trả về một slice cũng phù hợp với hàm `second_word`:

```rust,ignore
fn second_word(s: &String) -> &str {
```

Giờ đây, chúng ta có một API đơn giản, khó sử dụng sai hơn nhiều vì compiler sẽ đảm bảo các tham chiếu đến `String` vẫn hợp lệ. Hãy nhớ lỗi trong chương trình ở Listing 4-8: chúng ta lấy chỉ số kết thúc của từ đầu tiên rồi xóa chuỗi, khiến chỉ số không còn hợp lệ. Mã đó sai về mặt logic nhưng không gây ra lỗi ngay lập tức. Vấn đề chỉ xuất hiện sau đó nếu chúng ta tiếp tục dùng chỉ số của từ đầu tiên với chuỗi đã bị xóa sạch. Slice khiến lỗi này không thể xảy ra và giúp chúng ta sớm nhận ra vấn đề trong mã. Dùng phiên bản slice của `first_word` sẽ gây ra lỗi biên dịch:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-19-slice-error/src/main.rs:here}}
```

</Listing>

Sau đây là lỗi từ compiler:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-19-slice-error/output.txt}}
```

Hãy nhớ lại các quy tắc borrowing: nếu có một tham chiếu bất biến đến một thứ gì đó, chúng ta cũng không thể lấy tham chiếu khả biến đến nó. Vì `clear` cần cắt ngắn `String`, nên nó cần một tham chiếu khả biến. `println!` sau lời gọi `clear` sử dụng tham chiếu trong `word`, vì vậy tham chiếu bất biến vẫn phải còn hiệu lực tại thời điểm đó. Rust không cho phép tham chiếu khả biến trong `clear` và tham chiếu bất biến trong `word` cùng tồn tại, nên quá trình biên dịch thất bại. Rust không chỉ giúp API dễ dùng hơn mà còn loại bỏ cả một nhóm lỗi ngay tại thời điểm biên dịch!

<!-- Old headings. Do not remove or links may break. -->

<a id="string-literals-are-slices"></a>

#### String literal dưới dạng slice

Hãy nhớ rằng chúng ta đã nói string literal được lưu bên trong binary. Giờ đây khi đã biết về slice, chúng ta có thể hiểu đúng về string literal:

```rust
let s = "Hello, world!";
```

Kiểu của `s` ở đây là `&str`: đó là một slice trỏ đến vị trí cụ thể trong binary. Đây cũng là lý do string literal không thể thay đổi; `&str` là một tham chiếu bất biến.

#### String slice làm tham số

Khi biết rằng bạn có thể lấy slice từ string literal và giá trị `String`, chúng ta có thể cải tiến thêm `first_word`, bằng cách thay đổi chữ ký của nó:

```rust,ignore
fn first_word(s: &String) -> &str {
```

Một Rustacean giàu kinh nghiệm hơn sẽ viết chữ ký như trong Listing 4-9, vì cách này cho phép chúng ta dùng cùng một hàm với cả giá trị `&String` lẫn giá trị `&str`.

<Listing number="4-9" caption="Improving the `first_word` function by using a string slice for the type of the `s` parameter">

```rust,ignore
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-09/src/main.rs:here}}
```

</Listing>

Nếu có một slice chuỗi, ta có thể truyền trực tiếp slice đó. Nếu có một `String`, ta có thể truyền một slice của `String` hoặc một tham chiếu đến `String`. Tính linh hoạt này tận dụng cơ chế deref coercion, một tính năng chúng ta sẽ tìm hiểu trong phần [“Using Deref Coercions in Functions and Methods”][deref-coercions]<!--
ignore --> ở Chương 15.

Định nghĩa một hàm nhận slice chuỗi thay vì tham chiếu đến `String` giúp API của chúng ta tổng quát và hữu ích hơn mà không làm mất đi chức năng nào:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-09/src/main.rs:usage}}
```

</Listing>

### Các slice khác

Như bạn có thể hình dung, slice chuỗi chỉ dành riêng cho chuỗi. Nhưng còn có một kiểu slice tổng quát hơn. Hãy xem xét mảng sau:

```rust
let a = [1, 2, 3, 4, 5];
```

Cũng như khi muốn tham chiếu đến một phần của chuỗi, ta có thể muốn tham chiếu đến một phần của mảng. Ta có thể làm như sau:

```rust
let a = [1, 2, 3, 4, 5];

let slice = &a[1..3];

assert_eq!(slice, &[2, 3]);
```

Slice này có kiểu `&[i32]`. Nó hoạt động giống như slice chuỗi, bằng cách lưu trữ một tham chiếu đến phần tử đầu tiên và độ dài. Bạn sẽ dùng loại slice này với đủ kiểu collection khác. Chúng ta sẽ thảo luận chi tiết về các collection này khi tìm hiểu về vector ở Chương 8.

## Tóm tắt

Các khái niệm về quyền sở hữu, mượn và slice đảm bảo tính an toàn bộ nhớ trong các chương trình Rust ngay tại thời điểm biên dịch. Ngôn ngữ Rust cho bạn quyền kiểm soát việc sử dụng bộ nhớ tương tự như các ngôn ngữ lập trình hệ thống khác. Tuy nhiên, khi chủ sở hữu dữ liệu tự động dọn dẹp dữ liệu đó lúc ra khỏi phạm vi, bạn không cần viết và gỡ lỗi thêm mã để kiểm soát việc này.

Quyền sở hữu ảnh hưởng đến cách nhiều phần khác của Rust hoạt động, vì vậy chúng ta sẽ tiếp tục tìm hiểu những khái niệm này trong phần còn lại của cuốn sách. Giờ hãy chuyển sang Chương 5 và xem cách nhóm các phần dữ liệu lại với nhau trong một `struct`.

[ch13]: ch13-02-iterators.html
[ch6]: ch06-02-match.html#patterns-that-bind-to-values
[strings]: ch08-02-strings.html#storing-utf-8-encoded-text-with-strings
[deref-coercions]: ch15-02-deref.html#using-deref-coercions-in-functions-and-methods