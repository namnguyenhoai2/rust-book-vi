## Chạy mã khi dọn dẹp với trait `Drop`

Trait thứ hai quan trọng trong mẫu smart pointer là `Drop`, cho phép bạn tùy chỉnh những gì xảy ra khi một giá trị sắp ra khỏi phạm vi. Bạn có thể cung cấp phần triển khai trait `Drop` cho bất kỳ kiểu nào, và mã đó có thể được dùng để giải phóng tài nguyên như tệp hoặc kết nối mạng.

Chúng ta giới thiệu `Drop` trong ngữ cảnh smart pointer vì chức năng của trait `Drop` gần như luôn được dùng khi triển khai smart pointer. Ví dụ, khi một `Box<T>` bị hủy, nó sẽ giải phóng vùng nhớ trên heap mà box trỏ tới.

Trong một số ngôn ngữ, với một số kiểu dữ liệu, lập trình viên phải gọi mã để giải phóng bộ nhớ hoặc tài nguyên mỗi khi dùng xong một instance của các kiểu đó. Ví dụ gồm có file handle, socket và lock. Nếu lập trình viên quên, hệ thống có thể bị quá tải và gặp sự cố. Trong Rust, bạn có thể chỉ định một đoạn mã sẽ chạy mỗi khi một giá trị ra khỏi phạm vi, và compiler sẽ tự động chèn đoạn mã này. Nhờ đó, bạn không cần cẩn thận đặt mã dọn dẹp ở mọi nơi trong chương trình mà một instance của kiểu cụ thể được dùng xong—bạn vẫn sẽ không làm rò rỉ tài nguyên!

Bạn chỉ định mã sẽ chạy khi một giá trị ra khỏi phạm vi bằng cách triển khai trait `Drop`. Trait `Drop` yêu cầu bạn triển khai một method có tên là `drop`, nhận tham chiếu có thể thay đổi tới `self`. Để xem khi nào Rust gọi `drop`, trước tiên hãy triển khai `drop` với các câu lệnh `println!`.

Listing 15-14 cho thấy một struct `CustomSmartPointer` có chức năng tùy chỉnh duy nhất là in ra `Dropping CustomSmartPointer!` khi instance ra khỏi phạm vi, nhằm cho thấy khi nào Rust chạy method `drop`.

<Listing number="15-14" file-name="src/main.rs" caption="A `CustomSmartPointer` struct that implements the `Drop` trait where we would put our cleanup code">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-14/src/main.rs}}
```

</Listing>

Trait `Drop` nằm trong prelude, nên chúng ta không cần đưa nó vào phạm vi. Chúng ta triển khai trait `Drop` cho `CustomSmartPointer` và cung cấp phần triển khai cho method `drop`, method này gọi `println!`. Phần thân của method `drop` là nơi bạn đặt mọi logic muốn chạy khi một instance thuộc kiểu của mình ra khỏi phạm vi. Ở đây, chúng ta in một đoạn văn bản để minh họa trực quan khi nào Rust gọi `drop`.

Trong `main`, chúng ta tạo hai instance của `CustomSmartPointer`, rồi in `CustomSmartPointers created`. Cuối `main`, các instance `CustomSmartPointer` của chúng ta sẽ ra khỏi phạm vi và Rust sẽ gọi mã mà chúng ta đặt trong method `drop`, qua đó in ra thông báo cuối cùng. Lưu ý rằng chúng ta không cần gọi method `drop` một cách tường minh.

Khi chạy chương trình này, chúng ta sẽ thấy kết quả sau:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-14/output.txt}}
```

Rust tự động gọi `drop` cho chúng ta khi các instance ra khỏi phạm vi, và chạy đoạn mã mà chúng ta đã chỉ định. Các biến bị hủy theo thứ tự ngược với thứ tự tạo ra, nên `d` bị hủy trước `c`. Mục đích của ví dụ này là giúp bạn hình dung cách hoạt động của method `drop`; thông thường, bạn sẽ chỉ định mã dọn dẹp mà kiểu dữ liệu của mình cần chạy, thay vì in thông báo.

<!-- Các tiêu đề cũ. Đừng xóa, nếu không liên kết có thể bị hỏng. -->

<a id="dropping-a-value-early-with-std-mem-drop"></a>

Rất tiếc, không có cách đơn giản để tắt chức năng `drop` tự động. Thông thường, không cần tắt `drop`; mục đích của trait `Drop` chính là để việc đó được xử lý tự động. Tuy nhiên, đôi khi bạn có thể muốn dọn dẹp một giá trị sớm. Một ví dụ là khi dùng smart pointer quản lý lock: Bạn có thể muốn buộc method `drop` chạy để giải phóng lock, nhờ đó mã khác trong cùng phạm vi có thể lấy lock. Rust không cho phép bạn gọi thủ công method `drop` của trait `Drop`; thay vào đó, nếu muốn buộc một giá trị bị hủy trước khi kết thúc phạm vi, bạn phải gọi hàm `std::mem::drop` do thư viện chuẩn cung cấp.

Cố gọi thủ công method `drop` của trait `Drop` bằng cách sửa đổi hàm `main` trong Listing 15-14 sẽ không có tác dụng, như thể hiện trong Listing 15-15.

<Listing number="15-15" file-name="src/main.rs" caption="Attempting to call the `drop` method from the `Drop` trait manually to clean up early">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-15/src/main.rs:here}}
```

</Listing>

Khi thử biên dịch mã này, chúng ta sẽ nhận được lỗi sau:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-15/output.txt}}
```

Thông báo lỗi cho biết chúng ta không được phép gọi tường minh `drop`. Thông báo lỗi dùng thuật ngữ _destructor_, là thuật ngữ lập trình chung chỉ một hàm dọn dẹp một instance. _Destructor_ tương tự như _constructor_, vốn tạo ra một instance. Hàm `drop` trong Rust là một loại destructor cụ thể.

Rust không cho phép chúng ta gọi tường minh `drop`, vì Rust vẫn sẽ tự động gọi `drop` trên giá trị đó khi kết thúc `main`. Điều này sẽ gây ra lỗi giải phóng hai lần, vì Rust sẽ cố dọn dẹp cùng một giá trị hai lần.

Chúng ta không thể tắt việc tự động chèn `drop` khi một giá trị ra khỏi phạm vi, cũng không thể gọi tường minh method `drop`. Vì vậy, nếu cần buộc dọn dẹp một giá trị sớm, chúng ta dùng hàm `std::mem::drop`.

Hàm `std::mem::drop` khác với method `drop` trong trait `Drop`. Chúng ta gọi hàm này bằng cách truyền giá trị muốn buộc hủy làm đối số. Hàm nằm trong prelude, nên chúng ta có thể sửa đổi `main` trong Listing 15-15 để gọi hàm `drop`, như minh họa trong Listing 15-16.

<Listing number="15-16" file-name="src/main.rs" caption="Calling `std::mem::drop` to explicitly drop a value before it goes out of scope">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-16/src/main.rs:here}}
```

</Listing>

Chạy đoạn mã này sẽ in ra kết quả sau:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-16/output.txt}}
```

Văn bản ``Dropping CustomSmartPointer with data `some data`!`` được in
giữa `CustomSmartPointer created` và `CustomSmartPointer dropped before
the end of main` text, showing that the `method drop được gọi để hủy
`c` tại thời điểm đó.

Bạn có thể dùng mã được chỉ định trong phần triển khai trait `Drop` theo nhiều cách để việc dọn dẹp trở nên tiện lợi và an toàn: Chẳng hạn, bạn có thể dùng nó để tạo memory allocator của riêng mình! Với trait `Drop` và hệ thống ownership của Rust, bạn không cần nhớ phải dọn dẹp, vì Rust sẽ tự động thực hiện việc đó.

Bạn cũng không cần lo về các vấn đề phát sinh do vô tình dọn dẹp những giá trị vẫn đang được sử dụng: Hệ thống ownership đảm bảo các tham chiếu luôn hợp lệ cũng đảm bảo rằng `drop` chỉ được gọi một lần khi giá trị không còn được sử dụng.

Giờ đây, sau khi đã tìm hiểu `Box<T>` và một số đặc điểm của smart pointer, hãy cùng xem qua một vài smart pointer khác được định nghĩa trong thư viện chuẩn.