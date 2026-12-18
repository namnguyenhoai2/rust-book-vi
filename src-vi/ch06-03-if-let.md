## Luồng điều khiển ngắn gọn với `if let` và `let...else`

Cú pháp `if let` cho phép bạn kết hợp `if` và `let` để xử lý các giá trị khớp với một mẫu và bỏ qua những giá trị còn lại một cách ngắn gọn hơn. Hãy xem xét chương trình trong Danh sách 6-6: chương trình kiểm tra một giá trị `Option<u8>` trong biến `config_max`, nhưng chỉ muốn thực thi mã nếu giá trị đó thuộc biến thể `Some`.

<Listing number="6-6" caption="A `match` that only cares about executing code when the value is `Some`">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-06/src/main.rs:here}}
```

</Listing>

Nếu giá trị là `Some`, ta in ra giá trị trong biến thể `Some` bằng cách liên kết giá trị đó với biến `max` trong mẫu. Ta không muốn làm gì với giá trị `None`. Để thỏa mãn biểu thức `match`, ta phải thêm `_ =>
()` sau khi xử lý một biến thể duy nhất. Đây là đoạn mã khuôn mẫu khá phiền phức phải thêm vào.

Thay vào đó, ta có thể viết ngắn gọn hơn bằng cách dùng `if let`. Đoạn mã sau hoạt động giống như `match` trong Danh sách 6-6:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-12-if-let/src/main.rs:here}}
```

Cú pháp `if let` nhận một mẫu và một biểu thức, được phân tách bằng dấu bằng. Cách hoạt động của nó giống như `match`, trong đó biểu thức được truyền cho `match` và mẫu là nhánh đầu tiên của nó. Trong trường hợp này, mẫu là `Some(max)`, còn `max` liên kết với giá trị bên trong `Some`. Sau đó, ta có thể dùng `max` trong thân khối `if let`, tương tự như cách dùng `max` trong nhánh `match` tương ứng. Mã trong khối `if let` chỉ chạy khi giá trị khớp với mẫu.

Dùng `if let` giúp giảm số lần gõ, giảm thụt lề và giảm đoạn mã khuôn mẫu. Tuy nhiên, bạn sẽ mất khả năng kiểm tra đầy đủ các trường hợp mà `match` thực thi, giúp đảm bảo rằng bạn không bỏ sót trường hợp nào. Việc chọn giữa `match` và `if
let` tùy thuộc vào việc bạn đang làm trong tình huống cụ thể và liệu việc viết mã ngắn gọn hơn có xứng đáng với việc mất khả năng kiểm tra đầy đủ các trường hợp hay không.

Nói cách khác, bạn có thể xem `if let` là cú pháp rút gọn của `match`, dùng để chạy mã khi giá trị khớp với một mẫu và bỏ qua mọi giá trị khác.

Ta có thể kết hợp `else` với `if let`. Khối mã đi cùng với `else` giống như khối mã sẽ đi cùng với trường hợp `_` trong biểu thức `match` tương đương với `if let` và `else`. Hãy nhớ lại định nghĩa enum `Coin` trong Danh sách 6-4, trong đó biến thể `Quarter` cũng chứa một giá trị `UsState`. Nếu muốn đếm tất cả những đồng xu không phải đồng 25 xu mà ta thấy, đồng thời thông báo tình trạng của các đồng 25 xu, ta có thể dùng biểu thức `match` như sau:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-13-count-and-announce-match/src/main.rs:here}}
```

Hoặc ta có thể dùng biểu thức `if let` và `else` như sau:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-14-count-and-announce-if-let-else/src/main.rs:here}}
```

## Luôn đi theo “luồng thuận lợi” với `let...else`

Một mẫu thường gặp là thực hiện một số phép tính khi có giá trị, nếu không thì trả về giá trị mặc định. Tiếp tục với ví dụ về những đồng xu có giá trị `UsState`, nếu muốn nói điều gì đó hài hước tùy theo tuổi của tiểu bang được khắc trên đồng 25 xu, ta có thể thêm một phương thức vào `UsState` để kiểm tra tuổi của tiểu bang, như sau:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-07/src/main.rs:state}}
```

Sau đó, ta có thể dùng `if let` để kiểm tra kiểu của đồng xu, đồng thời khai báo một biến `state` bên trong thân điều kiện, như trong Danh sách 6-7.

<Listing number="6-7" caption="Checking whether a state existed in 1900 by using conditionals nested inside an `if let`">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-07/src/main.rs:describe}}
```

</Listing>

Cách này giải quyết được vấn đề, nhưng lại chuyển phần xử lý vào thân câu lệnh `if
let`. Nếu phần xử lý phức tạp hơn, có thể khó theo dõi chính xác mối liên hệ giữa các nhánh cấp cao nhất. Ta cũng có thể tận dụng việc các biểu thức tạo ra giá trị để lấy `state` từ `if let` hoặc trả về sớm, như trong Danh sách 6-8. (Bạn cũng có thể làm điều tương tự với `match`.)

<Listing number="6-8" caption="Using `if let` to produce a value or return early">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-08/src/main.rs:describe}}
```

</Listing>

Tuy nhiên, cách này cũng hơi khó theo dõi! Một nhánh của `if
let` tạo ra một giá trị, còn nhánh kia thì trả về hoàn toàn khỏi hàm.

Để diễn đạt mẫu thường gặp này dễ dàng hơn, Rust có `let...else`. Cú pháp `let...else` nhận một mẫu ở vế trái và một biểu thức ở vế phải, khá giống với `if let`, nhưng không có nhánh `if`, mà chỉ có nhánh `else`. Nếu mẫu khớp, giá trị từ mẫu sẽ được liên kết trong phạm vi bên ngoài. Nếu mẫu _không_ khớp, chương trình sẽ đi vào nhánh `else`, nhánh này bắt buộc phải trả về khỏi hàm.

Trong Danh sách 6-9, bạn có thể thấy phiên bản của Danh sách 6-8 khi dùng `let...else` thay cho `if let`.

<Listing number="6-9" caption="Using `let...else` to clarify the flow through the function">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-09/src/main.rs:describe}}
```

</Listing>

Hãy lưu ý rằng cách này giúp hàm đi theo “luồng thuận lợi” trong phần thân chính, mà không khiến luồng điều khiển giữa hai nhánh khác nhau đáng kể như cách làm với `if let`.

Nếu chương trình của bạn có logic quá dài dòng để diễn đạt bằng `match`, hãy nhớ rằng `if let` và `let...else` cũng là những công cụ có sẵn trong Rust.

## Tóm tắt

Ta đã tìm hiểu cách dùng enum để tạo các kiểu tùy chỉnh có thể nhận một trong một tập hợp giá trị được liệt kê. Ta cũng đã trình bày cách kiểu `Option<T>` của thư viện chuẩn giúp bạn dùng hệ thống kiểu để ngăn ngừa lỗi. Khi các giá trị enum chứa dữ liệu, bạn có thể dùng `match` hoặc `if let` để lấy và sử dụng những giá trị đó, tùy thuộc vào số trường hợp cần xử lý.

Giờ đây, các chương trình Rust của bạn có thể biểu đạt các khái niệm trong miền vấn đề bằng struct và enum. Việc tạo các kiểu tùy chỉnh để dùng trong API giúp đảm bảo an toàn kiểu: Trình biên dịch sẽ đảm bảo các hàm chỉ nhận giá trị thuộc kiểu mà mỗi hàm yêu cầu.

Để cung cấp cho người dùng một API được tổ chức tốt, dễ sử dụng và chỉ hiển thị chính xác những gì họ cần, giờ ta sẽ chuyển sang tìm hiểu module trong Rust.