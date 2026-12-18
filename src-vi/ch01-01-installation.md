## Cài đặt

Bước đầu tiên là cài đặt Rust. Chúng ta sẽ tải Rust thông qua `rustup`, một công cụ dòng lệnh để quản lý các phiên bản Rust và những công cụ liên quan. Bạn cần có kết nối internet để tải xuống.

> Lưu ý: Nếu vì lý do nào đó bạn không muốn dùng `rustup`, hãy xem
> [trang Các phương pháp cài đặt Rust khác][otherinstall] để biết thêm lựa chọn.

Các bước sau đây sẽ cài đặt phiên bản ổn định mới nhất của trình biên dịch Rust.
Các đảm bảo về tính ổn định của Rust đồng nghĩa với việc mọi ví dụ trong sách này
biên dịch được sẽ tiếp tục biên dịch được với các phiên bản Rust mới hơn. Kết quả
có thể hơi khác giữa các phiên bản vì Rust thường cải thiện thông báo lỗi và
cảnh báo. Nói cách khác, mọi phiên bản Rust ổn định mới hơn mà bạn cài đặt bằng
các bước này đều sẽ hoạt động như mong đợi với nội dung của sách.



> ### Quy ước dòng lệnh
>
> Trong chương này và xuyên suốt cuốn sách, chúng ta sẽ trình bày một số lệnh dùng
> trong terminal. Các dòng bạn cần nhập vào terminal đều bắt đầu bằng . Bạn
> không cần gõ ký tự `## Cài đặt

Bước đầu tiên là cài đặt Rust. Chúng ta sẽ tải Rust thông qua `rustup`, một công cụ dòng lệnh để quản lý các phiên bản Rust và những công cụ liên quan. Bạn cần có kết nối internet để tải xuống.

> Lưu ý: Nếu vì lý do nào đó bạn không muốn dùng `rustup`, hãy xem
> [trang Các phương pháp cài đặt Rust khác][otherinstall] để biết thêm lựa chọn.

Các bước sau đây sẽ cài đặt phiên bản ổn định mới nhất của trình biên dịch Rust.
Các đảm bảo về tính ổn định của Rust đồng nghĩa với việc mọi ví dụ trong sách này
biên dịch được sẽ tiếp tục biên dịch được với các phiên bản Rust mới hơn. Kết quả
có thể hơi khác giữa các phiên bản vì Rust thường cải thiện thông báo lỗi và
cảnh báo. Nói cách khác, mọi phiên bản Rust ổn định mới hơn mà bạn cài đặt bằng
các bước này đều sẽ hoạt động như mong đợi với nội dung của sách.

### Cài đặt `rustup` trên Linux hoặc macOS

Nếu đang dùng Linux hoặc macOS, hãy mở terminal và nhập lệnh sau:

```console
$ curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
```

Lệnh này tải xuống một tập lệnh và bắt đầu cài đặt công cụ `rustup`,
công cụ cài đặt phiên bản ổn định mới nhất của Rust. Có thể bạn sẽ được yêu cầu
nhập mật khẩu. Nếu cài đặt thành công, dòng sau sẽ xuất hiện:

```text
Rust is installed now. Great!
```

Bạn cũng sẽ cần một _trình liên kết (linker)_, là chương trình Rust dùng để kết hợp
các đầu ra đã biên dịch thành một tệp. Có thể máy bạn đã có sẵn trình liên kết.
Nếu gặp lỗi linker, bạn nên cài đặt trình biên dịch C, vốn thường đi kèm với một
trình liên kết. Trình biên dịch C cũng hữu ích vì một số gói Rust phổ biến phụ
thuộc vào mã C và sẽ cần trình biên dịch C.

Trên macOS, bạn có thể cài đặt trình biên dịch C bằng cách chạy:

```console
$ xcode-select --install
```

Người dùng Linux thường nên cài đặt GCC hoặc Clang theo tài liệu hướng dẫn của
bản phân phối đang dùng. Ví dụ, nếu dùng Ubuntu, bạn có thể cài đặt gói
`build-essential`.

### Cài đặt `rustup` trên Windows

Trên Windows, hãy truy cập [https://www.rust-lang.org/tools/install][install]<!-- ignore
--> và làm theo hướng dẫn cài đặt Rust. Trong quá trình cài đặt, bạn sẽ được yêu
cầu cài đặt Visual Studio. Phần mềm này cung cấp linker và các thư viện gốc cần
thiết để biên dịch chương trình. Nếu cần thêm trợ giúp về bước này, hãy xem
[https://rust-lang.github.io/rustup/installation/windows-msvc.html][msvc]<!--
ignore -->.

Phần còn lại của cuốn sách sử dụng các lệnh hoạt động trong cả _cmd.exe_ lẫn PowerShell.
Nếu có khác biệt cụ thể, chúng tôi sẽ giải thích nên dùng lệnh nào.

### Khắc phục sự cố

Để kiểm tra xem Rust đã được cài đặt đúng cách hay chưa, hãy mở shell và nhập
dòng sau:

```console
$ rustc --version
```

Bạn sẽ thấy số phiên bản, hash commit và ngày commit của phiên bản ổn định mới
nhất đã được phát hành, theo định dạng sau:

```text
rustc x.y.z (abcabcabc yyyy-mm-dd)
```

Nếu thấy thông tin này, bạn đã cài đặt Rust thành công! Nếu không thấy, hãy kiểm
tra xem Rust có nằm trong biến hệ thống `%PATH%` hay không bằng cách sau.

Trong Windows CMD, dùng:

```console
> echo %PATH%
```

Trong PowerShell, dùng:

```powershell
> echo $env:Path
```

Trong Linux và macOS, dùng:

```console
$ echo $PATH
```

Nếu mọi thứ đều chính xác mà Rust vẫn không hoạt động, bạn có thể tìm trợ giúp ở
một số nơi. Hãy tìm hiểu cách liên hệ với những Rustacean khác (biệt danh vui mà
chúng tôi tự gọi mình) trên [trang cộng đồng][community].

### Cập nhật và gỡ cài đặt

Sau khi cài đặt Rust bằng `rustup`, việc cập nhật lên phiên bản mới phát hành
rất dễ dàng. Từ shell, hãy chạy tập lệnh cập nhật sau:

```console
$ rustup update
```

Để gỡ cài đặt Rust và `rustup`, hãy chạy tập lệnh gỡ cài đặt sau từ
shell:

```console
$ rustup self uninstall
```

<!-- Old headings. Do not remove or links may break. -->
<a id="local-documentation"></a>

### Đọc tài liệu trên máy

Rust cũng được cài đặt kèm một bản sao tài liệu trên máy để bạn có thể đọc khi
không có mạng. Chạy `rustup doc` để mở tài liệu trên máy bằng trình duyệt.

Bất cứ khi nào một kiểu hoặc hàm do thư viện chuẩn cung cấp mà bạn không chắc nó
làm gì hoặc cách sử dụng ra sao, hãy tra cứu tài liệu API để tìm hiểu!

<!-- Old headings. Do not remove or links may break. -->
<a id="text-editors-and-integrated-development-environments"></a>

### Sử dụng trình soạn thảo văn bản và IDE

Cuốn sách này không giả định bạn sử dụng công cụ nào để viết mã Rust.
Hầu như trình soạn thảo văn bản nào cũng có thể đáp ứng nhu cầu! Tuy nhiên, nhiều
trình soạn thảo văn bản và môi trường phát triển tích hợp (IDE) có hỗ trợ Rust
tích hợp sẵn. Bạn luôn có thể tìm thấy danh sách khá cập nhật gồm nhiều trình
soạn thảo và IDE trên [trang công cụ][tools] của trang web Rust.

### Làm việc với cuốn sách khi không có mạng

Trong một số ví dụ, chúng ta sẽ sử dụng các gói Rust ngoài thư viện chuẩn. Để
thực hành các ví dụ đó, bạn cần có kết nối internet hoặc tải trước các phần phụ
thuộc này. Để tải trước các phần phụ thuộc, bạn có thể chạy các lệnh sau. (Chúng
ta sẽ giải thích chi tiết `cargo` là gì và từng lệnh này thực hiện những gì ở phần sau.)

<!-- When updating the version of `rand` used, also update the version of
`rand` used in these files so they all match:

* ch02-00-guessing-game-tutorial.md
* ch07-04-bringing-paths-into-scope-with-the-use-keyword.md
* ch14-03-cargo-workspaces.md
-->

```console
$ cargo new get-dependencies
$ cd get-dependencies
$ cargo add rand@0.10.1 trpl@0.2.0
```

Lệnh này sẽ lưu vào bộ nhớ đệm các gói đã tải xuống để bạn không cần tải chúng
lần nữa. Sau khi chạy lệnh này, bạn không cần giữ thư mục `get-dependencies`. Nếu đã chạy
lệnh này, bạn có thể dùng cờ `--offline` với tất cả các lệnh `cargo` trong
phần còn lại của cuốn sách để sử dụng các phiên bản đã lưu trong bộ nhớ đệm thay
vì thử kết nối mạng.

[otherinstall]: https://forge.rust-lang.org/infra/other-installation-methods.html
[install]: https://www.rust-lang.org/tools/install
[msvc]: https://rust-lang.github.io/rustup/installation/windows-msvc.html
[community]: https://www.rust-lang.org/community
[tools]: https://www.rust-lang.org/tools