## Phương thức

Phương thức tương tự như hàm: Ta khai báo chúng bằng từ khóa `fn` và một
tên, chúng có thể có tham số và giá trị trả về, đồng thời chứa một đoạn mã
được chạy khi phương thức được gọi từ nơi khác. Khác với hàm,
phương thức được định nghĩa trong phạm vi của một struct (hoặc enum hay trait
object, sẽ được trình bày lần lượt trong [Chương 6][enums]<!-- ignore --> và [Chương
18][trait-objects]<!-- ignore -->), và tham số đầu tiên của chúng
luôn là `self`, đại diện cho instance của struct mà phương thức được gọi trên đó.

<!-- Old headings. Do not remove or links may break. -->

<a id="defining-methods"></a>

### Cú pháp phương thức

Hãy thay đổi hàm `area` có một instance `Rectangle` làm tham số
thành một phương thức `area` được định nghĩa trên struct `Rectangle`, như minh họa
trong Listing 5-13.

<Listing number="5-13" file-name="src/main.rs" caption="Defining an `area` method on the `Rectangle` struct">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-13/src/main.rs}}
```

</Listing>

Để định nghĩa hàm trong phạm vi của `Rectangle`, ta bắt đầu một khối `impl`
(implementation) cho `Rectangle`. Mọi thứ bên trong khối `impl` này
sẽ được gắn với kiểu `Rectangle`. Sau đó, ta chuyển hàm `area` vào bên trong
dấu ngoặc nhọn của `impl` và đổi tham số đầu tiên (và trong trường hợp này là tham số duy nhất)
thành `self` trong phần khai báo cũng như mọi nơi trong thân hàm. Trong
`main`, nơi ta gọi hàm `area` và truyền `rect1` làm đối số,
ta có thể dùng _cú pháp phương thức_ để gọi phương thức `area` trên instance
`Rectangle` của mình. Cú pháp phương thức được đặt sau một instance: Ta thêm dấu chấm, tiếp theo là
tên phương thức, dấu ngoặc đơn và mọi đối số.

Trong phần khai báo của `area`, ta dùng `&self` thay vì `rectangle: &Rectangle`.
Thực ra, `&self` là dạng viết tắt của `self: &Self`. Trong một khối `impl`,
kiểu `Self` là bí danh cho kiểu mà khối `impl` được viết cho nó. Phương thức phải
có một tham số tên là `self` với kiểu `Self` làm tham số đầu tiên, vì vậy Rust
cho phép ta viết tắt bằng cách chỉ dùng tên `self` ở vị trí tham số đầu tiên.
Lưu ý rằng ta vẫn cần dùng `&` trước dạng viết tắt `self` để
cho biết phương thức này mượn instance `Self`, giống như cách ta đã làm trong
`rectangle: &Rectangle`. Phương thức có thể nhận quyền sở hữu `self`, mượn bất biến `self`
như ở đây, hoặc mượn khả biến `self`, giống như với mọi tham số khác.

Ở đây, ta chọn `&self` vì cùng lý do đã dùng `&Rectangle` trong phiên bản hàm:
Ta không muốn nhận quyền sở hữu, mà chỉ muốn đọc dữ liệu trong
struct chứ không ghi vào đó. Nếu muốn thay đổi instance mà ta gọi phương thức trên
như một phần công việc của phương thức, ta sẽ dùng `&mut self` làm
tham số đầu tiên. Phương thức nhận quyền sở hữu instance bằng cách chỉ dùng `self`
làm tham số đầu tiên khá hiếm gặp; kỹ thuật này thường được dùng khi phương thức biến đổi
`self` thành một thứ khác và ta muốn ngăn bên gọi sử dụng instance ban đầu
sau khi biến đổi.

Lý do chính để dùng phương thức thay vì hàm, ngoài việc có cú pháp phương thức và không phải
lặp lại kiểu của `self` trong phần khai báo của mọi phương thức, là để sắp xếp
mã. Ta đặt mọi thao tác có thể thực hiện với một instance của một kiểu vào cùng một khối
`impl`, thay vì buộc những người dùng sau này phải tìm các khả năng của
`Rectangle` ở nhiều nơi khác nhau trong thư viện mà ta cung cấp.

Lưu ý rằng ta có thể đặt cho phương thức cùng tên với một trong các trường của struct.
Ví dụ, ta có thể định nghĩa một phương thức trên `Rectangle` cũng có tên là
`width`:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-06-method-field-interaction/src/main.rs:here}}
```

</Listing>

Ở đây, ta chọn để phương thức `width` trả về `true` nếu giá trị trong
trường `width` của instance lớn hơn `0`, và trả về `false` nếu giá trị là
`0`: Ta có thể sử dụng một trường bên trong phương thức cùng tên cho bất kỳ mục đích nào. Trong
`main`, khi đặt dấu ngoặc đơn sau `rect1.width`, Rust biết ta muốn gọi
phương thức `width`. Khi không dùng dấu ngoặc đơn, Rust biết ta muốn truy cập trường
`width`.

Thông thường, nhưng không phải lúc nào cũng vậy, khi đặt cho phương thức cùng tên với một trường, ta muốn
nó chỉ trả về giá trị trong trường và không làm gì khác. Những phương thức như vậy
được gọi là _getter_, và Rust không tự động triển khai chúng cho các trường struct như một số ngôn ngữ khác.
Getter hữu ích vì ta có thể đặt trường ở chế độ private nhưng để phương thức ở chế độ public, qua đó cho phép
chỉ đọc trường đó như một phần trong public API của kiểu. Ta sẽ thảo luận về public và private
cũng như cách chỉ định trường hoặc phương thức là public hay private trong [Chương
7][public]<!-- ignore -->.

> ### Toán tử `->` đâu rồi?
>
> Trong C và C++, có hai toán tử khác nhau để gọi phương thức: Ta dùng
> `.` khi gọi phương thức trực tiếp trên đối tượng và `->` khi gọi
> phương thức trên con trỏ tới đối tượng và cần giải tham chiếu con trỏ trước. Nói cách khác, nếu
> `object` là con trỏ,
> `object->something()` tương tự như `(*object).something()`.
>
> Rust không có toán tử tương đương với `->`; thay vào đó, Rust có một
> tính năng gọi là _tự động tham chiếu và giải tham chiếu_. Gọi phương thức là
> một trong số ít trường hợp trong Rust có hành vi này.
>
> Cách hoạt động như sau: Khi gọi một phương thức bằng `object.something()`, Rust
> tự động thêm `&`, `&mut` hoặc `*` để `object` khớp với
> phần khai báo của phương thức. Nói cách khác, những cách viết sau đây tương đương:
>
> <!-- CAN'T EXTRACT SEE BUG https://github.com/rust-lang/mdBook/issues/1127 -->
>
> ```rust
> # #[derive(Debug,Copy,Clone)]
> # struct Point {
> #     x: f64,
> #     y: f64,
> # }
> #
> # impl Point {
> #    fn distance(&self, other: &Point) -> f64 {
> #        let x_squared = f64::powi(other.x - self.x, 2);
> #        let y_squared = f64::powi(other.y - self.y, 2);
> #
> #        f64::sqrt(x_squared + y_squared)
> #    }
> # }
> # let p1 = Point { x: 0.0, y: 0.0 };
> # let p2 = Point { x: 5.0, y: 6.5 };
> p1.distance(&p2);
> (&p1).distance(&p2);
> ```
>
> Cách viết đầu tiên trông gọn gàng hơn nhiều. Hành vi tự động tham chiếu này hoạt động
> vì phương thức có một receiver rõ ràng — kiểu của `self`. Dựa vào receiver
> và tên phương thức, Rust có thể xác định rõ phương thức đang đọc (`&self`),
> sửa đổi (`&mut self`) hay tiêu thụ (`self`). Việc Rust ngầm thực hiện thao tác mượn
> đối với receiver của phương thức là yếu tố quan trọng giúp việc dùng quyền sở hữu trở nên thuận tiện trong thực tế.

### Phương thức có nhiều tham số

Hãy luyện tập sử dụng phương thức bằng cách triển khai phương thức thứ hai trên struct
`Rectangle`. Lần này, ta muốn một instance của `Rectangle` nhận một instance khác
của `Rectangle` và trả về `true` nếu instance `Rectangle` thứ hai có thể nằm trọn
bên trong `self` (instance `Rectangle` thứ nhất); nếu không thì trả về `false`.
Tức là sau khi định nghĩa phương thức `can_hold`, ta muốn có thể viết
chương trình như trong Listing 5-14.

<Listing number="5-14" file-name="src/main.rs" caption="Using the as-yet-unwritten `can_hold` method">

```rust,ignore
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-14/src/main.rs}}
```

</Listing>

Kết quả mong đợi sẽ trông như sau vì cả hai kích thước của
`rect2` đều nhỏ hơn kích thước của `rect1`, nhưng `rect3` rộng hơn
`rect1`:

```text
Can rect1 hold rect2? true
Can rect1 hold rect3? false
```

Ta biết mình muốn định nghĩa một phương thức, nên phương thức sẽ nằm trong khối `impl Rectangle`.
Tên phương thức sẽ là `can_hold`, và nó sẽ nhận một tham chiếu mượn bất biến
tới một `Rectangle` khác làm tham số. Ta có thể xác định kiểu của
tham số bằng cách xem đoạn mã gọi phương thức:
`rect1.can_hold(&rect2)` truyền vào `&rect2`, tức là một tham chiếu mượn bất biến tới
`rect2`, một instance của `Rectangle`. Điều này hợp lý vì ta chỉ cần
đọc `rect2` (chứ không ghi vào, nếu vậy ta sẽ cần một tham chiếu mượn khả biến),
đồng thời muốn `main` giữ quyền sở hữu `rect2` để có thể sử dụng lại sau khi gọi
phương thức `can_hold`. Giá trị trả về của `can_hold` sẽ là
Boolean, và phần triển khai sẽ kiểm tra xem chiều rộng và chiều cao của
`self` có lần lượt lớn hơn chiều rộng và chiều cao của `Rectangle` còn lại hay không.
Hãy thêm phương thức `can_hold` mới vào khối `impl` trong
Listing 5-13, như minh họa trong Listing 5-15.

<Listing number="5-15" file-name="src/main.rs" caption="Implementing the `can_hold` method on `Rectangle` that takes another `Rectangle` instance as a parameter">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-15/src/main.rs:here}}
```

</Listing>

Khi chạy đoạn mã này với hàm `main` trong Listing 5-14, ta sẽ nhận được
kết quả mong muốn. Phương thức có thể nhận nhiều tham số; ta thêm chúng vào
phần khai báo sau tham số `self`, và các tham số này hoạt động giống như
tham số trong hàm.

### Hàm liên kết

Tất cả các hàm được định nghĩa bên trong khối `impl` được gọi là _hàm liên kết (associated functions)_ vì chúng được liên kết với kiểu có tên nằm sau `impl`. Ta có thể định nghĩa các hàm liên kết không có `self` làm tham số đầu tiên (và do đó không phải là phương thức), vì chúng không cần một thể hiện của kiểu để hoạt động. Trước đây, ta đã sử dụng một hàm như vậy: hàm `String::from` được định nghĩa trên kiểu `String`.

Các hàm liên kết không phải là phương thức thường được dùng làm hàm tạo (constructor) để trả về một thể hiện mới của struct. Những hàm này thường được gọi là `new`, nhưng `new` không phải là tên đặc biệt và cũng không được tích hợp sẵn trong ngôn ngữ. Ví dụ, ta có thể chọn cung cấp một hàm liên kết tên là `square` với một tham số kích thước và dùng giá trị đó làm cả chiều rộng lẫn chiều cao, nhờ vậy việc tạo một `Rectangle` hình vuông sẽ dễ dàng hơn so với việc phải chỉ định cùng một giá trị hai lần:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-03-associated-functions/src/main.rs:here}}
```

Các từ khóa `Self` trong kiểu trả về và trong phần thân hàm là bí danh của kiểu xuất hiện sau từ khóa `impl`, trong trường hợp này là `Rectangle`.

Để gọi hàm liên kết này, ta dùng cú pháp `::` cùng với tên struct; `let sq = Rectangle::square(3);` là một ví dụ. Hàm này được đặt trong namespace của struct: Cú pháp `::` được dùng cho cả hàm liên kết lẫn namespace do các module tạo ra. Ta sẽ thảo luận về module trong [Chương 7][modules]<!-- ignore -->.

### Nhiều khối `impl`

Mỗi struct có thể có nhiều khối `impl`. Ví dụ, Listing 5-15 tương đương với đoạn mã trong Listing 5-16, trong đó mỗi phương thức nằm trong một khối `impl` riêng.

<Listing number="5-16" caption="Rewriting Listing 5-15 using multiple `impl` blocks">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-16/src/main.rs:here}}
```

</Listing>

Trong trường hợp này, không có lý do gì để tách các phương thức này thành nhiều khối `impl`, nhưng cú pháp này vẫn hợp lệ. Trong Chương 10, khi thảo luận về kiểu generic và trait, ta sẽ thấy một trường hợp mà nhiều khối `impl` rất hữu ích.

## Tóm tắt

Struct cho phép bạn tạo các kiểu tùy chỉnh có ý nghĩa trong miền vấn đề của mình. Bằng cách sử dụng struct, bạn có thể giữ các phần dữ liệu liên quan kết nối với nhau và đặt tên cho từng phần để mã của bạn rõ ràng hơn. Trong các khối `impl`, bạn có thể định nghĩa các hàm liên kết với kiểu của mình; phương thức là một dạng hàm liên kết cho phép bạn xác định hành vi của các thể hiện thuộc struct.

Tuy nhiên, struct không phải là cách duy nhất để tạo kiểu tùy chỉnh: hãy cùng tìm hiểu tính năng enum của Rust để bổ sung thêm một công cụ vào bộ công cụ của bạn.

[enums]: ch06-00-enums.html
[trait-objects]: ch18-02-trait-objects.md
[public]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html#exposing-paths-with-the-pub-keyword
[modules]: ch07-02-defining-modules-to-control-scope-and-privacy.html