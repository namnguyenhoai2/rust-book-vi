## Xin chào, thế giới!

Giờ bạn đã cài đặt Rust, đã đến lúc viết chương trình Rust đầu tiên.
Theo truyền thống, khi học một ngôn ngữ mới, người ta thường viết một chương trình nhỏ
in dòng chữ `Hello, world!` ra màn hình, vậy nên chúng ta cũng sẽ làm như vậy!

> Lưu ý: Cuốn sách này giả định bạn đã quen thuộc ở mức cơ bản với dòng lệnh. Rust
> không đặt ra yêu cầu cụ thể nào về trình soạn thảo, công cụ hay nơi lưu mã của bạn, vì vậy
> nếu muốn dùng IDE thay vì dòng lệnh, bạn cứ thoải mái sử dụng IDE yêu thích của mình.
> Nhiều IDE hiện đã hỗ trợ Rust ở một mức độ nào đó; hãy xem tài liệu của IDE để biết thêm
> chi tiết. Nhóm Rust đang tập trung hỗ trợ IDE tốt hơn thông qua `rust-analyzer`. Xem
> [Phụ lục D][devtools]<!-- ignore --> để biết thêm chi tiết.

<!-- Old headings. Do not remove or links may break. -->
<a id="creating-a-project-directory"></a>

### Thiết lập thư mục dự án

Trước tiên, bạn sẽ tạo một thư mục để lưu mã Rust. Rust không quan tâm
mã của bạn nằm ở đâu, nhưng với các bài tập và dự án trong cuốn sách này,
chúng tôi đề xuất tạo một thư mục _projects_ trong thư mục home và lưu tất cả
dự án ở đó.

Mở terminal và nhập các lệnh sau để tạo thư mục _projects_
và một thư mục cho dự án “Hello, world!” bên trong thư mục _projects_.

Trên Linux, macOS và PowerShell trên Windows, nhập lệnh sau:

```console
$ mkdir ~/projects
$ cd ~/projects
$ mkdir hello_world
$ cd hello_world
```

Trên Windows CMD, nhập lệnh sau:

```cmd
> mkdir "%USERPROFILE%\projects"
> cd /d "%USERPROFILE%\projects"
> mkdir hello_world
> cd hello_world
```

<!-- Old headings. Do not remove or links may break. -->
<a id="writing-and-running-a-rust-program"></a>

### Cơ bản về chương trình Rust

Tiếp theo, tạo một tệp mã nguồn mới và đặt tên là _main.rs_. Các tệp Rust luôn kết thúc bằng
phần mở rộng _.rs_. Nếu tên tệp có nhiều hơn một từ, quy ước là dùng dấu gạch dưới để
phân tách các từ. Ví dụ, hãy dùng _hello_world.rs_ thay vì _helloworld.rs_.

Bây giờ, mở tệp _main.rs_ bạn vừa tạo và nhập mã trong Liệt kê 1-1.

<Listing number="1-1" file-name="main.rs" caption="A program that prints `Hello, world!`">

```rust
fn main() {
    println!("Hello, world!");
}
```

</Listing>

Lưu tệp rồi quay lại cửa sổ terminal trong thư mục
_~/projects/hello_world_. Trên Linux hoặc macOS, nhập các lệnh sau để biên dịch và chạy tệp:

```console
$ rustc main.rs
$ ./main
Hello, world!
```

Trên Windows, nhập lệnh `.\main` thay cho `./main`:

```powershell
> rustc main.rs
> .\main
Hello, world!
```

Bất kể bạn dùng hệ điều hành nào, chuỗi `Hello, world!` sẽ được in ra
terminal. Nếu không thấy kết quả này, hãy xem lại phần
[“Khắc phục sự cố”][troubleshooting]<!-- ignore --> trong mục Cài đặt để biết cách nhận trợ giúp.

Nếu `Hello, world!` được in ra, xin chúc mừng! Bạn đã chính thức viết một chương trình Rust.
Vậy là bạn đã trở thành lập trình viên Rust—chào mừng bạn!

<!-- Old headings. Do not remove or links may break. -->

<a id="anatomy-of-a-rust-program"></a>

### Cấu trúc của chương trình Rust

Hãy cùng xem xét chi tiết chương trình “Hello, world!” này. Đây là phần đầu tiên
của chương trình:

```rust
fn main() {

}
```

Các dòng này định nghĩa một hàm có tên `main`. Hàm `main` đặc biệt:
nó luôn là đoạn mã đầu tiên chạy trong mọi chương trình Rust có thể thực thi. Ở đây,
dòng đầu tiên khai báo một hàm tên `main`, không nhận tham số và không trả về
giá trị nào. Nếu có tham số, chúng sẽ nằm trong dấu ngoặc đơn (`()`).

Thân hàm được đặt trong `{}`. Rust yêu cầu mọi thân hàm phải được bao quanh
bởi dấu ngoặc nhọn. Theo quy ước viết mã tốt, dấu ngoặc nhọn mở nên nằm trên cùng
một dòng với khai báo hàm, cách nhau một dấu cách.

> Lưu ý: Nếu muốn tuân theo một kiểu định dạng thống nhất trong các dự án Rust, bạn có thể
> dùng công cụ định dạng tự động có tên `rustfmt` để định dạng mã theo một
> kiểu nhất định (tìm hiểu thêm về `rustfmt` trong
> [Phụ lục D][devtools]<!-- ignore -->). Nhóm Rust đã đưa công cụ này vào
> bản phân phối Rust tiêu chuẩn, giống như `rustc`, nên công cụ này hẳn đã được
> cài đặt trên máy tính của bạn!

Thân hàm `main` chứa đoạn mã sau:

```rust
println!("Hello, world!");
```

Dòng này thực hiện toàn bộ công việc trong chương trình nhỏ này: in văn bản ra
màn hình. Có ba chi tiết quan trọng cần lưu ý.

Thứ nhất, `println!` gọi một macro của Rust. Nếu gọi hàm thay thế, nó sẽ được viết là
`println` (không có `!`). Macro trong Rust là cách viết mã để tạo ra
mã, mở rộng cú pháp Rust; chúng ta sẽ thảo luận chi tiết hơn về macro trong
[Chương 20][ch20-macros]<!-- ignore -->. Trước mắt, bạn chỉ cần biết rằng dùng
`!` nghĩa là bạn đang gọi macro thay vì một hàm thông thường, và macro không phải
lúc nào cũng tuân theo các quy tắc giống như hàm.

Thứ hai, bạn thấy chuỗi `"Hello, world!"`. Chúng ta truyền chuỗi này làm đối số
cho `println!`, và chuỗi sẽ được in ra màn hình.

Thứ ba, chúng ta kết thúc dòng bằng dấu chấm phẩy (`;`), cho biết biểu thức này
đã kết thúc và biểu thức tiếp theo có thể bắt đầu. Hầu hết các dòng mã Rust đều
kết thúc bằng dấu chấm phẩy.

<!-- Old headings. Do not remove or links may break. -->
<a id="compiling-and-running-are-separate-steps"></a>

### Biên dịch và thực thi

Bạn vừa chạy một chương trình mới tạo, vậy hãy cùng xem xét từng bước trong
quy trình này.

Trước khi chạy chương trình Rust, bạn phải biên dịch chương trình bằng trình biên dịch Rust.
Để làm vậy, hãy nhập lệnh `rustc` và truyền tên tệp mã nguồn cho lệnh, như sau:

```console
$ rustc main.rs
```

Nếu bạn đã từng làm việc với C hoặc C++, bạn sẽ thấy cách này tương tự như `gcc`
hoặc `clang`. Sau khi biên dịch thành công, Rust sẽ tạo ra một tệp thực thi nhị phân.

Trên Linux, macOS và PowerShell trên Windows, bạn có thể xem tệp thực thi bằng cách
nhập lệnh `ls` trong shell:

```console
$ ls
main  main.rs
```

Trên Linux và macOS, bạn sẽ thấy hai tệp. Với PowerShell trên Windows, bạn sẽ
thấy ba tệp giống như khi dùng CMD. Với CMD trên Windows, bạn sẽ nhập lệnh sau:

```cmd
> dir /B %= the /B option says to only show the file names =%
main.exe
main.pdb
main.rs
```

Danh sách này hiển thị tệp mã nguồn có phần mở rộng _.rs_, tệp thực thi
(_main.exe_ trên Windows, còn trên mọi nền tảng khác là _main_) và, khi dùng
Windows, một tệp chứa thông tin gỡ lỗi có phần mở rộng _.pdb_.
Sau đó, bạn chạy tệp _main_ hoặc _main.exe_ như sau:

```console
$ ./main # or .\main on Windows
```

Nếu _main.rs_ là chương trình “Hello, world!” của bạn, dòng này sẽ in `Hello,
world!` ra terminal.

Nếu quen thuộc hơn với một ngôn ngữ động như Ruby, Python hoặc
JavaScript, có thể bạn chưa quen với việc biên dịch và chạy chương trình như
hai bước riêng biệt. Rust là ngôn ngữ được _biên dịch trước khi chạy_,
nghĩa là bạn có thể biên dịch một chương trình rồi đưa tệp thực thi cho người khác,
và họ có thể chạy chương trình ngay cả khi chưa cài đặt Rust. Nếu bạn đưa cho ai đó một tệp
_.rb_, _.py_ hoặc _.js_, họ cần cài đặt trình triển khai Ruby, Python hoặc JavaScript
(tương ứng). Nhưng với những ngôn ngữ đó, bạn chỉ cần một lệnh để biên dịch và chạy
chương trình. Mọi lựa chọn trong thiết kế ngôn ngữ đều có sự đánh đổi.

Chỉ biên dịch bằng `rustc` là đủ với các chương trình đơn giản, nhưng khi dự án
phát triển, bạn sẽ muốn quản lý mọi tùy chọn và dễ dàng chia sẻ mã của mình.
Tiếp theo, chúng ta sẽ giới thiệu công cụ Cargo, giúp bạn viết các chương trình Rust
dùng trong thực tế.

[troubleshooting]: ch01-01-installation.html#troubleshooting
[devtools]: appendix-04-useful-development-tools.html
[ch20-macros]: ch20-05-macros.html