## Lỗi không thể khôi phục với `panic!`

Đôi khi có những sự cố xảy ra trong code và bạn không thể làm gì để khắc phục. Trong những trường hợp này, Rust có macro `panic!`. Trên thực tế, có hai cách gây ra panic: thực hiện một thao tác khiến code của chúng ta panic (chẳng hạn như truy cập vượt quá giới hạn của một mảng) hoặc gọi macro `panic!` một cách tường minh. Cả hai trường hợp đều khiến chương trình của chúng ta panic. Theo mặc định, những panic này sẽ in thông báo lỗi, unwind, dọn dẹp stack rồi thoát. Thông qua một biến môi trường, bạn cũng có thể yêu cầu Rust hiển thị call stack khi xảy ra panic để dễ tìm ra nguyên nhân hơn.

> ### Unwind Stack hay Abort khi xảy ra Panic
>
> Theo mặc định, khi xảy ra panic, chương trình bắt đầu _unwind_, nghĩa là Rust lần ngược lên stack và dọn dẹp dữ liệu của từng hàm mà nó đi qua. Tuy nhiên, việc lần ngược lại và dọn dẹp tốn khá nhiều công sức. Vì vậy, Rust cho phép bạn chọn phương án thay thế là _abort_ ngay lập tức, tức là kết thúc chương trình mà không dọn dẹp.
>
> Khi đó, hệ điều hành sẽ cần dọn dẹp bộ nhớ mà chương trình đã sử dụng. Nếu cần tạo binary đầu ra nhỏ nhất có thể cho dự án, bạn có thể chuyển từ unwind sang abort khi xảy ra panic bằng cách thêm `panic = 'abort'` vào các phần `[profile]` thích hợp trong tệp _Cargo.toml_. Ví dụ, nếu muốn abort khi panic ở chế độ release, hãy thêm đoạn sau:
>
> ```toml
> [profile.release]
> panic = 'abort'
> ```

Hãy thử gọi `panic!` trong một chương trình đơn giản:

<Listing file-name="src/main.rs">

```rust,should_panic,panics
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-01-panic/src/main.rs}}
```

</Listing>

Khi chạy chương trình, bạn sẽ thấy kết quả tương tự như sau:

```console
{{#include ../listings/ch09-error-handling/no-listing-01-panic/output.txt}}
```

Lệnh gọi `panic!` tạo ra thông báo lỗi nằm trong hai dòng cuối. Dòng đầu tiên hiển thị thông báo panic của chúng ta và vị trí xảy ra panic trong mã nguồn: _src/main.rs:2:5_ cho biết đó là dòng thứ hai, ký tự thứ năm trong tệp _src/main.rs_.

Trong trường hợp này, dòng được chỉ ra nằm trong code của chúng ta; nếu đến dòng đó, ta sẽ thấy lệnh gọi macro `panic!`. Trong những trường hợp khác, lệnh gọi `panic!` có thể nằm trong code mà code của chúng ta gọi đến. Khi ấy, tên tệp và số dòng trong thông báo lỗi sẽ trỏ đến code của người khác, nơi macro `panic!` được gọi, chứ không phải dòng code của chúng ta cuối cùng dẫn đến lệnh gọi `panic!`.

<!-- Tiêu đề cũ. Không xóa để tránh làm hỏng liên kết. -->

<a id="using-a-panic-backtrace"></a>

Chúng ta có thể dùng backtrace của các hàm dẫn đến lệnh gọi `panic!` để tìm ra phần code gây ra vấn đề. Để hiểu cách sử dụng backtrace `panic!`, hãy xem một ví dụ khác và tìm hiểu trường hợp lệnh gọi `panic!` bắt nguồn từ một thư viện do lỗi trong code của chúng ta, thay vì do code của chúng ta gọi trực tiếp macro. Listing 9-1 có đoạn code cố truy cập một chỉ mục trong vector nằm ngoài phạm vi các chỉ mục hợp lệ.

<Listing number="9-1" file-name="src/main.rs" caption="Attempting to access an element beyond the end of a vector, which will cause a call to `panic!`">

```rust,should_panic,panics
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-01/src/main.rs}}
```

</Listing>

Ở đây, chúng ta đang cố truy cập phần tử thứ 100 của vector (nằm ở chỉ mục 99 vì chỉ mục bắt đầu từ 0), nhưng vector chỉ có ba phần tử. Trong tình huống này, Rust sẽ panic. `[]` được thiết kế để trả về một phần tử, nhưng nếu bạn truyền vào một chỉ mục không hợp lệ thì Rust không thể trả về phần tử nào đúng trong trường hợp này.

Trong C, việc đọc vượt quá cuối một cấu trúc dữ liệu là hành vi không xác định. Bạn có thể nhận được bất kỳ giá trị nào ở vị trí bộ nhớ tương ứng với phần tử đó trong cấu trúc dữ liệu, dù vùng nhớ ấy không thuộc về cấu trúc đó. Đây được gọi là _đọc tràn bộ đệm_ (buffer overread) và có thể dẫn đến lỗ hổng bảo mật nếu kẻ tấn công có thể thao túng chỉ mục để đọc dữ liệu được lưu sau cấu trúc dữ liệu mà họ không được phép truy cập.

Để bảo vệ chương trình khỏi loại lỗ hổng này, nếu bạn cố đọc một phần tử ở chỉ mục không tồn tại, Rust sẽ dừng thực thi và không tiếp tục. Hãy thử để xem:

```console
{{#include ../listings/ch09-error-handling/listing-09-01/output.txt}}
```

Lỗi này chỉ đến dòng 4 trong tệp _main.rs_, nơi chúng ta cố truy cập chỉ mục 99 của vector bằng `v`.

Dòng `note:` cho biết chúng ta có thể đặt biến môi trường `RUST_BACKTRACE` để xem backtrace chính xác về những gì đã xảy ra gây ra lỗi. _Backtrace_ là danh sách tất cả các hàm đã được gọi để đi đến thời điểm này. Backtrace trong Rust hoạt động giống như trong các ngôn ngữ khác: bí quyết để đọc backtrace là bắt đầu từ trên cùng rồi đọc cho đến khi thấy các tệp do bạn viết. Đó là vị trí vấn đề bắt nguồn. Các dòng phía trên vị trí đó là code mà code của bạn đã gọi; các dòng phía dưới là code đã gọi code của bạn. Những dòng trước và sau đó có thể bao gồm code Rust cốt lõi, code thư viện chuẩn hoặc các crate bạn đang dùng. Hãy thử lấy backtrace bằng cách đặt biến môi trường `RUST_BACKTRACE` thành bất kỳ giá trị nào ngoại trừ `0`. Listing 9-2 cho thấy kết quả tương tự như những gì bạn sẽ thấy.

<!-- Tạo lại thủ công
cd listings/ch09-error-handling/listing-09-01
RUST_BACKTRACE=1 cargo run
sao chép kết quả backtrace bên dưới
kiểm tra số backtrace được nhắc đến trong phần văn bản bên dưới listing
-->

<Listing number="9-2" caption="The backtrace generated by a call to `panic!` displayed when the environment variable `RUST_BACKTRACE` is set">

```console
$ RUST_BACKTRACE=1 cargo run
thread 'main' panicked at src/main.rs:4:6:
index out of bounds: the len is 3 but the index is 99
stack backtrace:
   0: rust_begin_unwind
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/std/src/panicking.rs:692:5
   1: core::panicking::panic_fmt
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:75:14
   2: core::panicking::panic_bounds_check
             at /rustc/4d91de4e48198da2e33413efdcd9cd2cc0c46688/library/core/src/panicking.rs:273:5
   3: <usize as core::slice::index::SliceIndex<[T]>>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:274:10
   4: core::slice::index::<impl core::ops::index::Index<I> for [T]>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/slice/index.rs:16:9
   5: <alloc::vec::Vec<T,A> as core::ops::index::Index<I>>::index
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:3361:9
   6: panic::main
             at ./src/main.rs:4:6
   7: core::ops::function::FnOnce::call_once
             at file:///home/.rustup/toolchains/1.85/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
```

</Listing>

Có rất nhiều kết quả! Kết quả chính xác bạn thấy có thể khác tùy vào hệ điều hành và phiên bản Rust. Để lấy backtrace có thông tin này, cần bật debug symbols. Debug symbols được bật theo mặc định khi dùng `cargo build` hoặc `cargo run` mà không có cờ `--release`, như trong ví dụ này.

Trong kết quả ở Listing 9-2, dòng 6 của backtrace trỏ đến dòng trong dự án gây ra vấn đề: dòng 4 của _src/main.rs_. Nếu không muốn chương trình panic, chúng ta nên bắt đầu điều tra tại vị trí được dòng đầu tiên nhắc đến một tệp do chúng ta viết chỉ ra. Trong Listing 9-1, nơi chúng ta cố ý viết code sẽ gây panic, cách khắc phục là không yêu cầu một phần tử nằm ngoài phạm vi các chỉ mục của vector. Nếu code của bạn panic trong tương lai, bạn sẽ cần tìm hiểu code đang thực hiện thao tác nào với những giá trị nào khiến nó panic, cũng như thay vào đó code nên làm gì.

Sau này trong chương này, chúng ta sẽ quay lại với `panic!` và tìm hiểu khi nào nên hoặc không nên dùng `panic!` để xử lý các tình huống lỗi trong mục [“Nên `panic!` hay không nên `panic!`”][to-panic-or-not-to-panic]<!-- ignore -->. Tiếp theo, chúng ta sẽ tìm hiểu cách khôi phục sau lỗi bằng `Result`.

[to-panic-or-not-to-panic]: ch09-03-to-panic-or-not-to-panic.html#to-panic-or-not-to-panic