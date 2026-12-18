## Tất cả các vị trí có thể sử dụng pattern

Trong Rust, pattern xuất hiện ở nhiều nơi, và bạn đã sử dụng chúng rất nhiều mà không nhận ra! Phần này trình bày tất cả các vị trí có thể dùng pattern.

### Các nhánh `match`

Như đã thảo luận ở Chương 6, chúng ta dùng pattern trong các nhánh của biểu thức `match`. Về mặt hình thức, biểu thức `match` được định nghĩa là từ khóa `match`, một giá trị cần so khớp và một hoặc nhiều nhánh match. Mỗi nhánh gồm một pattern và một biểu thức sẽ chạy nếu giá trị khớp với pattern của nhánh đó, như sau:

<!--
  Manually formatted rather than using Markdown intentionally: Markdown does not
  support italicizing code in the body of a block like this!
-->

<pre><code>match <em>VALUE</em> {
    <em>PATTERN</em> => <em>EXPRESSION</em>,
    <em>PATTERN</em> => <em>EXPRESSION</em>,
    <em>PATTERN</em> => <em>EXPRESSION</em>,
}</code></pre>

Ví dụ, đây là biểu thức `match` trong Liệt kê 6-5, dùng để so khớp một giá trị `Option<i32>` trong biến `x`:

```rust,ignore
match x {
    None => None,
    Some(i) => Some(i + 1),
}
```

Các pattern trong biểu thức `match` này là `None` và `Some(i)` nằm bên trái mỗi mũi tên.

Một yêu cầu đối với biểu thức `match` là chúng phải bao quát mọi trường hợp, nghĩa là phải xét đến tất cả khả năng của giá trị trong biểu thức `match`. Một cách để đảm bảo bạn đã xét hết mọi khả năng là thêm một pattern tổng quát vào nhánh cuối cùng. Chẳng hạn, tên biến khớp với bất kỳ giá trị nào sẽ không bao giờ thất bại, nên nó bao quát mọi trường hợp còn lại.

Pattern cụ thể `_` sẽ khớp với bất cứ thứ gì, nhưng không bao giờ gán giá trị cho một biến, vì vậy nó thường được dùng trong nhánh match cuối cùng. Chẳng hạn, pattern `_` rất hữu ích khi bạn muốn bỏ qua mọi giá trị không được chỉ định. Chúng ta sẽ tìm hiểu chi tiết hơn về pattern `_` trong phần [“Bỏ qua giá trị trong pattern”][ignoring-values-in-a-pattern]<!-- ignore --> ở phần sau của chương này.

### Các câu lệnh `let`

Trước chương này, chúng ta mới chỉ thảo luận rõ về việc dùng pattern với `match` và `if let`, nhưng thực tế, chúng ta còn dùng pattern ở những nơi khác, bao gồm cả trong các câu lệnh `let`. Ví dụ, hãy xem xét phép gán biến đơn giản sau với `let`:

```rust
let x = 5;
```

Mỗi lần dùng câu lệnh `let` như thế này, bạn đều đang dùng pattern, dù có thể bạn chưa nhận ra! Nói chính xác hơn, câu lệnh `let` có dạng như sau:

<!--
  Manually formatted rather than using Markdown intentionally: Markdown does not
  support italicizing code in the body of a block like this!
-->

<pre>
<code>let <em>PATTERN</em> = <em>EXPRESSION</em>;</code>
</pre>

Trong những câu lệnh như `let x = 5;`, khi tên biến nằm ở vị trí PATTERN, tên biến chỉ là một dạng pattern đặc biệt đơn giản. Rust so sánh biểu thức với pattern rồi gán các giá trị cho những tên được tìm thấy. Vì vậy, trong ví dụ `let x = 5;`, `x` là một pattern có nghĩa là “gán giá trị khớp ở đây cho biến `x`”. Vì tên `x` là toàn bộ pattern, nên về cơ bản pattern này có nghĩa là “gán mọi thứ cho biến `x`, bất kể giá trị là gì”.

Để thấy rõ hơn khía cạnh so khớp pattern của `let`, hãy xem Liệt kê 19-1, trong đó dùng pattern với `let` để phân rã một tuple.


<Listing number="19-1" caption="Using a pattern to destructure a tuple and create three variables at once">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-01/src/main.rs:here}}
```

</Listing>

Ở đây, chúng ta so khớp một tuple với một pattern. Rust so sánh giá trị `(1, 2, 3)` với pattern `(x, y, z)` và nhận thấy giá trị khớp với pattern — tức là số phần tử trong cả hai giống nhau — nên Rust gán `1` cho `x`, `2` cho `y`, và `3` cho `z`. Bạn có thể hình dung pattern tuple này như việc lồng ba pattern biến riêng lẻ vào bên trong.

Nếu số phần tử trong pattern không khớp với số phần tử trong tuple, kiểu tổng thể sẽ không khớp và ta sẽ gặp lỗi biên dịch. Ví dụ, Liệt kê 19-2 cho thấy nỗ lực phân rã một tuple có ba phần tử thành hai biến, điều này sẽ không hoạt động.

<Listing number="19-2" caption="Incorrectly constructing a pattern whose variables don’t match the number of elements in the tuple">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-02/src/main.rs:here}}
```

</Listing>

Cố gắng biên dịch đoạn mã này sẽ dẫn đến lỗi kiểu dữ liệu sau:

```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-02/output.txt}}
```

Để sửa lỗi, ta có thể bỏ qua một hoặc nhiều giá trị trong tuple bằng cách dùng `_` hoặc `..`, như bạn sẽ thấy trong phần [“Bỏ qua giá trị trong pattern”][ignoring-values-in-a-pattern]<!-- ignore -->. Nếu vấn đề là pattern có quá nhiều biến, giải pháp là làm cho các kiểu khớp nhau bằng cách bỏ bớt biến để số biến bằng số phần tử trong tuple.

### Biểu thức `if let` có điều kiện

Trong Chương 6, chúng ta đã thảo luận cách dùng biểu thức `if let`, chủ yếu như một cách viết ngắn gọn hơn cho biểu thức tương đương với `match` chỉ khớp một trường hợp. Nếu muốn, `if let` có thể đi kèm với một `else` chứa đoạn mã sẽ chạy nếu pattern trong `if let` không khớp.

Liệt kê 19-3 cho thấy cũng có thể kết hợp `if let`, `else
if`, and `else if let` expression. Cách làm này linh hoạt hơn biểu thức `match`, vốn chỉ cho phép ta biểu diễn một giá trị để so sánh với các pattern. Ngoài ra, Rust không yêu cầu các điều kiện trong một chuỗi nhánh `if
let`, `else if`, and `else if let` có liên quan với nhau.

Đoạn mã trong Liệt kê 19-3 xác định màu nền dựa trên một loạt phép kiểm tra các điều kiện khác nhau. Trong ví dụ này, chúng ta tạo các biến có giá trị được viết sẵn, giống như những giá trị mà một chương trình thực tế có thể nhận từ dữ liệu người dùng nhập vào.

<Listing number="19-3" file-name="src/main.rs" caption="Mixing `if let`, `else if`, `else if let`, and `else`">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-03/src/main.rs}}
```

</Listing>

Nếu người dùng chỉ định màu yêu thích, màu đó sẽ được dùng làm màu nền. Nếu không có màu yêu thích nào được chỉ định và hôm nay là thứ Ba, màu nền sẽ là xanh lá. Nếu không, nếu người dùng nhập tuổi dưới dạng chuỗi và ta phân tích thành công chuỗi đó thành một số, màu nền sẽ là tím hoặc cam tùy theo giá trị của số. Nếu không điều kiện nào trong số này được thỏa mãn, màu nền sẽ là xanh dương.

Cấu trúc điều kiện này cho phép chúng ta đáp ứng các yêu cầu phức tạp. Với các giá trị được viết sẵn ở đây, ví dụ này sẽ in ra `Using purple as the
background color`.

Bạn có thể thấy `if let` cũng có thể khai báo biến mới và che khuất các biến hiện có, tương tự như các nhánh `match`: Dòng `if let Ok(age) = age` khai báo một biến `age` mới chứa giá trị bên trong biến thể `Ok`, che khuất biến `age` hiện có. Điều này có nghĩa là biểu thức `if age >
30` condition within that block: We can’t combine these two conditions into `if
let Ok(age) = age && age > 30`. The new `age` mà ta muốn so sánh với 30 chỉ hợp lệ sau khi phạm vi mới bắt đầu bằng dấu ngoặc nhọn.

Nhược điểm của việc dùng biểu thức `if let` là trình biên dịch không kiểm tra tính bao quát mọi trường hợp, trong khi với biểu thức `match` thì có. Nếu bỏ khối `else` cuối cùng và do đó không xử lý một số trường hợp, trình biên dịch sẽ không cảnh báo về lỗi logic tiềm ẩn.

### Các vòng lặp có điều kiện `while let`

Có cấu trúc tương tự như `if let`, vòng lặp có điều kiện `while let` cho phép một vòng lặp `while` tiếp tục chạy chừng nào pattern còn khớp. Trong Liệt kê 19-4, chúng ta trình bày một vòng lặp `while let` chờ các thông điệp được gửi giữa các thread, nhưng trong trường hợp này, vòng lặp kiểm tra một `Result` thay vì một `Option`.

<Listing number="19-4" caption="Using a `while let` loop to print values for as long as `rx.recv()` returns `Ok`">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-04/src/main.rs:here}}
```

</Listing>

Ví dụ này in ra `1`, `2`, rồi đến `3`. Phương thức `recv` lấy thông điệp đầu tiên từ phía nhận của channel và trả về một `Ok(value)`. Khi lần đầu tìm hiểu về `recv` ở Chương 16, chúng ta hoặc unwrap trực tiếp lỗi, hoặc dùng nó như một iterator trong vòng lặp `for`. Tuy nhiên, như Liệt kê 19-4 cho thấy, ta cũng có thể dùng `while let`, vì phương thức `recv` trả về một `Ok` mỗi khi có thông điệp đến, miễn là bên gửi còn tồn tại, rồi trả về một `Err` khi phía gửi ngắt kết nối.

### Vòng lặp `for`

Trong vòng lặp `for`, giá trị đứng ngay sau từ khóa `for` là một pattern. Ví dụ, trong `for x in y`, `x` là pattern. Liệt kê 19-5 minh họa cách dùng pattern trong vòng lặp `for` để phân rã, hay tách một tuple thành các phần, ngay trong vòng lặp `for`.


<Listing number="19-5" caption="Using a pattern in a `for` loop to destructure a tuple">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-05/src/main.rs:here}}
```

</Listing>

Đoạn mã trong Liệt kê 19-5 sẽ in ra kết quả sau:


```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-05/output.txt}}
```

Chúng ta điều chỉnh một iterator bằng phương thức `enumerate` để nó tạo ra một giá trị
và chỉ số của giá trị đó, rồi đặt cả hai vào một tuple. Giá trị đầu tiên được tạo ra là
tuple `(0, 'a')`. Khi giá trị này khớp với pattern `(index,
value)`, index will be `0` and value will be `'a'`, chương trình sẽ in dòng đầu tiên
của đầu ra.


### Tham số hàm

Tham số hàm cũng có thể là pattern. Đến đây, đoạn mã trong Listing 19-6, khai báo
một hàm tên là `foo` nhận một tham số tên là `x` có kiểu
`i32`, hẳn đã quen thuộc với bạn.

<Listing number="19-6" caption="A function signature using patterns in the parameters">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-06/src/main.rs:here}}
```

</Listing>

Phần `x` là một pattern! Như đã làm với `let`, chúng ta có thể khớp một tuple trong
các đối số của hàm với pattern. Listing 19-7 tách các giá trị trong một tuple
khi truyền tuple đó vào hàm.

<Listing number="19-7" file-name="src/main.rs" caption="A function with parameters that destructure a tuple">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-07/src/main.rs}}
```

</Listing>

Đoạn mã này in ra `Current location: (3, 5)`. Các giá trị `&(3, 5)` khớp với
pattern `&(x, y)`, vì vậy `x` là giá trị `3` và `y` là giá trị `5`.

Chúng ta cũng có thể dùng pattern trong danh sách tham số của closure giống như
trong danh sách tham số của hàm, vì closure tương tự như hàm, như đã thảo luận
ở Chương 13.

Đến đây, bạn đã thấy một số cách sử dụng pattern, nhưng pattern không hoạt động
giống nhau ở mọi nơi ta có thể dùng chúng. Ở một số nơi, pattern phải là
irrefutable; trong những trường hợp khác, chúng có thể là refutable. Tiếp theo,
chúng ta sẽ thảo luận về hai khái niệm này.

[ignoring-values-in-a-pattern]: ch19-03-pattern-syntax.html#ignoring-values-in-a-pattern