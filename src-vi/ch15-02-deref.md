<!-- Old headings. Do not remove or links may break. -->

<a id="treating-smart-pointers-like-regular-references-with-the-deref-trait"></a>
<a id="treating-smart-pointers-like-regular-references-with-deref"></a>

## Coi con trỏ thông minh như tham chiếu thông thường

Việc triển khai trait `Deref` cho phép bạn tùy chỉnh cách hoạt động của
_toán tử giải tham chiếu_ `*` (đừng nhầm với toán tử nhân hoặc toán tử glob).
Bằng cách triển khai `Deref` theo cách cho phép coi con trỏ thông minh
như tham chiếu thông thường, bạn có thể viết mã hoạt động trên các tham chiếu
rồi dùng mã đó với cả con trỏ thông minh.

Trước tiên, hãy xem toán tử giải tham chiếu hoạt động như thế nào với các tham chiếu thông thường.
Sau đó, chúng ta sẽ thử định nghĩa một kiểu tùy chỉnh hoạt động giống như `Box<T>` và xem vì sao
toán tử giải tham chiếu không hoạt động như với tham chiếu trên kiểu mới định nghĩa này.
Chúng ta sẽ tìm hiểu cách triển khai trait `Deref` giúp
con trỏ thông minh hoạt động theo cách tương tự như tham chiếu. Tiếp đó, chúng ta sẽ xem xét
tính năng deref coercion của Rust và cách tính năng này cho phép chúng ta làm việc với cả tham chiếu lẫn
con trỏ thông minh.

<!-- Old headings. Do not remove or links may break. -->

<a id="following-the-pointer-to-the-value-with-the-dereference-operator"></a>
<a id="following-the-pointer-to-the-value"></a>

### Theo tham chiếu đến giá trị

Tham chiếu thông thường là một loại con trỏ. Có thể hình dung con trỏ như
một mũi tên trỏ đến giá trị được lưu ở một nơi khác. Trong Listing 15-6, chúng ta tạo
một tham chiếu đến giá trị `i32`, sau đó dùng toán tử giải tham chiếu để lần theo
tham chiếu đến giá trị đó.

<Listing number="15-6" file-name="src/main.rs" caption="Using the dereference operator to follow a reference to an `i32` value">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-06/src/main.rs}}
```

</Listing>

Biến `x` chứa một giá trị `i32` là `5`. Chúng ta gán `y` bằng một tham chiếu đến
`x`. Ta có thể khẳng định rằng `x` bằng `5`. Tuy nhiên, nếu muốn khẳng định về
giá trị trong `y`, chúng ta phải dùng `*y` để lần theo tham chiếu
đến giá trị mà nó trỏ tới (do đó có tên là _giải tham chiếu_), để trình biên dịch có thể
so sánh giá trị thực. Sau khi giải tham chiếu `y`, chúng ta có thể truy cập
giá trị số nguyên mà `y` trỏ tới và so sánh nó với `5`.

Nếu thử viết `assert_eq!(5, y);`, chúng ta sẽ gặp lỗi biên dịch sau:

```console
{{#include ../listings/ch15-smart-pointers/output-only-01-comparing-to-reference/output.txt}}
```

Không thể so sánh một số với tham chiếu đến một số vì chúng có kiểu khác nhau.
Chúng ta phải dùng toán tử giải tham chiếu để lần theo tham chiếu
đến giá trị mà nó trỏ tới.

### Dùng `Box<T>` như tham chiếu

Chúng ta có thể viết lại mã trong Listing 15-6 để dùng `Box<T>` thay vì
tham chiếu; toán tử giải tham chiếu dùng trên `Box<T>` trong Listing 15-7
hoạt động giống như toán tử giải tham chiếu dùng trên tham chiếu trong
Listing 15-6.

<Listing number="15-7" file-name="src/main.rs" caption="Using the dereference operator on a `Box<i32>`">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-07/src/main.rs}}
```

</Listing>

Điểm khác biệt chính giữa Listing 15-7 và Listing 15-6 là ở đây chúng ta đặt
`y` thành một thực thể của box trỏ đến bản sao của giá trị `x`, thay vì
một tham chiếu trỏ đến giá trị `x`. Trong khẳng định cuối cùng, chúng ta có thể dùng
toán tử giải tham chiếu để lần theo con trỏ của box giống như khi
`y` là một tham chiếu. Tiếp theo, chúng ta sẽ tìm hiểu điều gì đặc biệt ở `Box<T>`
giúp ta có thể dùng toán tử giải tham chiếu bằng cách tự định nghĩa kiểu box.

### Tự định nghĩa con trỏ thông minh

Hãy tạo một kiểu bọc tương tự kiểu `Box<T>` do thư viện chuẩn cung cấp để tìm hiểu cách
các kiểu con trỏ thông minh hoạt động khác với tham chiếu theo mặc định. Sau đó, chúng ta sẽ xem
cách bổ sung khả năng dùng toán tử giải tham chiếu.

> Lưu ý: Có một khác biệt lớn giữa kiểu `MyBox<T>` mà chúng ta sắp
> xây dựng và kiểu `Box<T>` thực sự: phiên bản của chúng ta sẽ không lưu dữ liệu trên heap.
> Ví dụ này tập trung vào `Deref`, vì vậy vị trí lưu dữ liệu thực tế
> không quan trọng bằng hành vi giống con trỏ.

Kiểu `Box<T>` cuối cùng được định nghĩa dưới dạng một tuple struct có một phần tử, nên
Listing 15-8 định nghĩa kiểu `MyBox<T>` theo cách tương tự. Chúng ta cũng sẽ định nghĩa một
hàm `new` tương ứng với hàm `new` được định nghĩa trên `Box<T>`.

<Listing number="15-8" file-name="src/main.rs" caption="Defining a `MyBox<T>` type">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-08/src/main.rs:here}}
```

</Listing>

Chúng ta định nghĩa một struct có tên `MyBox` và khai báo tham số tổng quát `T` vì muốn
kiểu của mình chứa được giá trị thuộc bất kỳ kiểu nào. Kiểu `MyBox` là một tuple struct
có một phần tử thuộc kiểu `T`. Hàm `MyBox::new` nhận một tham số thuộc
kiểu `T` và trả về một thực thể `MyBox` chứa giá trị được truyền vào.

Hãy thử thêm hàm `main` trong Listing 15-7 vào Listing 15-8 và
chỉnh sửa để dùng kiểu `MyBox<T>` mà chúng ta đã định nghĩa thay cho `Box<T>`. Mã
trong Listing 15-9 sẽ không biên dịch được vì Rust không biết cách
giải tham chiếu `MyBox`.

<Listing number="15-9" file-name="src/main.rs" caption="Attempting to use `MyBox<T>` in the same way we used references and `Box<T>`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-09/src/main.rs:here}}
```

</Listing>

Đây là lỗi biên dịch phát sinh:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-09/output.txt}}
```

Không thể giải tham chiếu kiểu `MyBox<T>` vì chúng ta chưa triển khai
khả năng đó cho kiểu này. Để cho phép giải tham chiếu bằng toán tử `*`, chúng ta
triển khai trait `Deref`.

<!-- Old headings. Do not remove or links may break. -->

<a id="treating-a-type-like-a-reference-by-implementing-the-deref-trait"></a>

### Triển khai trait `Deref`

Như đã trình bày trong [“Triển khai một trait cho một kiểu”][impl-trait]<!-- ignore --> ở
Chương 10, để triển khai một trait, chúng ta cần cung cấp các phần cài đặt cho
những phương thức bắt buộc của trait đó. Trait `Deref` do thư viện chuẩn cung cấp
yêu cầu chúng ta triển khai một phương thức có tên là `deref`, phương thức này mượn `self` và
trả về tham chiếu đến dữ liệu bên trong. Listing 15-10 chứa phần triển khai
`Deref` cần thêm vào định nghĩa của `MyBox<T>`.

<Listing number="15-10" file-name="src/main.rs" caption="Implementing `Deref` on `MyBox<T>`">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-10/src/main.rs:here}}
```

</Listing>

Cú pháp `type Target = T;` định nghĩa một kiểu liên kết (associated type) để trait `Deref`
sử dụng. Kiểu liên kết là một cách khai báo tham số tổng quát hơi khác, nhưng hiện tại bạn chưa cần
lo lắng về chúng; chúng ta sẽ tìm hiểu kỹ hơn về chúng trong Chương 20.

Chúng ta điền `&self.0` vào phần thân của phương thức `deref` để `deref`
trả về tham chiếu đến giá trị mà chúng ta muốn truy cập bằng toán tử `*`;
hãy nhớ lại từ [“Tạo các kiểu khác nhau bằng tuple struct”][tuple-structs]<!--
ignore --> ở Chương 5 rằng `.0` truy cập giá trị đầu tiên trong một tuple struct.
Hàm `main` trong Listing 15-9 gọi `*` trên giá trị `MyBox<T>` giờ
đã biên dịch được và các khẳng định đều thành công!

Nếu không có trait `Deref`, trình biên dịch chỉ có thể giải tham chiếu các tham chiếu `&`.
Phương thức `deref` cho phép trình biên dịch nhận một giá trị thuộc bất kỳ kiểu nào
triển khai `Deref` rồi gọi phương thức `deref` để lấy tham chiếu mà nó
biết cách giải tham chiếu.

Khi nhập `*y` trong Listing 15-9, phía sau Rust thực sự đã chạy đoạn mã này:

```rust,ignore
*(y.deref())
```

Rust thay toán tử `*` bằng lời gọi phương thức `deref`, rồi thực hiện một
phép giải tham chiếu thông thường, nhờ đó chúng ta không phải bận tâm xem có cần
gọi phương thức `deref` hay không. Tính năng này của Rust cho phép chúng ta viết mã
hoạt động giống hệt nhau dù đang dùng tham chiếu thông thường hay một kiểu triển khai
`Deref`.

Lý do phương thức `deref` trả về tham chiếu đến một giá trị, và phép giải tham chiếu
thông thường bên ngoài dấu ngoặc trong `*(y.deref())` vẫn cần thiết,
liên quan đến hệ thống quyền sở hữu. Nếu phương thức `deref` trả về trực tiếp giá trị
thay vì tham chiếu đến giá trị đó, giá trị sẽ bị move khỏi
`self`. Trong trường hợp này, cũng như trong hầu hết các trường hợp dùng toán tử giải tham chiếu,
chúng ta không muốn nhận quyền sở hữu giá trị bên trong `MyBox<T>`.

Lưu ý rằng mỗi lần dùng `*` trong mã, toán tử `*` được thay thế bằng một lời gọi đến phương thức `deref`
rồi một lời gọi đến toán tử `*`, chỉ một lần. Vì việc thay thế toán tử `*`
không lặp vô hạn, cuối cùng chúng ta nhận được dữ liệu thuộc kiểu `i32`, tương ứng với
`5` trong `assert_eq!` ở Listing 15-9.

<!-- Old headings. Do not remove or links may break. -->

<a id="implicit-deref-coercions-with-functions-and-methods"></a>
<a id="using-deref-coercions-in-functions-and-methods"></a>

### Dùng deref coercion trong hàm và phương thức

_Ép kiểu deref (deref coercion)_ chuyển một tham chiếu đến kiểu triển khai trait `Deref` thành tham chiếu đến một kiểu khác. Ví dụ: ép kiểu deref có thể chuyển `&String` thành `&str` vì `String` triển khai trait `Deref` sao cho trait này trả về `&str`. Ép kiểu deref là một tiện ích mà Rust tự thực hiện trên các đối số truyền vào hàm và phương thức, và chỉ hoạt động với các kiểu triển khai trait `Deref`. Việc này diễn ra tự động khi ta truyền tham chiếu đến giá trị của một kiểu cụ thể làm đối số cho một hàm hoặc phương thức có kiểu tham số không khớp với định nghĩa của hàm hoặc phương thức đó. Một chuỗi lời gọi phương thức `deref` sẽ chuyển kiểu ta cung cấp thành kiểu mà tham số yêu cầu.

Ép kiểu deref được bổ sung vào Rust để các lập trình viên khi viết lời gọi hàm và phương thức không cần thêm quá nhiều tham chiếu và giải tham chiếu tường minh bằng `&` và `*`. Tính năng ép kiểu deref cũng cho phép ta viết nhiều mã hơn có thể hoạt động với cả tham chiếu lẫn smart pointer.

Để xem ép kiểu deref hoạt động như thế nào, hãy sử dụng kiểu `MyBox<T>` mà ta đã định nghĩa trong Listing 15-8, cùng với phần triển khai `Deref` mà ta đã thêm trong Listing 15-10. Listing 15-11 cho thấy định nghĩa của một hàm có tham số là string slice.

<Listing number="15-11" file-name="src/main.rs" caption="A `hello` function that has the parameter `name` of type `&str`">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-11/src/main.rs:here}}
```

</Listing>

Ví dụ, ta có thể gọi hàm `hello` với một string slice làm đối số, chẳng hạn như `hello("Rust");`. Ép kiểu deref cho phép gọi `hello` bằng tham chiếu đến giá trị thuộc kiểu `MyBox<String>`, như minh họa trong Listing 15-12.

<Listing number="15-12" file-name="src/main.rs" caption="Calling `hello` with a reference to a `MyBox<String>` value, which works because of deref coercion">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-12/src/main.rs:here}}
```

</Listing>

Ở đây, ta gọi hàm `hello` với đối số `&m`, vốn là tham chiếu đến một giá trị `MyBox<String>`. Vì ta đã triển khai trait `Deref` cho `MyBox<T>` trong Listing 15-10, Rust có thể chuyển `&MyBox<String>` thành `&String` bằng cách gọi `deref`. Thư viện chuẩn cung cấp một phần triển khai `Deref` cho `String` trả về một string slice; thông tin này có trong tài liệu API của `Deref`. Rust gọi `deref` lần nữa để chuyển `&String` thành `&str`, khớp với định nghĩa của hàm `hello`.

Nếu Rust không triển khai ép kiểu deref, để gọi `hello` với một giá trị thuộc kiểu `&MyBox<String>`, ta sẽ phải viết mã như trong Listing 15-13 thay vì mã trong Listing 15-12.

<Listing number="15-13" file-name="src/main.rs" caption="The code we would have to write if Rust didn’t have deref coercion">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-13/src/main.rs:here}}
```

</Listing>

`(*m)` giải tham chiếu `MyBox<String>` thành một `String`. Sau đó, `&` và `[..]` lấy một string slice của `String` có độ dài bằng toàn bộ chuỗi để khớp với chữ ký của `hello`. Mã không dùng ép kiểu deref này khó đọc, khó viết và khó hiểu hơn vì phải xử lý tất cả những ký hiệu đó. Ép kiểu deref cho phép Rust tự động xử lý các chuyển đổi này.

Khi trait `Deref` được định nghĩa cho các kiểu liên quan, Rust sẽ phân tích các kiểu và dùng `Deref::deref` số lần cần thiết để có được tham chiếu khớp với kiểu của tham số. Số lần cần chèn `Deref::deref` được xác định tại thời điểm biên dịch, vì vậy tận dụng ép kiểu deref không gây ra chi phí runtime!

<!-- Tiêu đề cũ. Đừng xóa nếu không các liên kết có thể bị hỏng. -->

<a id="how-deref-coercion-interacts-with-mutability"></a>

### Xử lý ép kiểu deref với tham chiếu có thể thay đổi

Tương tự như cách dùng trait `Deref` để ghi đè toán tử `*` trên các tham chiếu bất biến, bạn có thể dùng trait `DerefMut` để ghi đè toán tử `*` trên các tham chiếu có thể thay đổi.

Rust thực hiện ép kiểu deref khi tìm thấy các kiểu và phần triển khai trait trong ba trường hợp sau:

1. Từ `&T` sang `&U` khi `T: Deref<Target=U>`
2. Từ `&mut T` sang `&mut U` khi `T: DerefMut<Target=U>`
3. Từ `&mut T` sang `&U` khi `T: Deref<Target=U>`

Hai trường hợp đầu giống nhau, ngoại trừ trường hợp thứ hai có tính khả biến. Trường hợp thứ nhất nêu rằng nếu bạn có một `&T` và `T` triển khai `Deref` cho một kiểu nào đó là `U`, thì bạn có thể nhận được một `&U` một cách minh bạch. Trường hợp thứ hai nêu rằng phép ép kiểu deref tương tự cũng diễn ra với các tham chiếu có thể thay đổi.

Trường hợp thứ ba phức tạp hơn: Rust cũng sẽ ép kiểu một tham chiếu có thể thay đổi thành tham chiếu bất biến. Nhưng chiều ngược lại thì _không_ thể: Tham chiếu bất biến sẽ không bao giờ được ép kiểu thành tham chiếu có thể thay đổi. Theo các quy tắc mượn, nếu bạn có một tham chiếu có thể thay đổi thì tham chiếu đó phải là tham chiếu duy nhất đến dữ liệu (nếu không, chương trình sẽ không biên dịch được). Chuyển một tham chiếu có thể thay đổi thành một tham chiếu bất biến sẽ không bao giờ vi phạm các quy tắc mượn. Chuyển một tham chiếu bất biến thành tham chiếu có thể thay đổi đòi hỏi tham chiếu bất biến ban đầu phải là tham chiếu duy nhất đến dữ liệu đó, nhưng các quy tắc mượn không đảm bảo điều này. Vì vậy, Rust không thể giả định rằng việc chuyển tham chiếu bất biến thành tham chiếu có thể thay đổi là khả thi.

[impl-trait]: ch10-02-traits.html#implementing-a-trait-on-a-type
[tuple-structs]: ch05-01-defining-structs.html#creating-different-types-with-tuple-structs