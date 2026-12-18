<!-- Tiêu đề cũ. Đừng xóa, nếu không các liên kết có thể bị hỏng. -->

<a id="writing-error-messages-to-standard-error-instead-of-standard-output"></a>

## Chuyển hướng lỗi sang đầu ra lỗi tiêu chuẩn

Hiện tại, chúng ta đang dùng macro `println!` để ghi toàn bộ đầu ra ra terminal. Trong hầu hết các terminal, có hai loại đầu ra: _đầu ra tiêu chuẩn_ (`stdout`) dùng cho thông tin thông thường và _đầu ra lỗi tiêu chuẩn_ (`stderr`) dùng cho thông báo lỗi. Sự phân biệt này cho phép người dùng chuyển hướng đầu ra khi chương trình chạy thành công đến một tệp, nhưng vẫn in thông báo lỗi lên màn hình.

Macro `println!` chỉ có thể in ra đầu ra tiêu chuẩn, vì vậy chúng ta phải dùng cách khác để in ra đầu ra lỗi tiêu chuẩn.

### Kiểm tra nơi ghi lỗi

Trước tiên, hãy quan sát cách nội dung được in bằng `minigrep` hiện đang được ghi ra đầu ra tiêu chuẩn, bao gồm cả những thông báo lỗi mà chúng ta muốn ghi ra đầu ra lỗi tiêu chuẩn. Chúng ta sẽ chuyển hướng luồng đầu ra tiêu chuẩn đến một tệp, đồng thời cố ý gây ra lỗi. Chúng ta sẽ không chuyển hướng luồng đầu ra lỗi tiêu chuẩn, nên mọi nội dung gửi đến luồng này vẫn sẽ hiển thị trên màn hình.

Các chương trình dòng lệnh được kỳ vọng sẽ gửi thông báo lỗi đến luồng đầu ra lỗi tiêu chuẩn, để chúng ta vẫn có thể nhìn thấy thông báo lỗi trên màn hình ngay cả khi chuyển hướng luồng đầu ra tiêu chuẩn đến một tệp. Hiện tại, chương trình của chúng ta chưa hoạt động đúng như mong đợi: Chúng ta sắp thấy nó lưu thông báo lỗi vào một tệp!

Để minh họa hành vi này, chúng ta sẽ chạy chương trình với `>` và đường dẫn tệp _output.txt_, nơi chúng ta muốn chuyển hướng luồng đầu ra tiêu chuẩn đến. Chúng ta sẽ không truyền đối số nào, việc này sẽ gây ra lỗi:

```console
$ cargo run > output.txt
```

Cú pháp `>` cho shell biết hãy ghi nội dung của đầu ra tiêu chuẩn vào _output.txt_ thay vì hiển thị trên màn hình. Chúng ta không thấy thông báo lỗi mà mình mong đợi được in ra màn hình, nghĩa là hẳn thông báo đó đã được ghi vào tệp. Đây là nội dung của _output.txt_:

```text
Problem parsing arguments: not enough arguments
```

Đúng vậy, thông báo lỗi của chúng ta đang được in ra đầu ra tiêu chuẩn. Sẽ hữu ích hơn nhiều nếu những thông báo lỗi như thế này được in ra đầu ra lỗi tiêu chuẩn, để chỉ có dữ liệu từ lần chạy thành công mới được ghi vào tệp. Chúng ta sẽ thay đổi điều đó.

### In lỗi ra đầu ra lỗi tiêu chuẩn

Chúng ta sẽ dùng mã trong Liệt kê 12-24 để thay đổi cách in thông báo lỗi. Nhờ lần tái cấu trúc trước đó trong chương này, toàn bộ mã in thông báo lỗi đều nằm trong một hàm, `main`. Thư viện chuẩn cung cấp macro `eprintln!` để in ra luồng đầu ra lỗi tiêu chuẩn, vì vậy hãy thay macro `println!` ở hai chỗ dùng để in lỗi bằng `eprintln!`.

<Listing number="12-24" file-name="src/main.rs" caption="Writing error messages to standard error instead of standard output using `eprintln!`">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-24/src/main.rs:here}}
```

</Listing>

Giờ hãy chạy lại chương trình theo cách tương tự, không truyền đối số nào và chuyển hướng đầu ra tiêu chuẩn bằng `>`:

```console
$ cargo run > output.txt
Problem parsing arguments: not enough arguments
```

Giờ chúng ta thấy lỗi trên màn hình, còn _output.txt_ không chứa gì cả; đây là hành vi mà chúng ta mong đợi ở các chương trình dòng lệnh.

Hãy chạy lại chương trình với các đối số không gây lỗi nhưng vẫn chuyển hướng đầu ra tiêu chuẩn đến một tệp, như sau:

```console
$ cargo run -- to poem.txt > output.txt
```

Chúng ta sẽ không thấy đầu ra nào trong terminal, còn _output.txt_ sẽ chứa kết quả:

<span class="filename">Filename: output.txt</span>

```text
Are you nobody, too?
How dreary to be somebody!
```

Điều này cho thấy giờ đây chúng ta đang dùng đầu ra tiêu chuẩn cho đầu ra khi chạy thành công và đầu ra lỗi tiêu chuẩn cho đầu ra lỗi, đúng như mong muốn.

## Tóm tắt

Chương này đã ôn lại một số khái niệm chính mà bạn đã học cho đến nay và trình bày cách thực hiện các thao tác I/O thường gặp trong Rust. Bằng cách sử dụng đối số dòng lệnh, tệp, biến môi trường và macro `eprintln!` để in lỗi, giờ đây bạn đã sẵn sàng viết các ứng dụng dòng lệnh. Kết hợp với những khái niệm trong các chương trước, mã của bạn sẽ được tổ chức tốt, lưu trữ dữ liệu hiệu quả trong các cấu trúc dữ liệu phù hợp, xử lý lỗi tốt và được kiểm thử đầy đủ.

Tiếp theo, chúng ta sẽ khám phá một số tính năng của Rust chịu ảnh hưởng từ các ngôn ngữ lập trình hàm: closure và iterator.