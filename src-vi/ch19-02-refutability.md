## Tính có thể bác bỏ: Liệu một mẫu có thể không khớp hay không

Mẫu có hai dạng: có thể bác bỏ và không thể bác bỏ. Mẫu khớp với mọi giá trị có thể được truyền vào là mẫu _không thể bác bỏ_. Ví dụ là `x` trong câu lệnh `let x = 5;`, vì `x` khớp với mọi thứ nên không thể không khớp. Mẫu có thể không khớp với một số giá trị có thể có là mẫu _có thể bác bỏ_. Ví dụ là `Some(x)` trong biểu thức `if let Some(x) =
a_value` because if the value in the `a_value` variable is `None` thay vì
`Some`, mẫu `Some(x)` sẽ không khớp.

Tham số hàm, câu lệnh `let` và vòng lặp `for` chỉ chấp nhận mẫu không thể bác bỏ vì chương trình không thể làm gì có ý nghĩa khi các giá trị không khớp. Các biểu thức `if let` và `while let`, cùng câu lệnh `let...else`, chấp nhận cả mẫu có thể bác bỏ lẫn mẫu không thể bác bỏ, nhưng compiler cảnh báo khi dùng mẫu không thể bác bỏ vì theo định nghĩa, chúng được dùng để xử lý trường hợp có thể thất bại: Chức năng của một biểu thức điều kiện nằm ở khả năng thực hiện những việc khác nhau tùy theo việc thành công hay thất bại.

Nói chung, bạn không cần quá bận tâm đến sự khác nhau giữa mẫu có thể bác bỏ và mẫu không thể bác bỏ; tuy nhiên, bạn cần nắm khái niệm tính có thể bác bỏ để biết cách xử lý khi gặp khái niệm này trong thông báo lỗi. Trong những trường hợp đó, tùy vào hành vi mong muốn của mã, bạn sẽ cần thay đổi mẫu hoặc cấu trúc đang dùng mẫu đó.

Hãy xem ví dụ về điều xảy ra khi ta dùng mẫu có thể bác bỏ ở nơi Rust yêu cầu mẫu không thể bác bỏ, và ngược lại. Listing 19-8 cho thấy câu lệnh `let`, nhưng với mẫu, ta chỉ định `Some(x)`, một mẫu có thể bác bỏ. Như bạn có thể đoán, mã này sẽ không biên dịch được.

<Listing number="19-8" caption="Attempting to use a refutable pattern with `let`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-08/src/main.rs:here}}
```

</Listing>

Nếu `some_option_value` là một giá trị `None`, nó sẽ không khớp với mẫu
`Some(x)`, nghĩa là mẫu này có thể bị bác bỏ. Tuy nhiên, câu lệnh `let` chỉ có thể chấp nhận mẫu không thể bác bỏ, vì mã không thể làm gì hợp lệ với giá trị `None`. Khi biên dịch, Rust sẽ báo lỗi vì ta đã thử dùng mẫu có thể bác bỏ ở nơi cần mẫu không thể bác bỏ:

```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-08/output.txt}}
```

Vì ta không (và cũng không thể!) dùng mẫu `Some(x)` để xử lý mọi giá trị hợp lệ, Rust báo lỗi biên dịch là đúng.

Nếu dùng mẫu có thể bác bỏ ở nơi cần mẫu không thể bác bỏ, ta có thể sửa bằng cách thay đổi đoạn mã sử dụng mẫu đó: Thay vì dùng `let`, ta có thể dùng `let...else`. Khi đó, nếu mẫu không khớp, mã trong dấu ngoặc nhọn sẽ xử lý giá trị đó. Listing 19-9 cho thấy cách sửa mã trong Listing 19-8.

<Listing number="19-9" caption="Using `let...else` and a block with refutable patterns instead of `let`">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-09/src/main.rs:here}}
```

</Listing>

Ta đã cung cấp một lối thoát cho mã! Mã này hoàn toàn hợp lệ, dù điều đó có nghĩa là ta không thể dùng mẫu không thể bác bỏ mà không nhận cảnh báo. Nếu truyền cho `let...else` một mẫu luôn khớp, chẳng hạn như `x`, như trong Listing 19-10, compiler sẽ đưa ra cảnh báo.

<Listing number="19-10" caption="Attempting to use an irrefutable pattern with `let...else`">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-10/src/main.rs:here}}
```

</Listing>

Rust báo rằng dùng `let...else` với mẫu không thể bác bỏ là vô nghĩa vì `else` sẽ không bao giờ được thực thi:

```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-10/output.txt}}
```

Vì lý do này, các nhánh match phải dùng mẫu có thể bác bỏ, ngoại trừ nhánh cuối cùng, nhánh này nên khớp với mọi giá trị còn lại bằng mẫu không thể bác bỏ. Rust cho phép ta dùng mẫu không thể bác bỏ trong `match` chỉ có một nhánh, nhưng cú pháp này không hữu ích lắm và có thể được thay bằng một câu lệnh `let` đơn giản hơn.

Giờ bạn đã biết nên dùng mẫu ở đâu và sự khác nhau giữa mẫu có thể bác bỏ với mẫu không thể bác bỏ, hãy tìm hiểu toàn bộ cú pháp có thể dùng để tạo mẫu.