## Chấp nhận tham số dòng lệnh

Hãy tạo một project mới như mọi khi bằng `cargo new`. Chúng ta sẽ đặt tên project là
`minigrep` để phân biệt với công cụ `grep` mà có thể bạn đã có
trên hệ thống:

```console
$ cargo new minigrep
     Created binary (application) `minigrep` project
$ cd minigrep
```

Việc đầu tiên là làm cho `minigrep` chấp nhận hai tham số dòng lệnh: đường dẫn
tệp và chuỗi cần tìm. Nghĩa là, chúng ta muốn có thể chạy chương trình bằng
`cargo run`, hai dấu gạch ngang cho biết các tham số tiếp theo dành cho chương trình
của chúng ta chứ không phải cho `cargo`, một chuỗi cần tìm và đường dẫn đến
tệp cần tìm trong, như sau:

```console
$ cargo run -- searchstring example-filename.txt
```

Hiện tại, chương trình do `cargo new` tạo ra không thể xử lý các tham số chúng ta
truyền vào. Một số thư viện có sẵn trên [crates.io](https://crates.io/) có thể giúp
viết chương trình nhận tham số dòng lệnh, nhưng vì bạn mới đang tìm hiểu khái niệm này,
hãy tự triển khai khả năng đó.

### Đọc các giá trị tham số

Để `minigrep` có thể đọc các giá trị của tham số dòng lệnh mà chúng ta truyền vào,
ta cần hàm `std::env::args` trong thư viện chuẩn của Rust. Hàm này trả về một iterator
của các tham số dòng lệnh được truyền cho `minigrep`. Chúng ta sẽ tìm hiểu đầy đủ về
iterator trong [Chương 13][ch13]<!-- ignore
-->. Hiện tại, bạn chỉ cần biết hai điều về iterator: Iterator tạo ra một chuỗi giá trị,
và chúng ta có thể gọi phương thức `collect` trên một iterator để biến nó thành
một collection, chẳng hạn như vector, chứa tất cả các phần tử mà iterator tạo ra.

Mã trong Liệt kê 12-1 cho phép chương trình `minigrep` đọc mọi tham số dòng lệnh
được truyền vào, sau đó thu thập các giá trị vào một vector.

<Listing number="12-1" file-name="src/main.rs" caption="Collecting the command line arguments into a vector and printing them">

```rust
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-01/src/main.rs}}
```

</Listing>

Trước tiên, chúng ta đưa module `std::env` vào phạm vi với câu lệnh `use` để
có thể sử dụng hàm `args` của module này. Lưu ý rằng hàm `std::env::args` nằm
lồng trong hai cấp module. Như đã thảo luận trong [Chương
7][ch7-idiomatic-use]<!-- ignore -->, khi hàm cần dùng nằm lồng trong nhiều module,
chúng ta chọn đưa module cha vào phạm vi thay vì đưa hàm vào. Nhờ vậy, chúng ta có thể
dễ dàng sử dụng các hàm khác từ `std::env`. Cách này cũng ít gây nhầm lẫn hơn so với
việc thêm `use std::env::args` rồi gọi hàm chỉ bằng `args`, vì `args` có thể dễ dàng
bị nhầm là một hàm được định nghĩa trong module hiện tại.

> ### Hàm `args` và Unicode không hợp lệ
>
> Lưu ý rằng `std::env::args` sẽ panic nếu bất kỳ tham số nào chứa Unicode không hợp lệ.
> Nếu chương trình của bạn cần chấp nhận các tham số chứa Unicode không hợp lệ, hãy dùng
> `std::env::args_os` thay thế. Hàm đó trả về một iterator tạo ra các giá trị
> `OsString` thay vì các giá trị `String`. Ở đây, chúng ta chọn dùng
> `std::env::args` cho đơn giản, vì các giá trị `OsString` khác nhau tùy nền tảng
> và phức tạp hơn khi xử lý so với các giá trị `String`.

Ở dòng đầu tiên của `main`, chúng ta gọi `env::args`, rồi lập tức dùng
`collect` để biến iterator thành một vector chứa mọi giá trị do iterator tạo ra.
Chúng ta có thể dùng hàm `collect` để tạo nhiều loại collection, vì vậy chúng ta
chú thích tường minh kiểu của `args` để chỉ rõ rằng mình muốn một vector các chuỗi.
Dù rất hiếm khi cần chú thích kiểu trong Rust, `collect` là một hàm thường cần được
chú thích kiểu vì Rust không thể suy luận loại collection mà bạn muốn.

Cuối cùng, chúng ta in vector bằng macro debug. Trước tiên, hãy thử chạy mã mà không có
tham số, rồi chạy với hai tham số:

```console
{{#include ../listings/ch12-an-io-project/listing-12-01/output.txt}}
```

```console
{{#include ../listings/ch12-an-io-project/output-only-01-with-args/output.txt}}
```

Lưu ý rằng giá trị đầu tiên trong vector là `"target/debug/minigrep"`, tức là tên của tệp nhị phân.
Điều này tương ứng với cách danh sách tham số hoạt động trong C, cho phép chương trình sử
dụng tên mà chương trình được gọi khi thực thi. Việc có thể truy cập tên chương trình
thường khá tiện, chẳng hạn khi bạn muốn in tên đó trong thông báo hoặc thay đổi cách hoạt
động của chương trình dựa trên bí danh dòng lệnh được dùng để gọi chương trình. Nhưng trong
phạm vi chương này, chúng ta sẽ bỏ qua tên đó và chỉ lưu hai tham số cần dùng.

### Lưu các giá trị tham số vào biến

Hiện tại, chương trình có thể truy cập các giá trị được chỉ định làm tham số dòng lệnh.
Tiếp theo, chúng ta cần lưu giá trị của hai tham số vào biến để có thể sử dụng chúng trong
phần còn lại của chương trình. Chúng ta sẽ làm điều đó trong Liệt kê 12-2.

<Listing number="12-2" file-name="src/main.rs" caption="Creating variables to hold the query argument and file path argument">

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-02/src/main.rs}}
```

</Listing>

Như đã thấy khi in vector, tên chương trình chiếm giá trị đầu tiên trong vector tại
`args[0]`, vì vậy chúng ta bắt đầu lấy tham số từ chỉ mục 1. Tham số đầu tiên mà
`minigrep` nhận là chuỗi cần tìm, nên chúng ta đặt tham chiếu đến tham số đầu tiên
vào biến `query`. Tham số thứ hai là đường dẫn tệp, nên chúng ta đặt tham chiếu
đến tham số thứ hai vào biến `file_path`.

Chúng ta tạm thời in giá trị của các biến này để xác nhận mã hoạt động như mong muốn. Hãy
chạy lại chương trình với các tham số `test` và `sample.txt`:

```console
{{#include ../listings/ch12-an-io-project/listing-12-02/output.txt}}
```

Tuyệt, chương trình đang hoạt động! Các giá trị tham số cần dùng đã được lưu vào đúng biến.
Sau này, chúng ta sẽ thêm phần xử lý lỗi cho một số tình huống có thể xảy ra, chẳng hạn
như khi người dùng không cung cấp tham số nào; hiện tại, chúng ta sẽ bỏ qua tình huống đó
và chuyển sang bổ sung khả năng đọc tệp.

[ch13]: ch13-00-functional-features.html
[ch7-idiomatic-use]: ch07-04-bringing-paths-into-scope-with-the-use-keyword.html#creating-idiomatic-use-paths