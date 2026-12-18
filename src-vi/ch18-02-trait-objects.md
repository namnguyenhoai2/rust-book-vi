<!-- Các tiêu đề cũ. Đừng xóa, nếu không các liên kết có thể bị hỏng. -->

<a id="using-trait-objects-that-allow-for-values-of-different-types"></a>

## Dùng Trait Object để trừu tượng hóa hành vi dùng chung

Trong Chương 8, chúng ta đã đề cập rằng một hạn chế của vector là chúng chỉ có thể
lưu trữ các phần tử thuộc một kiểu. Trong Ví dụ 8-9, chúng ta đã tạo cách khắc phục
bằng cách định nghĩa một enum `SpreadsheetCell` có các biến thể để chứa số nguyên, số thực
và văn bản. Nhờ vậy, chúng ta có thể lưu trữ các kiểu dữ liệu khác nhau trong từng ô
mà vẫn có một vector biểu diễn một hàng ô. Đây là một giải pháp hoàn toàn phù hợp
khi các mục có thể thay thế cho nhau của chúng ta thuộc một tập hợp kiểu cố định mà
chúng ta biết khi biên dịch mã.

Tuy nhiên, đôi khi chúng ta muốn người dùng thư viện có thể mở rộng tập hợp các
kiểu hợp lệ trong một tình huống cụ thể. Để minh họa cách thực hiện, chúng ta sẽ
tạo một công cụ giao diện người dùng đồ họa (GUI) mẫu, lần lượt duyệt qua danh sách
các mục và gọi phương thức `draw` trên từng mục để vẽ mục đó lên màn hình—một
kỹ thuật phổ biến trong các công cụ GUI. Chúng ta sẽ tạo một crate thư viện có tên
`gui` chứa cấu trúc của một thư viện GUI. Crate này có thể bao gồm một số
kiểu để mọi người sử dụng, chẳng hạn như `Button` hoặc `TextField`. Ngoài ra,
người dùng `gui` sẽ muốn tạo các kiểu riêng có thể được vẽ: Chẳng hạn, một lập
trình viên có thể thêm một `Image`, còn người khác có thể thêm một
`SelectBox`.

Khi viết thư viện, chúng ta không thể biết và định nghĩa tất cả các kiểu mà những
lập trình viên khác có thể muốn tạo. Nhưng chúng ta biết rằng `gui` cần theo dõi
nhiều giá trị thuộc các kiểu khác nhau, đồng thời cần gọi phương thức `draw` trên
mỗi giá trị có kiểu khác nhau đó. Chúng ta không cần biết chính xác điều gì sẽ xảy
ra khi gọi phương thức `draw`; chỉ cần biết giá trị đó có phương thức ấy để
chúng ta gọi.

Trong một ngôn ngữ có tính kế thừa, chúng ta có thể định nghĩa một class tên là
`Component` có phương thức tên là `draw`. Các class khác, chẳng hạn như
`Button`, `Image` và `SelectBox`, sẽ kế thừa từ `Component` và do đó
cũng kế thừa phương thức `draw`. Mỗi class có thể ghi đè phương thức
`draw` để định nghĩa hành vi riêng, còn framework có thể xem tất cả các kiểu
như những instance của `Component` và gọi `draw` trên chúng. Nhưng vì Rust
không có tính kế thừa, chúng ta cần một cách khác để cấu trúc thư viện
`gui`, cho phép người dùng tạo các kiểu mới tương thích với thư viện.

### Định nghĩa Trait cho hành vi chung

Để triển khai hành vi mà chúng ta muốn `gui` có, chúng ta sẽ định nghĩa một trait
tên là `Draw` với một phương thức tên là `draw`. Sau đó, chúng ta có thể định
nghĩa một vector nhận trait object. _Trait object_ trỏ đến cả một instance của
kiểu triển khai trait mà chúng ta chỉ định và một bảng dùng để tra cứu các phương
thức của trait trên kiểu đó tại runtime. Chúng ta tạo trait object bằng cách chỉ
định một dạng con trỏ nào đó, chẳng hạn như tham chiếu hoặc smart pointer
`Box<T>`, tiếp theo là từ khóa `dyn`, rồi chỉ định trait tương ứng. (Chúng ta
sẽ nói về lý do trait object phải dùng con trỏ trong [“Các kiểu có kích thước
động và Trait `Sized`”][dynamically-sized]<!-- ignore --> ở Chương 20.) Chúng ta có thể
dùng trait object thay cho kiểu generic hoặc kiểu cụ thể. Ở bất cứ nơi nào dùng
trait object, hệ thống kiểu của Rust sẽ đảm bảo tại thời điểm biên dịch rằng mọi
giá trị được dùng trong ngữ cảnh đó đều triển khai trait của trait object. Vì vậy,
chúng ta không cần biết tất cả các kiểu có thể có tại thời điểm biên dịch.

Chúng ta đã đề cập rằng trong Rust, chúng ta tránh gọi struct và enum là “object”
để phân biệt chúng với object trong các ngôn ngữ khác. Trong struct hoặc enum,
dữ liệu trong các trường của struct và hành vi trong các khối `impl` được tách
riêng, còn trong các ngôn ngữ khác, dữ liệu và hành vi kết hợp thành một khái niệm
thường được gọi là object. Trait object khác với object trong các ngôn ngữ khác ở
chỗ chúng ta không thể thêm dữ liệu vào trait object. Trait object không hữu dụng
tổng quát như object trong các ngôn ngữ khác: mục đích cụ thể của chúng là cho
phép trừu tượng hóa dựa trên hành vi chung.

Ví dụ 18-3 minh họa cách định nghĩa một trait tên là `Draw` với một phương thức
tên là `draw`.

<Listing number="18-3" file-name="src/lib.rs" caption="Definition of the `Draw` trait">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-03/src/lib.rs}}
```

</Listing>

Cú pháp này hẳn quen thuộc với những gì chúng ta đã thảo luận về cách định nghĩa
trait ở Chương 10. Tiếp theo là một cú pháp mới: Ví dụ 18-4 định nghĩa một struct
tên là `Screen` chứa một vector tên là `components`. Vector này có kiểu
`Box<dyn Draw>`, là một trait object; nó đại diện cho bất kỳ kiểu nào bên trong một
`Box` triển khai trait `Draw`.

<Listing number="18-4" file-name="src/lib.rs" caption="Definition of the `Screen` struct with a `components` field holding a vector of trait objects that implement the `Draw` trait">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-04/src/lib.rs:here}}
```

</Listing>

Trên struct `Screen`, chúng ta sẽ định nghĩa một phương thức tên là `run`,
phương thức này sẽ gọi phương thức `draw` trên từng `components` của nó, như minh
họa trong Ví dụ 18-5.

<Listing number="18-5" file-name="src/lib.rs" caption="A `run` method on `Screen` that calls the `draw` method on each component">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-05/src/lib.rs:here}}
```

</Listing>

Cách này hoạt động khác với việc định nghĩa một struct dùng tham số kiểu generic
có trait bound. Mỗi lần, tham số kiểu generic chỉ có thể được thay bằng một kiểu
cụ thể, trong khi trait object cho phép nhiều kiểu cụ thể thay thế trait object
tại runtime. Ví dụ, chúng ta có thể định nghĩa struct `Screen` bằng kiểu generic
và trait bound, như trong Ví dụ 18-6.

<Listing number="18-6" file-name="src/lib.rs" caption="An alternate implementation of the `Screen` struct and its `run` method using generics and trait bounds">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-06/src/lib.rs:here}}
```

</Listing>

Cách này giới hạn chúng ta ở một instance `Screen` có danh sách các thành phần đều
thuộc kiểu `Button` hoặc đều thuộc kiểu `TextField`. Nếu bạn chỉ bao giờ dùng các
collection đồng nhất, thì nên dùng generic và trait bound hơn, vì các định nghĩa
sẽ được monomorphize tại thời điểm biên dịch để dùng các kiểu cụ thể.

Mặt khác, với phương thức dùng trait object, một instance `Screen` có thể chứa
một `Vec<T>` bao gồm cả một `Box<Button>` lẫn một
`Box<TextField>`. Hãy cùng xem cách hoạt động này, rồi chúng ta sẽ bàn về những ảnh
hưởng đến hiệu năng tại runtime.

### Triển khai Trait

Bây giờ, chúng ta sẽ thêm một số kiểu triển khai trait `Draw`. Chúng ta sẽ cung cấp
kiểu `Button`. Một lần nữa, việc thực sự triển khai thư viện GUI nằm ngoài phạm vi
cuốn sách này, nên phương thức `draw` sẽ không có phần thân triển khai hữu dụng.
Để hình dung việc triển khai có thể trông như thế nào, một struct `Button` có thể có
các trường cho `width`, `height` và `label`, như trong Ví dụ 18-7.

<Listing number="18-7" file-name="src/lib.rs" caption="A `Button` struct that implements the `Draw` trait">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-07/src/lib.rs:here}}
```

</Listing>

Các trường `width`, `height` và `label` trên `Button` sẽ khác
với các trường trên những thành phần khác; chẳng hạn, một kiểu `TextField` có thể có
cùng những trường đó cùng với một trường `placeholder`. Mỗi kiểu chúng ta muốn vẽ lên
màn hình sẽ triển khai trait `Draw`, nhưng dùng mã khác nhau trong phương thức
`draw` để định nghĩa cách vẽ kiểu cụ thể đó, như `Button` đã làm ở đây
(không có mã GUI thực tế, như đã đề cập). Chẳng hạn, kiểu `Button` có thể có thêm
một khối `impl` chứa các phương thức liên quan đến những gì xảy ra khi người
dùng nhấp vào nút. Những phương thức này không áp dụng cho các kiểu như
`TextField`.

Nếu người dùng thư viện quyết định triển khai một struct `SelectBox` có các trường
`width`, `height` và `options`, họ cũng sẽ triển khai trait
`Draw` cho kiểu `SelectBox`, như trong Ví dụ 18-8.

<Listing number="18-8" file-name="src/main.rs" caption="Another crate using `gui` and implementing the `Draw` trait on a `SelectBox` struct">

```rust,ignore
{{#rustdoc_include ../listings/ch18-oop/listing-18-08/src/main.rs:here}}
```

</Listing>

Giờ đây, người dùng thư viện có thể viết hàm `main` để tạo một instance
`Screen`. Họ có thể thêm một `SelectBox` và một `Button` vào instance
`Screen` bằng cách đặt từng mục vào một `Box<T>` để biến chúng thành trait
object. Sau đó, họ có thể gọi phương thức `run` trên instance
`Screen`, phương thức này sẽ gọi `draw` trên từng thành phần. Ví dụ 18-9 minh
họa cách triển khai này.

<Listing number="18-9" file-name="src/main.rs" caption="Using trait objects to store values of different types that implement the same trait">

```rust,ignore
{{#rustdoc_include ../listings/ch18-oop/listing-18-09/src/main.rs:here}}
```

</Listing>

Khi viết thư viện, chúng ta không biết rằng có thể ai đó sẽ thêm kiểu
`SelectBox`, nhưng phần triển khai `Screen` của chúng ta vẫn có thể xử lý kiểu
mới và vẽ nó vì `SelectBox` triển khai trait `Draw`, nghĩa là nó triển khai
phương thức `draw`.

Khái niệm này—chỉ quan tâm đến những thông điệp mà một giá trị phản hồi thay vì
kiểu cụ thể của giá trị đó—tương tự với khái niệm _duck typing_ trong các ngôn ngữ
động: Nếu nó đi như vịt và kêu như vịt, thì hẳn nó là vịt! Trong phần triển khai
`run` trên `Screen` ở Ví dụ 18-5, `run` không cần biết kiểu cụ thể
của từng thành phần. Nó không kiểm tra thành phần đó có phải là instance của
`Button` hay `SelectBox` hay không; nó chỉ gọi phương thức `draw` trên
thành phần. Bằng cách chỉ định `Box<dyn Draw>` làm kiểu của các giá trị trong vector
`components`, chúng ta đã định nghĩa `Screen` sao cho cần các giá trị mà chúng ta có
thể gọi phương thức `draw` trên đó.

Ưu điểm của việc dùng đối tượng trait và hệ thống kiểu của Rust để viết mã
tương tự như mã dùng duck typing là chúng ta không bao giờ phải kiểm tra xem
một giá trị có triển khai một phương thức cụ thể tại runtime hay phải lo lắng
về việc gặp lỗi nếu một giá trị không triển khai phương thức đó nhưng chúng ta
vẫn gọi nó. Rust sẽ không biên dịch mã của chúng ta nếu các giá trị không triển
khai những trait mà đối tượng trait cần.

Ví dụ, Listing 18-10 cho thấy điều gì xảy ra nếu chúng ta cố tạo một `Screen`
với một `String` làm thành phần.

<Listing number="18-10" file-name="src/main.rs" caption="Attempting to use a type that doesn’t implement the trait object’s trait">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch18-oop/listing-18-10/src/main.rs}}
```

</Listing>

Chúng ta sẽ gặp lỗi này vì `String` không triển khai trait `Draw`:

```console
{{#include ../listings/ch18-oop/listing-18-10/output.txt}}
```

Lỗi này cho chúng ta biết rằng hoặc chúng ta đang truyền thứ không định truyền vào `Screen`, nên cần truyền một kiểu khác, hoặc chúng ta nên triển khai
`Draw` trên `String` để `Screen` có thể gọi `draw` trên nó.

<!-- Old headings. Do not remove or links may break. -->

<a id="trait-objects-perform-dynamic-dispatch"></a>

### Thực hiện dispatch động

Hãy nhớ lại cuộc thảo luận trong [“Hiệu năng của mã sử dụng
generics”][performance-of-code-using-generics]<!-- ignore --> ở Chương 10 về
quá trình đơn hình hóa mà compiler thực hiện với generics: Compiler tạo ra các
phần triển khai không dùng generic của hàm và phương thức cho mỗi kiểu cụ thể
được dùng thay cho tham số kiểu generic. Mã tạo ra sau quá trình đơn hình hóa
thực hiện _dispatch tĩnh (static dispatch)_, tức là khi compiler biết bạn đang
gọi phương thức nào tại thời điểm biên dịch. Điều này trái ngược với _dispatch
động (dynamic dispatch)_, khi compiler không thể xác định tại thời điểm biên
dịch bạn đang gọi phương thức nào. Trong trường hợp dispatch động, compiler
phát sinh mã để xác định phương thức cần gọi tại runtime.

Khi dùng đối tượng trait, Rust phải sử dụng dispatch động. Compiler không biết
tất cả các kiểu có thể được dùng với mã sử dụng đối tượng trait, nên không biết
phải gọi phương thức nào được triển khai trên kiểu nào. Thay vào đó, tại
runtime, Rust dùng các con trỏ bên trong đối tượng trait để xác định phương
thức cần gọi. Việc tra cứu này phát sinh chi phí runtime mà dispatch tĩnh không
có. Dispatch động cũng ngăn compiler chọn inline mã của phương thức, từ đó
ngăn cản một số tối ưu hóa. Rust còn có một số quy tắc về nơi bạn có thể và
không thể dùng dispatch động, gọi là _dyn compatibility_. Các quy tắc đó nằm
ngoài phạm vi của nội dung này, nhưng bạn có thể đọc thêm về chúng
[trong tài liệu tham khảo][dyn-compatibility]<!-- ignore -->. Tuy nhiên, chúng ta đã có thêm
sự linh hoạt trong mã viết ở Listing 18-5 và có thể hỗ trợ điều đó trong
Listing 18-9, vì vậy đây là một sự đánh đổi cần cân nhắc.

[performance-of-code-using-generics]: ch10-01-syntax.html#performance-of-code-using-generics
[dynamically-sized]: ch20-03-advanced-types.html#dynamically-sized-types-and-the-sized-trait
[dyn-compatibility]: https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility