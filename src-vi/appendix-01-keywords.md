## Phụ lục A: Từ khóa

Các danh sách sau đây gồm những từ khóa được dành riêng cho mục đích sử dụng hiện tại hoặc trong tương lai của ngôn ngữ Rust. Vì vậy, chúng không thể được dùng làm định danh (ngoại trừ dưới dạng định danh thô, như chúng ta sẽ thảo luận trong phần [“Định danh thô”][raw-identifiers]<!-- ignore -->). _Định danh_ là tên của hàm, biến, tham số, trường của struct, module, crate, hằng số, macro, giá trị static, thuộc tính, kiểu, trait hoặc vòng đời.

[raw-identifiers]: #raw-identifiers

### Từ khóa hiện đang được sử dụng

Sau đây là danh sách các từ khóa hiện đang được sử dụng cùng chức năng của chúng.

- **`as`**: Thực hiện ép kiểu nguyên thủy, phân định trait cụ thể chứa một mục hoặc đổi tên các mục trong câu lệnh `use`.
- **`async`**: Trả về một `Future` thay vì chặn thread hiện tại.
- **`await`**: Tạm dừng thực thi cho đến khi có kết quả của một `Future`.
- **`break`**: Thoát khỏi vòng lặp ngay lập tức.
- **`const`**: Định nghĩa các mục hằng hoặc con trỏ thô hằng.
- **`continue`**: Tiếp tục lần lặp tiếp theo của vòng lặp.
- **`crate`**: Trong đường dẫn module, tham chiếu đến crate gốc.
- **`dyn`**: Điều phối động đến một đối tượng trait.
- **`else`**: Phương án dự phòng cho các cấu trúc điều khiển luồng `if` và `if let`.
- **`enum`**: Định nghĩa một enum.
- **`extern`**: Liên kết một hàm hoặc biến bên ngoài.
- **`false`**: Literal giá trị boolean false.
- **`fn`**: Định nghĩa một hàm hoặc kiểu con trỏ hàm.
- **`for`**: Lặp qua các mục của một iterator, triển khai một trait hoặc chỉ định vòng đời có thứ hạng cao hơn.
- **`if`**: Rẽ nhánh dựa trên kết quả của biểu thức điều kiện.
- **`impl`**: Triển khai chức năng vốn có hoặc chức năng của trait.
- **`in`**: Một phần của cú pháp vòng lặp `for`.
- **`let`**: Gán một biến.
- **`loop`**: Lặp vô điều kiện.
- **`match`**: Đối chiếu một giá trị với các mẫu.
- **`mod`**: Định nghĩa một module.
- **`move`**: Khiến closure nhận quyền sở hữu tất cả các giá trị được capture.
- **`mut`**: Biểu thị tính khả biến trong tham chiếu, con trỏ thô hoặc liên kết mẫu.
- **`pub`**: Biểu thị khả năng hiển thị công khai trong các trường của struct, khối `impl` hoặc module.
- **`ref`**: Liên kết bằng tham chiếu.
- **`return`**: Trả về từ hàm.
- **`Self`**: Bí danh kiểu cho kiểu mà chúng ta đang định nghĩa hoặc triển khai.
- **`self`**: Đối tượng của phương thức hoặc module hiện tại.
- **`static`**: Biến toàn cục hoặc vòng đời kéo dài trong toàn bộ thời gian thực thi chương trình.
- **`struct`**: Định nghĩa một struct.
- **`super`**: Module cha của module hiện tại.
- **`trait`**: Định nghĩa một trait.
- **`true`**: Literal giá trị boolean true.
- **`type`**: Định nghĩa bí danh kiểu hoặc kiểu liên kết.
- **`union`**: Định nghĩa một [union][union]<!-- ignore -->; chỉ là từ khóa khi được dùng trong khai báo union.
- **`unsafe`**: Biểu thị mã, hàm, trait hoặc phần triển khai không an toàn.
- **`use`**: Đưa các ký hiệu vào phạm vi.
- **`where`**: Biểu thị các mệnh đề ràng buộc một kiểu.
- **`while`**: Lặp có điều kiện dựa trên kết quả của một biểu thức.

[union]: ../reference/items/unions.html

### Từ khóa được dành riêng cho tương lai

Các từ khóa sau đây hiện chưa có chức năng nào, nhưng được Rust dành riêng để có thể sử dụng trong tương lai:

- `abstract`
- `become`
- `box`
- `do`
- `final`
- `gen`
- `macro`
- `override`
- `priv`
- `try`
- `typeof`
- `unsized`
- `virtual`
- `yield`

### Định danh thô

_Định danh thô_ là cú pháp cho phép bạn dùng từ khóa ở những vị trí mà bình thường từ khóa không được phép xuất hiện. Bạn tạo định danh thô bằng cách thêm tiền tố `r#` trước từ khóa.

Ví dụ, `match` là một từ khóa. Nếu bạn thử biên dịch hàm sau, trong đó dùng `match` làm tên hàm:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore,does_not_compile
fn match(needle: &str, haystack: &str) -> bool {
    haystack.contains(needle)
}
```

bạn sẽ nhận được lỗi sau:

```text
error: expected identifier, found keyword `match`
 --> src/main.rs:4:4
  |
4 | fn match(needle: &str, haystack: &str) -> bool {
  |    ^^^^^ expected identifier, found keyword
```

Lỗi cho thấy bạn không thể dùng từ khóa `match` làm định danh hàm. Để dùng `match` làm tên hàm, bạn cần dùng cú pháp định danh thô như sau:

<span class="filename">Filename: src/main.rs</span>

```rust
fn r#match(needle: &str, haystack: &str) -> bool {
    haystack.contains(needle)
}

fn main() {
    assert!(r#match("foo", "foobar"));
}
```

Đoạn mã này sẽ biên dịch mà không có lỗi. Hãy lưu ý tiền tố `r#` trong tên hàm ở phần định nghĩa cũng như tại nơi hàm được gọi trong `main`.

Định danh thô cho phép bạn dùng bất kỳ từ nào mình chọn làm định danh, ngay cả khi từ đó là một từ khóa dành riêng. Điều này giúp chúng ta tự do hơn trong việc chọn tên định danh, đồng thời cho phép tích hợp với các chương trình được viết bằng một ngôn ngữ mà những từ này không phải là từ khóa. Ngoài ra, định danh thô cho phép bạn dùng các thư viện được viết bằng một phiên bản Rust edition khác với phiên bản mà crate của bạn sử dụng. Ví dụ, `try` không phải là từ khóa trong edition 2015, nhưng lại là từ khóa trong các edition 2018, 2021 và 2024. Nếu bạn phụ thuộc vào một thư viện được viết bằng edition 2015 và có hàm `try`, bạn sẽ cần dùng cú pháp định danh thô, cụ thể là `r#try`, để gọi hàm đó trong mã của mình ở các edition mới hơn. Xem [Phụ lục E][appendix-e]<!-- ignore --> để biết thêm thông tin về các edition.

[appendix-e]: appendix-05-editions.html