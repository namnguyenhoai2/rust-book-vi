## Một chương trình ví dụ sử dụng struct

Để hiểu khi nào chúng ta có thể muốn sử dụng struct, hãy viết một chương trình tính diện tích hình chữ nhật. Trước tiên, chúng ta sẽ dùng các biến riêng lẻ, sau đó tái cấu trúc chương trình cho đến khi dùng struct.

Hãy tạo một dự án binary mới bằng Cargo có tên _rectangles_. Chương trình sẽ nhận chiều rộng và chiều cao của hình chữ nhật, tính bằng pixel, rồi tính diện tích hình chữ nhật đó. Listing 5-8 trình bày một chương trình ngắn thực hiện chính xác việc này trong tệp _src/main.rs_ của dự án.

<Listing number="5-8" file-name="src/main.rs" caption="Calculating the area of a rectangle specified by separate width and height variables">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-08/src/main.rs:all}}
```

</Listing>

Bây giờ, hãy chạy chương trình này bằng `cargo run`:

```console
{{#include ../listings/ch05-using-structs-to-structure-related-data/listing-05-08/output.txt}}
```

Đoạn mã này tính được diện tích hình chữ nhật bằng cách gọi hàm `area` với từng kích thước, nhưng chúng ta có thể làm cho mã rõ ràng và dễ đọc hơn nữa.

Vấn đề của đoạn mã này thể hiện rõ trong phần signature của `area`:

```rust,ignore
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-08/src/main.rs:here}}
```

Hàm `area` được cho là tính diện tích của một hình chữ nhật, nhưng hàm chúng ta viết lại có hai tham số, và trong chương trình không có chỗ nào cho thấy các tham số này có liên quan với nhau. Việc nhóm chiều rộng và chiều cao lại với nhau sẽ giúp mã dễ đọc và dễ quản lý hơn. Chúng ta đã tìm hiểu một cách để làm điều đó trong phần [“Kiểu tuple”][the-tuple-type]<!-- ignore --> ở Chương 3: sử dụng tuple.

### Tái cấu trúc bằng tuple

Listing 5-9 trình bày một phiên bản khác của chương trình sử dụng tuple.

<Listing number="5-9" file-name="src/main.rs" caption="Specifying the width and height of the rectangle with a tuple">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-09/src/main.rs}}
```

</Listing>

Ở một khía cạnh, chương trình này tốt hơn. Tuple giúp chúng ta tạo thêm một chút cấu trúc, và giờ đây chúng ta chỉ truyền một đối số. Nhưng ở khía cạnh khác, phiên bản này lại kém rõ ràng hơn: Tuple không đặt tên cho các phần tử, vì vậy chúng ta phải truy cập các phần của tuple bằng chỉ mục, khiến phép tính khó hiểu hơn.

Việc nhầm lẫn chiều rộng với chiều cao không ảnh hưởng đến phép tính diện tích, nhưng sẽ thành vấn đề nếu chúng ta muốn vẽ hình chữ nhật lên màn hình! Chúng ta sẽ phải nhớ rằng `width` là chỉ mục `0` của tuple, còn `height` là chỉ mục `1`. Người khác sẽ càng khó hiểu và ghi nhớ điều này hơn nếu họ sử dụng mã của chúng ta. Vì chưa thể hiện ý nghĩa của dữ liệu trong mã, nên giờ đây chúng ta dễ đưa lỗi vào hơn.

<!-- Old headings. Do not remove or links may break. -->

<a id="refactoring-with-structs-adding-more-meaning"></a>

### Tái cấu trúc bằng struct

Chúng ta dùng struct để bổ sung ý nghĩa bằng cách đặt tên cho dữ liệu. Ta có thể chuyển tuple đang sử dụng thành một struct có tên cho toàn bộ giá trị cũng như tên cho từng phần, như minh họa trong Listing 5-10.

<Listing number="5-10" file-name="src/main.rs" caption="Defining a `Rectangle` struct">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-10/src/main.rs}}
```

</Listing>

Ở đây, chúng ta đã định nghĩa một struct có tên là `Rectangle`. Bên trong dấu ngoặc nhọn, chúng ta định nghĩa các field là `width` và `height`, cả hai đều có kiểu `u32`. Sau đó, trong `main`, chúng ta tạo một instance cụ thể của `Rectangle` có chiều rộng là `30` và chiều cao là `50`.

Giờ đây, hàm `area` được định nghĩa với một tham số tên là `rectangle`, có kiểu là một immutable borrow của instance struct `Rectangle`. Như đã đề cập ở Chương 4, chúng ta muốn borrow struct thay vì lấy ownership của nó. Bằng cách này, `main` giữ nguyên ownership và có thể tiếp tục sử dụng `rect1`, đó là lý do chúng ta dùng `&` trong function signature và khi gọi hàm.

Hàm `area` truy cập các field `width` và `height` của instance `Rectangle` (lưu ý rằng việc truy cập các field của một borrowed struct instance không di chuyển giá trị của field, đó là lý do bạn thường thấy các struct được borrow). Function signature của `area` giờ đây thể hiện chính xác ý định của chúng ta: Tính diện tích của `Rectangle`, sử dụng các field `width` và `height` của nó. Điều này cho thấy chiều rộng và chiều cao có liên quan với nhau, đồng thời đặt tên mô tả cho các giá trị thay vì dùng chỉ mục tuple `0` và `1`. Đây là một cải tiến giúp mã rõ ràng hơn.

<!-- Old headings. Do not remove or links may break. -->

<a id="adding-useful-functionality-with-derived-traits"></a>

### Bổ sung chức năng bằng derived trait

Khi debug chương trình, sẽ rất hữu ích nếu có thể in một instance của `Rectangle` để xem giá trị của tất cả các field. Listing 5-11 thử sử dụng macro [`println!`][println]<!-- ignore --> như chúng ta đã dùng trong các chương trước. Tuy nhiên, cách này sẽ không hoạt động.

<Listing number="5-11" file-name="src/main.rs" caption="Attempting to print a `Rectangle` instance">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-11/src/main.rs}}
```

</Listing>

Khi biên dịch đoạn mã này, chúng ta nhận được lỗi với thông điệp chính như sau:

```text
{{#include ../listings/ch05-using-structs-to-structure-related-data/listing-05-11/output.txt:3}}
```

Macro `println!` có thể định dạng theo nhiều cách, và theo mặc định, dấu ngoặc nhọn cho `println!` biết hãy sử dụng định dạng có tên là `Display`: đầu ra dành cho người dùng cuối. Các kiểu nguyên thủy mà chúng ta đã thấy cho đến nay mặc định triển khai `Display`, vì chỉ có một cách để hiển thị `1` hoặc bất kỳ kiểu nguyên thủy nào khác cho người dùng. Nhưng với struct, cách `println!` nên định dạng đầu ra không rõ ràng bằng, vì có nhiều cách hiển thị: Có dùng dấu phẩy hay không? Có in dấu ngoặc nhọn không? Có hiển thị tất cả các field không? Vì sự mơ hồ này, Rust không đoán xem chúng ta muốn gì, và struct không được cung cấp sẵn một triển khai của `Display` để dùng với `println!` và placeholder `{}`.

Nếu đọc tiếp phần lỗi, chúng ta sẽ thấy gợi ý hữu ích sau:

```text
{{#include ../listings/ch05-using-structs-to-structure-related-data/listing-05-11/output.txt:9:10}}
```

Hãy thử xem! Lần này, lời gọi macro `println!` sẽ trông như sau: `println!("rect1 is
{rect1:?}");`. Putting the specifier `:?` bên trong dấu ngoặc nhọn cho `println!` biết chúng ta muốn dùng định dạng đầu ra có tên là `Debug`. Trait `Debug` cho phép in struct theo cách hữu ích cho developer, nhờ đó chúng ta có thể xem giá trị của nó khi debug mã.

Hãy biên dịch mã sau khi thay đổi. Ôi không! Chúng ta vẫn gặp lỗi:

```text
{{#include ../listings/ch05-using-structs-to-structure-related-data/output-only-01-debug/output.txt:3}}
```

Nhưng lần này, compiler lại đưa ra một gợi ý hữu ích:

```text
{{#include ../listings/ch05-using-structs-to-structure-related-data/output-only-01-debug/output.txt:9:10}}
```

Rust _có_ chức năng in thông tin debug, nhưng chúng ta phải chủ động bật chức năng đó cho struct. Để làm vậy, hãy thêm outer attribute `#[derive(Debug)]` ngay trước định nghĩa struct, như minh họa trong Listing 5-12.

<Listing number="5-12" file-name="src/main.rs" caption="Adding the attribute to derive the `Debug` trait and printing the `Rectangle` instance using debug formatting">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-12/src/main.rs}}
```

</Listing>

Giờ đây, khi chạy chương trình, chúng ta sẽ không gặp lỗi nào và sẽ thấy đầu ra sau:

```console
{{#include ../listings/ch05-using-structs-to-structure-related-data/listing-05-12/output.txt}}
```

Tuyệt! Đầu ra không đẹp mắt lắm, nhưng nó hiển thị giá trị của tất cả các field trong instance này, chắc chắn sẽ hữu ích khi debug. Với những struct lớn hơn, đầu ra dễ đọc hơn một chút sẽ hữu ích; trong những trường hợp đó, chúng ta có thể dùng `{:#?}` thay vì `{:?}` trong chuỗi `println!`. Trong ví dụ này, dùng kiểu `{:#?}` sẽ cho ra kết quả sau:

```console
{{#include ../listings/ch05-using-structs-to-structure-related-data/output-only-02-pretty-debug/output.txt}}
```

Một cách khác để in giá trị bằng định dạng `Debug` là dùng macro [`dbg!`
][dbg]<!-- ignore -->. Macro này lấy ownership của một biểu thức (khác với `println!`, vốn nhận một reference), in ra tên tệp và số dòng nơi lời gọi macro `dbg!` xuất hiện trong mã cùng với giá trị thu được của biểu thức đó, rồi trả lại ownership của giá trị.

> Lưu ý: Gọi macro `dbg!` sẽ in ra luồng console standard error
> (`stderr`), trái với `println!`, vốn in ra luồng console standard output
> (`stdout`). Chúng ta sẽ tìm hiểu thêm về `stderr` và `stdout` trong phần
> [“Chuyển lỗi sang standard error” ở Chương
> 12][err]<!-- ignore -->.

Dưới đây là ví dụ khi chúng ta muốn xem giá trị được gán cho field `width`, cũng như giá trị của toàn bộ struct trong `rect1`:

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-05-dbg-macro/src/main.rs}}
```

Chúng ta có thể đặt `dbg!` quanh biểu thức `30 * scale`. Vì `dbg!` trả lại ownership của giá trị biểu thức, field `width` sẽ nhận cùng giá trị như khi không có lời gọi `dbg!` ở đó. Chúng ta không muốn `dbg!` lấy ownership của `rect1`, vì vậy ở lời gọi tiếp theo, chúng ta dùng reference đến `rect1`. Đầu ra của ví dụ này như sau:

```console
{{#include ../listings/ch05-using-structs-to-structure-related-data/no-listing-05-dbg-macro/output.txt}}
```

Chúng ta thấy phần đầu tiên của đầu ra đến từ dòng 10 trong _src/main.rs_, nơi chúng ta debug biểu thức `30 * scale`; giá trị thu được là `60` (định dạng `Debug` được triển khai cho số nguyên chỉ in ra giá trị của chúng). Lời gọi `dbg!` ở dòng 14 của _src/main.rs_ in ra giá trị của `&rect1`, tức struct `Rectangle`. Đầu ra này sử dụng định dạng `Debug` dễ đọc của kiểu `Rectangle`. Macro `dbg!` có thể rất hữu ích khi bạn đang tìm hiểu xem mã của mình đang thực hiện điều gì!

Ngoài trait `Debug`, Rust còn cung cấp một số trait để chúng ta sử dụng cùng với attribute `derive`, giúp bổ sung những hành vi hữu ích cho các kiểu dữ liệu tùy chỉnh. Các trait đó và hành vi của chúng được liệt kê trong [Phụ lục C][app-c]<!--
ignore -->. Trong Chương 10, chúng ta sẽ tìm hiểu cách triển khai các trait này với hành vi tùy chỉnh, cũng như cách tạo trait của riêng mình. Ngoài `derive`, còn có nhiều attribute khác; để biết thêm thông tin, hãy xem [phần “Attributes” trong Rust Reference][attributes].

Hàm `area` của chúng ta có chức năng rất cụ thể: chỉ tính diện tích hình chữ nhật. Sẽ hữu ích hơn nếu gắn hành vi này chặt chẽ hơn với struct `Rectangle` của chúng ta, vì hàm này không hoạt động với bất kỳ kiểu nào khác. Hãy xem cách tiếp tục tái cấu trúc đoạn mã này bằng cách chuyển hàm `area` thành một method `area` được định nghĩa trên kiểu `Rectangle` của chúng ta.

[the-tuple-type]: ch03-02-data-types.html#the-tuple-type
[app-c]: appendix-03-derivable-traits.md
[println]: ../std/macro.println.html
[dbg]: ../std/macro.dbg.html
[err]: ch12-06-writing-to-stderr-instead-of-stdout.html
[attributes]: ../reference/attributes.html