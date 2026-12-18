## Đọc một tệp

Giờ đây, chúng ta sẽ bổ sung chức năng đọc tệp được chỉ định trong đối số `file_path`. Trước tiên, chúng ta cần một tệp mẫu để thử nghiệm: Ta sẽ dùng một tệp có một đoạn văn ngắn, gồm nhiều dòng và có một số từ lặp lại. Listing 12-3 có một bài thơ của Emily Dickinson rất phù hợp! Tạo một tệp có tên _poem.txt_ ở thư mục gốc của dự án, rồi nhập bài thơ “I’m Nobody! Who are you?”

<Listing number="12-3" file-name="poem.txt" caption="A poem by Emily Dickinson makes a good test case.">

```text
{{#include ../listings/ch12-an-io-project/listing-12-03/poem.txt}}
```

</Listing>

Sau khi đã có nội dung trong tệp, hãy chỉnh sửa _src/main.rs_ và thêm mã để đọc tệp, như minh họa trong Listing 12-4.

<Listing number="12-4" file-name="src/main.rs" caption="Reading the contents of the file specified by the second argument">

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-04/src/main.rs:here}}
```

</Listing>

Trước tiên, chúng ta đưa một phần phù hợp của thư viện chuẩn vào bằng câu lệnh `use`: Ta cần `std::fs` để xử lý tệp.

Trong `main`, câu lệnh mới `fs::read_to_string` nhận `file_path`, mở tệp đó và trả về một giá trị thuộc kiểu `std::io::Result<String>` chứa nội dung của tệp.

Sau đó, chúng ta lại thêm một câu lệnh `println!` tạm thời để in giá trị của `contents` sau khi đọc tệp, nhờ đó có thể kiểm tra xem chương trình có hoạt động đúng cho đến thời điểm này hay không.

Hãy chạy đoạn mã này với một chuỗi bất kỳ làm đối số dòng lệnh thứ nhất (vì chúng ta chưa triển khai phần tìm kiếm) và tệp _poem.txt_ làm đối số thứ hai:

```console
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-04/output.txt}}
```

Tuyệt! Mã đã đọc rồi in nội dung của tệp. Tuy nhiên, đoạn mã này có một vài thiếu sót. Hiện tại, hàm `main` đảm nhiệm nhiều việc: Nhìn chung, các hàm sẽ dễ hiểu và dễ bảo trì hơn nếu mỗi hàm chỉ chịu trách nhiệm cho một ý tưởng. Vấn đề khác là chúng ta chưa xử lý lỗi tốt như có thể. Chương trình vẫn còn nhỏ nên những thiếu sót này chưa phải là vấn đề lớn, nhưng khi chương trình phát triển, việc khắc phục chúng một cách gọn gàng sẽ khó hơn. Khi phát triển chương trình, bạn nên bắt đầu refactor từ sớm vì refactor một lượng mã nhỏ sẽ dễ hơn nhiều. Tiếp theo, chúng ta sẽ làm việc đó.