## Lỗi có thể khôi phục với `Result`

Hầu hết lỗi không nghiêm trọng đến mức cần dừng hẳn chương trình.
Đôi khi, khi một hàm thất bại, nguyên nhân là điều bạn có thể dễ dàng hiểu
và xử lý. Ví dụ, nếu bạn thử mở một tệp nhưng thao tác đó thất bại
vì tệp không tồn tại, bạn có thể muốn tạo tệp thay vì
kết thúc tiến trình.

Hãy nhớ lại phần [“Xử lý khả năng thất bại với `Result`”][handle_failure]<!--
ignore --> ở Chương 2: enum `Result` được định nghĩa với hai
biến thể là `Ok` và `Err`, như sau:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`T` và `E` là các tham số kiểu tổng quát: Chúng ta sẽ thảo luận về generic chi tiết hơn trong
Chương 10. Điều bạn cần biết lúc này là `T` biểu thị
kiểu của giá trị sẽ được trả về trong trường hợp thành công, bên trong biến thể
`Ok`, còn `E` biểu thị kiểu của lỗi sẽ được trả về trong
trường hợp thất bại, bên trong biến thể `Err`. Vì `Result` có các tham số kiểu
tổng quát này, ta có thể dùng kiểu `Result` và các hàm được định nghĩa trên kiểu đó trong
nhiều tình huống khác nhau, khi giá trị thành công và giá trị lỗi mà ta muốn
trả về có thể khác nhau.

Ta gọi một hàm trả về giá trị `Result` vì hàm đó có thể
thất bại. Trong Listing 9-3, ta thử mở một tệp.

<Listing number="9-3" file-name="src/main.rs" caption="Opening a file">

```rust
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-03/src/main.rs}}
```

</Listing>

Kiểu trả về của `File::open` là `Result<T, E>`. Tham số tổng quát `T`
được phần triển khai của `File::open` thay bằng kiểu của giá trị thành công,
`std::fs::File`, tức là một file handle. Kiểu của `E` dùng trong
giá trị lỗi là `std::io::Error`. Kiểu trả về này có nghĩa là lời gọi
`File::open` có thể thành công và trả về một file handle để ta có thể đọc hoặc
ghi. Lời gọi hàm cũng có thể thất bại: Chẳng hạn, tệp có thể không tồn tại hoặc
ta có thể không có quyền truy cập tệp. Hàm `File::open`
cần có cách cho ta biết liệu nó thành công hay thất bại, đồng thời cung cấp
cho ta file handle hoặc thông tin lỗi. Enum `Result` chính là thứ truyền tải
thông tin này.

Nếu `File::open` thành công, giá trị trong biến
`greeting_file_result` sẽ là một thể hiện của `Ok` chứa file handle.
Nếu thất bại, giá trị trong `greeting_file_result` sẽ là một
thể hiện của `Err` chứa thêm thông tin về loại lỗi đã xảy ra.

Ta cần bổ sung vào mã trong Listing 9-3 để thực hiện các hành động khác nhau tùy
theo giá trị mà `File::open` trả về. Listing 9-4 trình bày một cách xử lý
`Result` bằng công cụ cơ bản là biểu thức `match` mà ta đã thảo luận trong
Chương 6.

<Listing number="9-4" file-name="src/main.rs" caption="Using a `match` expression to handle the `Result` variants that might be returned">

```rust,should_panic
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-04/src/main.rs}}
```

</Listing>

Lưu ý rằng, giống như enum `Option`, enum `Result` cùng các biến thể của nó đã
được đưa vào phạm vi nhờ prelude, nên ta không cần ghi `Result::`
trước các biến thể `Ok` và `Err` trong các nhánh `match`.

Khi kết quả là `Ok`, mã này sẽ lấy giá trị `file` bên trong
biến thể `Ok`, rồi gán giá trị file handle đó cho biến
`greeting_file`. Sau biểu thức `match`, ta có thể dùng file handle để đọc hoặc
ghi.

Nhánh còn lại của `match` xử lý trường hợp ta nhận được giá trị `Err` từ
`File::open`. Trong ví dụ này, ta chọn gọi macro `panic!`. Nếu không có tệp tên
_hello.txt_ trong thư mục hiện tại và ta chạy đoạn mã này, ta sẽ thấy đầu ra sau
từ macro `panic!`:

```console
{{#include ../listings/ch09-error-handling/listing-09-04/output.txt}}
```

Như thường lệ, đầu ra này cho ta biết chính xác lỗi đã xảy ra.

### So khớp các lỗi khác nhau

Mã trong Listing 9-4 sẽ `panic!` bất kể lý do khiến `File::open` thất bại.
Tuy nhiên, ta muốn thực hiện các hành động khác nhau tùy theo nguyên nhân thất bại. Nếu
`File::open` thất bại vì tệp không tồn tại, ta muốn tạo tệp
và trả về handle của tệp mới. Nếu `File::open` thất bại vì lý do khác—
chẳng hạn, vì ta không có quyền mở tệp—ta vẫn muốn mã
`panic!` theo cách như trong Listing 9-4. Để làm vậy, ta
thêm một biểu thức `match` lồng bên trong, như minh họa trong Listing 9-5.

<Listing number="9-5" file-name="src/main.rs" caption="Handling different kinds of errors in different ways">

<!-- ignore this test because otherwise it creates hello.txt which causes other
tests to fail lol -->

```rust,ignore
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-05/src/main.rs}}
```

</Listing>

Kiểu của giá trị mà `File::open` trả về bên trong biến thể `Err` là
`io::Error`, một struct do thư viện chuẩn cung cấp. Struct này
có phương thức `kind`, mà ta có thể gọi để lấy một giá trị `io::ErrorKind`. Enum
`io::ErrorKind` do thư viện chuẩn cung cấp và có các biến thể
đại diện cho những loại lỗi khác nhau có thể phát sinh từ thao tác `io`.
Biến thể ta muốn dùng là `ErrorKind::NotFound`, cho biết
tệp ta đang cố mở chưa tồn tại. Vì vậy, ta so khớp trên
`greeting_file_result`, đồng thời so khớp lồng bên trong trên `error.kind()`.

Điều kiện ta muốn kiểm tra trong biểu thức so khớp lồng bên trong là liệu giá trị do
`error.kind()` trả về có phải là biến thể `NotFound` của enum `ErrorKind` hay không. Nếu đúng,
ta thử tạo tệp bằng `File::create`. Tuy nhiên, vì `File::create`
cũng có thể thất bại, ta cần thêm một nhánh nữa trong biểu thức `match` lồng bên trong. Khi
không thể tạo tệp, một thông báo lỗi khác sẽ được in ra. Nhánh thứ hai của
biểu thức `match` bên ngoài vẫn giữ nguyên, nên chương trình sẽ panic với mọi lỗi khác
ngoài lỗi tệp không tồn tại.

> #### Các lựa chọn thay thế cho việc dùng `match` với `Result<T, E>`
>
> Có khá nhiều `match`! Biểu thức `match` rất hữu ích nhưng cũng khá
> cơ bản. Trong Chương 13, bạn sẽ tìm hiểu về closure, được dùng
> cùng nhiều phương thức định nghĩa trên `Result<T, E>`. Những phương thức này có thể ngắn gọn hơn
> so với việc dùng `match` khi xử lý các giá trị `Result<T, E>` trong mã của bạn.
>
> Ví dụ, đây là một cách khác để viết logic tương tự như trong Listing
> 9-5, lần này dùng closure và phương thức `unwrap_or_else`:
>
> <!-- CAN'T EXTRACT SEE https://github.com/rust-lang/mdBook/issues/1127 -->
>
> ```rust,ignore
> use std::fs::File;
> use std::io::ErrorKind;
>
> fn main() {
>     let greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
>         if error.kind() == ErrorKind::NotFound {
>             File::create("hello.txt").unwrap_or_else(|error| {
>                 panic!("Problem creating the file: {error:?}");
>             })
>         } else {
>             panic!("Problem opening the file: {error:?}");
>         }
>     });
> }
> ```
>
> Mặc dù mã này có hành vi giống với Listing 9-5, nhưng không chứa biểu thức
> `match` nào và dễ đọc hơn. Hãy quay lại ví dụ này sau khi đọc
> Chương 13, rồi tra cứu phương thức `unwrap_or_else` trong tài liệu thư viện chuẩn.
> Nhiều phương thức khác cũng có thể giúp mã gọn hơn, thay cho các biểu thức
> `match` lồng nhau phức tạp khi bạn xử lý lỗi.

<!-- Old headings. Do not remove or links may break. -->

<a id="shortcuts-for-panic-on-error-unwrap-and-expect"></a>

#### Cách viết tắt để panic khi có lỗi

Dùng `match` cũng đủ hiệu quả, nhưng có thể hơi dài dòng và không phải lúc nào
cũng thể hiện rõ ý định. Kiểu `Result<T, E>` có nhiều phương thức trợ giúp
được định nghĩa để thực hiện các tác vụ cụ thể hơn. Phương thức `unwrap` là
phương thức viết tắt được triển khai giống như biểu thức `match` mà ta đã viết trong
Listing 9-4. Nếu giá trị `Result` là biến thể `Ok`, `unwrap` sẽ trả về
giá trị bên trong `Ok`. Nếu `Result` là biến thể `Err`, `unwrap` sẽ
gọi macro `panic!` thay cho ta. Sau đây là ví dụ về cách dùng `unwrap`:

<Listing file-name="src/main.rs">

```rust,should_panic
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-04-unwrap/src/main.rs}}
```

</Listing>

Nếu chạy mã này mà không có tệp _hello.txt_, ta sẽ thấy thông báo lỗi từ lời gọi
`panic!` mà phương thức `unwrap` thực hiện:

<!-- manual-regeneration
cd listings/ch09-error-handling/no-listing-04-unwrap
cargo run
copy and paste relevant text
-->

```text
thread 'main' panicked at src/main.rs:4:49:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Tương tự, phương thức `expect` cũng cho phép ta chọn thông báo lỗi `panic!`.
Dùng `expect` thay cho `unwrap` và cung cấp thông báo lỗi phù hợp có thể thể hiện
ý định của bạn, đồng thời giúp tìm ra nguyên nhân panic dễ dàng hơn. Cú pháp của
`expect` như sau:

<Listing file-name="src/main.rs">

```rust,should_panic
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-05-expect/src/main.rs}}
```

</Listing>

Ta dùng `expect` giống như `unwrap`: để trả về file handle hoặc gọi
macro `panic!`. Thông báo lỗi mà `expect` dùng khi gọi `panic!`
sẽ là tham số ta truyền cho `expect`, thay vì thông báo `panic!` mặc định
mà `unwrap` sử dụng. Cách viết như sau:

<!-- manual-regeneration
cd listings/ch09-error-handling/no-listing-05-expect
cargo run
copy and paste relevant text
-->

```text
thread 'main' panicked at src/main.rs:5:10:
hello.txt should be included in this project: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Trong mã nguồn dùng cho môi trường production, hầu hết Rustacean chọn `expect` thay vì
`unwrap` và cung cấp thêm ngữ cảnh về lý do họ kỳ vọng thao tác này luôn
thành công. Nhờ vậy, nếu giả định của bạn bị chứng minh là sai, bạn sẽ có thêm
thông tin để dùng khi gỡ lỗi.

### Lan truyền lỗi

Khi phần triển khai của một hàm gọi đến thứ có thể thất bại, thay vì tự xử lý lỗi
ngay trong hàm, bạn có thể trả lỗi về cho mã gọi hàm để mã đó quyết định phải làm
gì. Cách này được gọi là _lan truyền_ lỗi và giúp mã gọi hàm có nhiều quyền kiểm
soát hơn. Mã gọi hàm có thể có thêm thông tin hoặc logic để quyết định cách xử lý
lỗi, nhiều hơn những gì bạn có trong ngữ cảnh của mã mình.

Ví dụ, Listing 9-6 minh họa một hàm đọc tên người dùng từ tệp. Nếu tệp không tồn tại
hoặc không thể đọc được, hàm này sẽ trả các lỗi đó về cho mã đã gọi hàm.

<Listing number="9-6" file-name="src/main.rs" caption="A function that returns errors to the calling code using `match`">

<!-- Deliberately not using rustdoc_include here; the `main` function in the
file panics. We do want to include it for reader experimentation purposes, but
don't want to include it for rustdoc testing purposes. -->

```rust
{{#include ../listings/ch09-error-handling/listing-09-06/src/main.rs:here}}
```

</Listing>

Có thể viết hàm này ngắn hơn nhiều, nhưng trước tiên chúng ta sẽ tự viết phần lớn
mã để tìm hiểu cách xử lý lỗi; đến cuối, chúng ta sẽ giới thiệu cách viết ngắn hơn.
Trước hết, hãy xem kiểu trả về của hàm: `Result<String, io::Error>`. Điều này có nghĩa là hàm trả về một
giá trị kiểu `Result<T, E>`, trong đó tham số generic `T` được thay bằng
kiểu cụ thể `String` và kiểu generic `E` được thay bằng
kiểu cụ thể `io::Error`.

Nếu hàm này thành công mà không gặp vấn đề gì, mã gọi hàm sẽ nhận được một giá trị
`Ok` chứa một `String`—chính là `username` mà
hàm này đã đọc từ tệp. Nếu hàm gặp vấn đề, mã gọi hàm sẽ nhận được một giá trị
`Err` chứa một thể hiện của `io::Error`
có thêm thông tin về các vấn đề đã xảy ra. Chúng ta chọn
`io::Error` làm kiểu trả về của hàm này vì đó là kiểu của giá trị lỗi
được trả về từ cả hai thao tác có thể thất bại mà chúng ta gọi trong phần thân hàm:
hàm `File::open` và phương thức
`read_to_string`.

Phần thân hàm bắt đầu bằng cách gọi hàm `File::open`. Sau đó, chúng ta
xử lý giá trị `Result` bằng một `match` tương tự như
`match` trong Listing 9-4.
Nếu `File::open` thành công, file handle trong biến pattern `file`
sẽ trở thành giá trị của biến mutable `username_file` và hàm tiếp tục chạy. Trong trường hợp
`Err`, thay vì gọi `panic!`, chúng ta dùng từ khóa
`return` để thoát khỏi toàn bộ hàm ngay lập tức và chuyển giá trị lỗi
từ `File::open`, hiện nằm trong biến pattern `e`, về cho mã gọi hàm
làm giá trị lỗi của hàm này.

Vì vậy, nếu có file handle trong `username_file`, hàm sẽ tạo một
`String` mới trong biến `username` rồi gọi phương thức
`read_to_string` trên file handle trong `username_file` để đọc nội dung tệp vào
`username`. Phương thức `read_to_string` cũng trả về một `Result` vì nó
có thể thất bại, ngay cả khi `File::open` đã thành công. Vì vậy, chúng ta cần thêm một
`match` để xử lý giá trị `Result`: Nếu `read_to_string` thành công,
hàm của chúng ta cũng thành công, và chúng ta trả về tên người dùng đọc từ tệp, hiện nằm trong
`username`, được bọc trong một `Ok`. Nếu `read_to_string` thất bại,
chúng ta trả về giá trị lỗi theo cách tương tự như khi trả về giá trị lỗi trong
`match` dùng để xử lý giá trị trả về của
`File::open`. Tuy nhiên, chúng ta không cần ghi rõ
`return`, vì đây là biểu thức cuối cùng trong hàm.

Sau đó, mã gọi đoạn mã này sẽ xử lý việc nhận một giá trị `Ok`
chứa tên người dùng hoặc một giá trị `Err` chứa một
`io::Error`. Mã gọi hàm sẽ quyết định phải làm gì với các giá trị đó. Nếu mã gọi
hàm nhận được một giá trị `Err`, chẳng hạn, nó có thể gọi
`panic!` để làm chương trình bị crash, dùng tên người dùng mặc định hoặc tra cứu
tên người dùng ở nơi khác thay vì trong tệp. Chúng ta không có đủ thông tin về mục đích
thực sự của mã gọi hàm, vì vậy sẽ lan truyền toàn bộ thông tin về thành công hoặc lỗi lên
phía trên để mã đó xử lý cho phù hợp.

Cách lan truyền lỗi này phổ biến đến mức Rust cung cấp toán tử dấu hỏi
`?` để đơn giản hóa việc này.

<!-- Old headings. Do not remove or links may break. -->

<a id="a-shortcut-for-propagating-errors-the--operator"></a>

#### Toán tử `?` dạng rút gọn

Listing 9-7 minh họa cách triển khai `read_username_from_file` có cùng chức năng như
Listing 9-6, nhưng cách triển khai này dùng toán tử `?`.

<Listing number="9-7" file-name="src/main.rs" caption="A function that returns errors to the calling code using the `?` operator">

<!-- Deliberately not using rustdoc_include here; the `main` function in the
file panics. We do want to include it for reader experimentation purposes, but
don't want to include it for rustdoc testing purposes. -->

```rust
{{#include ../listings/ch09-error-handling/listing-09-07/src/main.rs:here}}
```

</Listing>

`?` đặt sau một giá trị `Result` được định nghĩa để hoạt động gần như
giống các biểu thức `match` mà chúng ta đã định nghĩa để xử lý các giá trị
`Result` trong Listing 9-6. Nếu giá trị của `Result` là
`Ok`, giá trị bên trong `Ok` sẽ được trả về từ biểu thức này và
chương trình sẽ tiếp tục chạy. Nếu giá trị là `Err`, `Err` sẽ được
trả về từ toàn bộ hàm như thể chúng ta đã dùng từ khóa `return`, nhờ đó giá trị
lỗi được lan truyền về cho mã gọi hàm.

Có một điểm khác biệt giữa cách biểu thức `match` trong Listing 9-6 hoạt động
và cách toán tử `?` hoạt động: Các giá trị lỗi được áp dụng toán tử
`?` sẽ đi qua hàm `from`, được định nghĩa trong trait
`From` của thư viện chuẩn. Hàm này được dùng để chuyển đổi giá trị từ kiểu này
sang kiểu khác. Khi toán tử `?` gọi hàm `from`, kiểu lỗi nhận được
sẽ được chuyển thành kiểu lỗi được định nghĩa trong kiểu trả về của hàm hiện tại. Điều này hữu ích
khi một hàm trả về một kiểu lỗi để biểu thị mọi trường hợp hàm có thể thất bại, ngay cả khi các
phần khác nhau có thể thất bại vì nhiều lý do khác nhau.

Ví dụ, chúng ta có thể sửa hàm `read_username_from_file` trong Listing
9-7 để trả về một kiểu lỗi tùy chỉnh có tên là `OurError` do chúng ta định nghĩa. Nếu chúng ta
cũng định nghĩa `impl From<io::Error> for OurError` để tạo một thể hiện của
`OurError` từ một `io::Error`, thì các lần gọi toán tử
`?` trong phần thân của `read_username_from_file` sẽ gọi
`from` và chuyển đổi các kiểu lỗi mà không cần thêm mã nào vào hàm.

Trong ngữ cảnh của Listing 9-7, `?` ở cuối lời gọi
`File::open` sẽ trả giá trị bên trong một `Ok` về cho biến
`username_file`. Nếu xảy ra lỗi, toán tử `?` sẽ thoát khỏi toàn bộ hàm ngay
lập tức và chuyển mọi giá trị `Err` về cho mã gọi hàm. Điều tương tự cũng áp dụng
cho `?` ở cuối lời gọi `read_to_string`.

Toán tử `?` loại bỏ nhiều mã rườm rà và giúp phần triển khai hàm này đơn giản hơn.
Chúng ta thậm chí có thể rút gọn đoạn mã này hơn nữa bằng cách nối các lời gọi phương thức ngay sau
`?`, như minh họa trong Listing 9-8.

<Listing number="9-8" file-name="src/main.rs" caption="Chaining method calls after the `?` operator">

<!-- Deliberately not using rustdoc_include here; the `main` function in the
file panics. We do want to include it for reader experimentation purposes, but
don't want to include it for rustdoc testing purposes. -->

```rust
{{#include ../listings/ch09-error-handling/listing-09-08/src/main.rs:here}}
```

</Listing>

Chúng ta đã chuyển phần tạo `String` mới trong `username` lên đầu
hàm; phần này không thay đổi. Thay vì tạo biến `username_file`, chúng ta nối lời gọi
`read_to_string` trực tiếp vào kết quả của `File::open("hello.txt")?`. Cuối lời gọi
`read_to_string`, chúng ta vẫn có một `?`, và chúng ta vẫn trả về một
giá trị `Ok` chứa `username` khi cả `File::open` và
`read_to_string` đều thành công, thay vì trả về lỗi. Chức năng vẫn giống như trong
Listing 9-6 và Listing 9-7; đây chỉ là một cách viết khác gọn gàng hơn.

Listing 9-9 minh họa cách rút gọn hơn nữa bằng cách dùng `fs::read_to_string`.

<Listing number="9-9" file-name="src/main.rs" caption="Using `fs::read_to_string` instead of opening and then reading the file">

<!-- Deliberately not using rustdoc_include here; the `main` function in the
file panics. We do want to include it for reader experimentation purposes, but
don't want to include it for rustdoc testing purposes. -->

```rust
{{#include ../listings/ch09-error-handling/listing-09-09/src/main.rs:here}}
```

</Listing>

Đọc một tệp vào chuỗi là thao tác khá phổ biến, vì vậy thư viện chuẩn cung cấp hàm tiện lợi `fs::read_to_string` để mở tệp, tạo một `String` mới, đọc nội dung tệp, đưa nội dung vào `String` đó rồi trả về. Tất nhiên, dùng `fs::read_to_string` không cho chúng ta cơ hội giải thích toàn bộ cách xử lý lỗi, vì vậy ban đầu chúng ta đã thực hiện theo cách dài hơn.

<!-- Old headings. Do not remove or links may break. -->

<a id="where-the--operator-can-be-used"></a>

#### Nên dùng toán tử `?` ở đâu

Toán tử `?` chỉ có thể được dùng trong các hàm có kiểu trả về tương thích
với giá trị mà `?` được dùng trên đó. Đó là vì toán tử `?` được định nghĩa
để trả về sớm một giá trị từ hàm, tương tự như biểu thức `match` mà chúng ta đã định nghĩa trong Liệt kê 9-6. Trong Liệt kê 9-6, `match` dùng một giá trị `Result`, còn nhánh trả về sớm trả về một
giá trị `Err(e)`. Kiểu trả về của hàm phải là `Result` để
tương thích với `return` này.

Trong Liệt kê 9-10, hãy xem lỗi chúng ta sẽ nhận được nếu dùng toán tử `?`
trong một hàm `main` có kiểu trả về không tương thích với kiểu của
giá trị mà chúng ta dùng `?` trên đó.

<Listing number="9-10" file-name="src/main.rs" caption="Attempting to use the `?` in the `main` function that returns `()` won’t compile.">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-10/src/main.rs}}
```

</Listing>

Đoạn mã này mở một tệp, thao tác có thể thất bại. Toán tử `?` áp dụng lên giá trị `Result`
do `File::open` trả về, nhưng hàm `main` này có kiểu trả về là
`()`, chứ không phải `Result`. Khi biên dịch đoạn mã này, chúng ta nhận được thông báo lỗi sau:

```console
{{#include ../listings/ch09-error-handling/listing-09-10/output.txt}}
```

Lỗi này cho biết chúng ta chỉ được phép dùng toán tử `?` trong một
hàm trả về `Result`, `Option` hoặc một kiểu khác triển khai
`FromResidual`.

Để khắc phục lỗi, bạn có hai lựa chọn. Lựa chọn thứ nhất là đổi kiểu trả về
của hàm thành kiểu tương thích với giá trị mà bạn dùng toán tử `?` trên đó, miễn là không có ràng buộc nào ngăn cản việc này. Lựa chọn còn lại là
dùng `match` hoặc một trong các phương thức `Result<T, E>` để xử lý `Result<T, E>`
theo cách phù hợp.

Thông báo lỗi cũng đề cập rằng có thể dùng `?` với các giá trị `Option<T>`. Cũng như khi dùng `?` trên `Result`, bạn chỉ có thể dùng `?` trên `Option` trong một
hàm trả về `Option`. Hành vi của toán tử `?` khi được gọi
trên một `Option<T>` tương tự như khi được gọi trên một `Result<T, E>`:
Nếu giá trị là `None`, `None` sẽ được trả về sớm từ hàm tại
thời điểm đó. Nếu giá trị là `Some`, giá trị bên trong `Some` là
kết quả của biểu thức và hàm tiếp tục chạy. Liệt kê 9-11 có ví dụ về một hàm tìm ký tự cuối cùng của dòng đầu tiên trong văn bản được cung cấp.

<Listing number="9-11" caption="Using the `?` operator on an `Option<T>` value">

```rust
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-11/src/main.rs:here}}
```

</Listing>

Hàm này trả về `Option<char>` vì có thể có một ký tự ở đó, nhưng cũng có thể không. Đoạn mã này nhận đối số string slice `text` và gọi phương thức `lines` trên nó. Phương thức này trả về một iterator lặp qua các dòng trong chuỗi. Vì hàm này muốn kiểm tra dòng đầu tiên, nó gọi `next` trên iterator để lấy giá trị đầu tiên. Nếu `text` là chuỗi rỗng, lời gọi `next` này sẽ trả về `None`; khi đó chúng ta dùng `?` để dừng và trả về `None` từ
`last_char_of_first_line`. Nếu `text` không phải chuỗi rỗng, `next` sẽ
trả về một giá trị `Some` chứa string slice của dòng đầu tiên trong `text`.

`?` trích xuất string slice, và chúng ta có thể gọi `chars` trên string slice đó
để lấy một iterator gồm các ký tự. Chúng ta quan tâm đến ký tự cuối cùng trong
dòng đầu tiên này, nên gọi `last` để trả về phần tử cuối cùng trong iterator.
Đây là một `Option` vì dòng đầu tiên có thể là chuỗi rỗng;
chẳng hạn, nếu `text` bắt đầu bằng một dòng trống nhưng có ký tự ở
các dòng khác, như trong `"\nhi"`. Tuy nhiên, nếu dòng đầu tiên có ký tự cuối cùng,
ký tự đó sẽ được trả về trong biến thể `Some`. Toán tử `?` ở giữa
giúp chúng ta diễn đạt logic này một cách ngắn gọn, cho phép triển khai hàm
trên chỉ trong một dòng. Nếu không thể dùng toán tử `?` trên `Option`, chúng ta sẽ
phải triển khai logic này bằng cách gọi thêm phương thức hoặc dùng biểu thức `match`.

Lưu ý rằng bạn có thể dùng toán tử `?` trên một `Result` trong hàm trả về
`Result`, và có thể dùng toán tử `?` trên một `Option` trong hàm
trả về `Option`, nhưng không thể kết hợp lẫn hai cách. Toán tử `?` sẽ không
tự động chuyển đổi một `Result` thành `Option` hoặc ngược lại; trong những trường hợp đó,
bạn có thể dùng các phương thức như phương thức `ok` trên `Result` hoặc phương thức `ok_or` trên
`Option` để chuyển đổi một cách tường minh.

Cho đến nay, tất cả các hàm `main` mà chúng ta đã dùng đều trả về `()`. Hàm `main` đặc biệt vì đây là điểm vào và điểm thoát của một chương trình thực thi,
đồng thời có những hạn chế về kiểu trả về để chương trình hoạt động như mong đợi.

May mắn thay, `main` cũng có thể trả về một `Result<(), E>`. Liệt kê 9-12 có đoạn mã
từ Liệt kê 9-10, nhưng chúng ta đã đổi kiểu trả về của `main` thành
`Result<(), Box<dyn Error>>` và thêm giá trị trả về `Ok(())` vào cuối. Đoạn
mã này giờ sẽ biên dịch được.

<Listing number="9-12" file-name="src/main.rs" caption="Changing `main` to return `Result<(), E>` allows the use of the `?` operator on `Result` values.">

```rust,ignore
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-12/src/main.rs}}
```

</Listing>

Kiểu `Box<dyn Error>` là một trait object; chúng ta sẽ thảo luận về nó trong [“Dùng
Trait Object để trừu tượng hóa hành vi dùng chung”][trait-objects]<!-- ignore -->
ở Chương 18. Hiện tại, bạn có thể hiểu `Box<dyn Error>` là “bất kỳ loại
lỗi nào”. Dùng `?` trên một giá trị `Result` trong hàm `main` có kiểu lỗi
`Box<dyn Error>` là hợp lệ vì kiểu này cho phép trả về sớm bất kỳ giá trị `Err` nào.
Mặc dù phần thân của hàm `main` này chỉ có thể trả về
các lỗi thuộc kiểu `std::io::Error`, việc chỉ định `Box<dyn Error>` giúp chữ ký hàm
vẫn hợp lệ ngay cả khi sau này có thêm đoạn mã trả về các lỗi khác vào phần thân của `main`.

Khi hàm `main` trả về một `Result<(), E>`, chương trình thực thi sẽ thoát với
giá trị `0` nếu `main` trả về `Ok(())`, và sẽ thoát với giá trị khác không nếu
`main` trả về một giá trị `Err`. Các chương trình thực thi viết bằng C trả về số nguyên khi thoát: Chương trình thoát thành công trả về số nguyên `0`, còn chương trình gặp lỗi trả về một số nguyên khác `0`. Rust cũng trả về số nguyên từ các chương trình thực thi để tương thích với quy ước này.

Hàm `main` có thể trả về bất kỳ kiểu nào triển khai [trait
`std::process::Termination`][termination]<!-- ignore -->, trong đó có một hàm `report` trả về một giá trị `ExitCode`. Hãy tham khảo tài liệu thư viện chuẩn để biết thêm thông tin về cách triển khai trait `Termination` cho
các kiểu của riêng bạn.

Giờ đây, sau khi đã thảo luận chi tiết về việc gọi `panic!` hoặc trả về `Result`,
hãy quay lại chủ đề cách quyết định nên dùng cách nào trong từng trường hợp.

[handle_failure]: ch02-00-guessing-game-tutorial.html#handling-potential-failure-with-result
[trait-objects]: ch18-02-trait-objects.html#using-trait-objects-to-abstract-over-shared-behavior
[termination]: ../std/process/trait.Termination.html