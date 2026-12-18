## Hàm nâng cao và closure

Phần này khám phá một số tính năng nâng cao liên quan đến hàm và closure,
bao gồm con trỏ hàm và cách trả về closure.

### Con trỏ hàm

Chúng ta đã nói về cách truyền closure cho hàm; bạn cũng có thể truyền các hàm
thông thường cho hàm! Kỹ thuật này hữu ích khi bạn muốn truyền một hàm đã định
nghĩa thay vì định nghĩa một closure mới. Hàm được ép kiểu thành
`fn` (chữ _f_ viết thường), không nên nhầm với trait closure
`Fn`. Kiểu `fn` được gọi là _con trỏ hàm_. Truyền
hàm bằng con trỏ hàm cho phép bạn dùng hàm làm đối số cho các hàm khác.

Cú pháp chỉ định một tham số là con trỏ hàm tương tự cú pháp dùng cho closure,
như minh họa trong Listing 20-28, nơi chúng ta định nghĩa hàm
`add_one` để cộng 1 vào tham số của nó. Hàm `do_twice` nhận hai
tham số: một con trỏ hàm trỏ đến bất kỳ hàm nào nhận tham số kiểu
`i32` và trả về kiểu `i32`, cùng một giá trị kiểu `i32`. Hàm
`do_twice` gọi hàm `f` hai lần, truyền cho hàm giá trị
`arg`, rồi cộng hai kết quả của lời gọi hàm lại với nhau. Hàm
`main` gọi `do_twice` với các đối số `add_one` và
`5`.

<Listing number="20-28" file-name="src/main.rs" caption="Using the `fn` type to accept a function pointer as an argument">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-28/src/main.rs}}
```

</Listing>

Đoạn mã này in ra `The answer is: 12`. Chúng ta chỉ định rằng tham số `f` trong
`do_twice` là một `fn` nhận một tham số kiểu `i32` và trả về kiểu
`i32`. Sau đó, chúng ta có thể gọi `f` trong phần thân của
`do_twice`. Trong `main`, chúng ta có thể truyền tên hàm `add_one` làm đối số
đầu tiên cho `do_twice`.

Khác với closure, `fn` là một kiểu chứ không phải trait, vì vậy chúng ta chỉ định
`fn` trực tiếp làm kiểu của tham số thay vì khai báo tham số kiểu generic với một
trong các trait `Fn` làm trait bound.

Con trỏ hàm triển khai cả ba trait closure (`Fn`, `FnMut` và
`FnOnce`), nghĩa là bạn luôn có thể truyền con trỏ hàm làm đối số cho một
hàm yêu cầu closure. Tốt nhất là viết hàm bằng kiểu generic và một trong các trait
closure để hàm của bạn có thể nhận cả hàm lẫn closure.

Tuy vậy, có một trường hợp bạn chỉ muốn nhận `fn` chứ không nhận
closure: khi giao tiếp với mã bên ngoài không hỗ trợ closure. Hàm C có thể nhận
hàm làm đối số, nhưng C không có closure.

Để xem một ví dụ có thể dùng closure viết trực tiếp hoặc hàm có tên, hãy cùng xem
cách sử dụng phương thức `map` do trait `Iterator` trong thư viện chuẩn
cung cấp. Để dùng phương thức `map` chuyển một vector số thành vector
chuỗi, chúng ta có thể dùng closure như trong Listing 20-29.

<Listing number="20-29" caption="Using a closure with the `map` method to convert numbers to strings">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-29/src/main.rs:here}}
```

</Listing>

Hoặc chúng ta có thể đặt tên cho một hàm rồi dùng hàm đó làm đối số của
`map`, thay vì dùng closure. Listing 20-30 minh họa cách viết này.

<Listing number="20-30" caption="Using the `String::to_string` function with the `map` method to convert numbers to strings">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-30/src/main.rs:here}}
```

</Listing>

Lưu ý rằng chúng ta phải dùng cú pháp định danh đầy đủ đã đề cập trong phần
[“Trait nâng cao”][advanced-traits]<!-- ignore --> vì có nhiều hàm cùng tên
`to_string`.

Ở đây, chúng ta dùng hàm `to_string` được định nghĩa trong trait `ToString`,
mà thư viện chuẩn đã triển khai cho mọi kiểu triển khai `Display`.

Hãy nhớ lại phần [“Giá trị enum”][enum-values]<!-- ignore --> trong Chương 6:
tên của mỗi biến thể enum mà chúng ta định nghĩa cũng trở thành một hàm khởi tạo.
Chúng ta có thể dùng các hàm khởi tạo này làm con trỏ hàm triển khai các trait
closure. Điều đó có nghĩa là chúng ta có thể chỉ định các hàm khởi tạo làm đối số
cho những phương thức nhận closure, như trong Listing 20-31.

<Listing number="20-31" caption="Using an enum initializer with the `map` method to create a `Status` instance from numbers">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-31/src/main.rs:here}}
```

</Listing>

Ở đây, chúng ta tạo các thực thể `Status::Value` bằng cách dùng từng giá trị
`u32` trong phạm vi mà `map` được gọi trên, thông qua hàm khởi tạo của
`Status::Value`. Một số người thích cách viết này, còn một số người thích dùng closure hơn.
Chúng được biên dịch thành cùng một mã, vì vậy hãy dùng cách nào rõ ràng hơn với bạn.

### Trả về closure

Closure được biểu diễn bằng trait, nghĩa là bạn không thể trả về closure trực
tiếp. Trong hầu hết trường hợp muốn trả về một trait, thay vào đó bạn có thể dùng
kiểu cụ thể triển khai trait đó làm giá trị trả về của hàm. Tuy nhiên, thông
thường bạn không thể làm vậy với closure vì closure không có kiểu cụ thể có thể
dùng làm kiểu trả về; chẳng hạn, bạn không được phép dùng con trỏ hàm
`fn` làm kiểu trả về nếu closure capture bất kỳ giá trị nào từ phạm vi
của nó.

Thay vào đó, thông thường bạn sẽ dùng cú pháp `impl Trait` đã học trong
Chương 10. Bạn có thể trả về bất kỳ kiểu hàm nào bằng cách dùng `Fn`,
`FnOnce` và `FnMut`. Ví dụ, mã trong Listing 20-32 sẽ biên dịch bình
thường.

<Listing number="20-32" caption="Returning a closure from a function using the `impl Trait` syntax">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-32/src/lib.rs}}
```

</Listing>

Tuy nhiên, như đã lưu ý trong phần [“Suy luận và chú thích kiểu
closure”][closure-types]<!-- ignore --> ở Chương 13, mỗi closure cũng có kiểu
riêng biệt. Nếu cần làm việc với nhiều hàm có cùng chữ ký nhưng cách triển khai
khác nhau, bạn sẽ cần dùng đối tượng trait cho chúng. Hãy xem điều gì xảy ra nếu
bạn viết mã như trong Listing 20-33.

<Listing file-name="src/main.rs" number="20-33" caption="Creating a `Vec<T>` of closures defined by functions that return `impl Fn` types">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-33/src/main.rs}}
```

</Listing>

Ở đây, chúng ta có hai hàm, `returns_closure` và `returns_initialized_closure`,
cả hai đều trả về `impl Fn(i32) -> i32`. Lưu ý rằng các closure mà chúng trả về khác
nhau, dù chúng triển khai cùng một kiểu. Nếu thử biên dịch đoạn mã này, Rust sẽ
cho biết rằng cách làm đó không hiệu quả:

```text
{{#include ../listings/ch20-advanced-features/listing-20-33/output.txt}}
```

Thông báo lỗi cho biết mỗi khi trả về một `impl Trait`, Rust sẽ tạo ra một
_kiểu mờ_ (opaque type) duy nhất. Đây là kiểu mà chúng ta không thể xem chi tiết
những gì Rust tạo ra cho mình, cũng không thể đoán kiểu Rust sẽ tạo ra để tự viết
kiểu đó. Vì vậy, dù các hàm này trả về closure triển khai cùng một trait là
`Fn(i32) -> i32`, các kiểu mờ Rust tạo ra cho mỗi hàm vẫn khác nhau. (Điều này
tương tự cách Rust tạo ra các kiểu cụ thể khác nhau cho những khối async riêng
biệt, ngay cả khi chúng có cùng kiểu đầu ra, như đã thấy trong phần
[“Kiểu `Pin` và trait `Unpin`”][future-types]<!-- ignore --> ở
Chương 17.) Chúng ta đã thấy cách giải quyết vấn đề này vài lần: dùng đối tượng
trait như trong Listing 20-34.

<Listing number="20-34" caption="Creating a `Vec<T>` of closures defined by functions that return `Box<dyn Fn>` so that they have the same type">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-34/src/main.rs:here}}
```

</Listing>

Đoạn mã này sẽ biên dịch bình thường. Để tìm hiểu thêm về đối tượng trait, hãy
tham khảo phần [“Dùng đối tượng trait để trừu tượng hóa hành vi
chung”][trait-objects]<!-- ignore --> ở Chương 18.

Tiếp theo, hãy cùng tìm hiểu về macro!

[advanced-traits]: ch20-02-advanced-traits.html#advanced-traits
[enum-values]: ch06-01-defining-an-enum.html#enum-values
[closure-types]: ch13-01-closures.html#closure-type-inference-and-annotation
[future-types]: ch17-03-more-futures.html
[trait-objects]: ch18-02-trait-objects.html