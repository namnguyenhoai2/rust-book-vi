## Package và crate

Những phần đầu tiên của hệ thống module mà chúng ta sẽ tìm hiểu là package và crate.

_Crate_ là lượng mã nhỏ nhất mà trình biên dịch Rust xem xét tại một thời điểm. Ngay cả khi bạn chạy `rustc` thay vì `cargo` và truyền vào một tệp mã nguồn duy nhất (như chúng ta đã làm từ [“Những kiến thức cơ bản về chương trình Rust”][basics]<!-- ignore
--> ở Chương 1), trình biên dịch vẫn xem tệp đó là một crate. Crate có thể chứa các module, và các module có thể được định nghĩa trong những tệp khác được biên dịch cùng với crate, như chúng ta sẽ tìm hiểu trong các phần tiếp theo.

Crate có thể thuộc một trong hai dạng: crate nhị phân hoặc crate thư viện. _Crate nhị phân_ là chương trình bạn có thể biên dịch thành tệp thực thi để chạy, chẳng hạn như chương trình dòng lệnh hoặc máy chủ. Mỗi crate phải có một hàm tên là `main` xác định những gì sẽ xảy ra khi tệp thực thi chạy. Tất cả crate chúng ta đã tạo cho đến nay đều là crate nhị phân.

_Crate thư viện_ không có hàm `main`, và cũng không được biên dịch thành tệp thực thi. Thay vào đó, chúng định nghĩa các chức năng nhằm được nhiều dự án dùng chung. Ví dụ, crate `rand` mà chúng ta đã sử dụng trong [Chương 2][rand]<!-- ignore --> cung cấp chức năng tạo số ngẫu nhiên. Phần lớn thời gian, khi người dùng Rust nói “crate”, họ muốn nói đến crate thư viện và dùng “crate” thay thế cho khái niệm lập trình tổng quát “thư viện”.

_Crate root_ là tệp mã nguồn mà trình biên dịch Rust bắt đầu từ đó, đồng thời tạo thành module gốc của crate (chúng ta sẽ giải thích chi tiết về module trong [“Kiểm soát phạm vi và quyền riêng tư bằng module”][modules]<!-- ignore -->).

_Package_ là một gói gồm một hoặc nhiều crate, cung cấp một tập hợp chức năng. Package chứa tệp _Cargo.toml_ mô tả cách xây dựng các crate đó. Trên thực tế, Cargo là một package chứa crate nhị phân cho công cụ dòng lệnh mà bạn đang dùng để xây dựng mã. Package Cargo cũng chứa một crate thư viện mà crate nhị phân phụ thuộc vào. Các dự án khác có thể phụ thuộc vào crate thư viện Cargo để sử dụng cùng logic mà công cụ dòng lệnh Cargo dùng.

Một package có thể chứa bao nhiêu crate nhị phân tùy thích, nhưng chỉ có thể chứa tối đa một crate thư viện. Một package phải chứa ít nhất một crate, có thể là crate thư viện hoặc crate nhị phân.

Hãy cùng tìm hiểu những gì diễn ra khi tạo một package. Trước tiên, chúng ta nhập lệnh `cargo new my-project`:

```console
$ cargo new my-project
     Created binary (application) `my-project` package
$ ls my-project
Cargo.toml
src
$ ls my-project/src
main.rs
```

Sau khi chạy `cargo new my-project`, chúng ta dùng `ls` để xem Cargo tạo ra những gì. Trong thư mục _my-project_ có tệp _Cargo.toml_, tạo thành một package. Ngoài ra còn có thư mục _src_ chứa _main.rs_. Mở _Cargo.toml_ trong trình soạn thảo văn bản và lưu ý rằng không có đề cập nào đến _src/main.rs_. Cargo tuân theo quy ước rằng _src/main.rs_ là crate root của một crate nhị phân có cùng tên với package. Tương tự, Cargo biết rằng nếu thư mục package chứa _src/lib.rs_ thì package có một crate thư viện cùng tên với package, và _src/lib.rs_ là crate root của crate đó. Cargo truyền các tệp crate root cho `rustc` để xây dựng thư viện hoặc tệp nhị phân.

Ở đây, chúng ta có một package chỉ chứa _src/main.rs_, nghĩa là nó chỉ có một crate nhị phân tên là `my-project`. Nếu package chứa cả _src/main.rs_ và _src/lib.rs_, thì package có hai crate: một crate nhị phân và một crate thư viện, cả hai đều có cùng tên với package. Một package có thể có nhiều crate nhị phân bằng cách đặt các tệp trong thư mục _src/bin_: Mỗi tệp sẽ là một crate nhị phân riêng.

[basics]: ch01-02-hello-world.html#rust-program-basics
[modules]: ch07-02-defining-modules-to-control-scope-and-privacy.html
[rand]: ch02-00-guessing-game-tutorial.html#generating-a-random-number