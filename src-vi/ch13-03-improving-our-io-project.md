## Cải thiện dự án I/O

Với kiến thức mới về iterator, chúng ta có thể cải thiện dự án I/O trong
Chương 12 bằng cách dùng iterator để làm cho một số đoạn mã rõ ràng và súc tích
hơn. Hãy cùng xem iterator có thể cải thiện cách triển khai hàm
`Config::build` và hàm `search` như thế nào.

### Loại bỏ một `clone` bằng iterator

Trong Listing 12-6, chúng ta đã thêm mã lấy một lát cắt gồm các giá trị
`String` và tạo một thực thể của struct `Config` bằng cách truy cập
các phần tử trong lát cắt theo chỉ mục rồi sao chép chúng, nhờ vậy struct
`Config` có thể sở hữu các giá trị đó. Trong Listing 13-17,
chúng ta đã đưa lại phần triển khai hàm `Config::build` như trong
Listing 12-23.

<Listing number="13-17" file-name="src/main.rs" caption="Reproduction of the `Config::build` function from Listing 12-23">

```rust,ignore
{{#rustdoc_include ../listings/ch13-functional-features/listing-12-23-reproduced/src/main.rs:ch13}}
```

</Listing>

Khi ấy, chúng ta đã nói rằng bạn chưa cần lo lắng về các lời gọi
`clone` kém hiệu quả vì sau này chúng ta sẽ loại bỏ chúng. Thời điểm đó
đã đến!

Ở đây chúng ta cần `clone` vì tham số `args` là một lát cắt chứa các phần tử
`String`, nhưng hàm `build` không sở hữu `args`. Để trả về quyền sở hữu một
thực thể `Config`, chúng ta phải sao chép các giá trị từ các trường
`query` và `file_path` của `Config` để thực thể `Config` có thể sở hữu
các giá trị đó.

Với kiến thức mới về iterator, chúng ta có thể thay đổi hàm `build` để
nhận quyền sở hữu một iterator làm đối số thay vì mượn một lát cắt.
Chúng ta sẽ dùng các chức năng của iterator thay cho đoạn mã kiểm tra độ dài
lát cắt và truy cập các vị trí cụ thể theo chỉ mục. Cách này sẽ làm rõ việc
hàm `Config::build` đang thực hiện, vì iterator sẽ truy cập các giá trị.

Khi `Config::build` nhận quyền sở hữu iterator và không còn dùng các thao tác
truy cập theo chỉ mục để mượn giá trị, chúng ta có thể chuyển các giá trị
`String` từ iterator vào `Config` thay vì gọi `clone` và cấp phát
bộ nhớ mới.

#### Dùng trực tiếp iterator được trả về

Mở tệp _src/main.rs_ trong dự án I/O của bạn. Tệp này sẽ có nội dung như sau:

<span class="filename">Tên tệp: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch13-functional-features/listing-12-24-reproduced/src/main.rs:ch13}}
```

Trước tiên, chúng ta sẽ sửa phần đầu của hàm `main` trong Listing
12-24 thành đoạn mã trong Listing 13-18, lần này sử dụng iterator. Đoạn mã này
sẽ chưa biên dịch được cho đến khi chúng ta cập nhật cả `Config::build`.

<Listing number="13-18" file-name="src/main.rs" caption="Passing the return value of `env::args` to `Config::build`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-18/src/main.rs:here}}
```

</Listing>

Hàm `env::args` trả về một iterator! Thay vì thu thập các giá trị của
iterator vào một vector rồi truyền một lát cắt cho `Config::build`, giờ đây
chúng ta truyền trực tiếp quyền sở hữu iterator được trả về từ
`env::args` cho `Config::build`.

Tiếp theo, chúng ta cần cập nhật định nghĩa của `Config::build`. Hãy sửa chữ ký
của `Config::build` như trong Listing 13-19. Đoạn mã này vẫn chưa biên dịch được,
vì chúng ta cần cập nhật phần thân hàm.

<Listing number="13-19" file-name="src/main.rs" caption="Updating the signature of `Config::build` to expect an iterator">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-19/src/main.rs:here}}
```

</Listing>

Tài liệu thư viện chuẩn của hàm `env::args` cho biết kiểu iterator mà hàm
trả về là `std::env::Args`, kiểu này triển khai trait
`Iterator` và trả về các giá trị `String`.

Chúng ta đã cập nhật chữ ký của hàm `Config::build` để tham số
`args` có kiểu tổng quát với các ràng buộc trait `impl Iterator<Item =
String>` instead of `&[String]`. This usage of the `impl Trait`. Cú pháp này mà chúng ta đã thảo luận trong phần
[“Dùng trait làm tham số”][impl-trait]<!-- ignore -->
ở Chương 10 có nghĩa là `args` có thể là bất kỳ kiểu nào triển khai trait
`Iterator` và trả về các phần tử `String`.

Vì chúng ta nhận quyền sở hữu `args` và sẽ sửa đổi `args` bằng cách
lặp qua nó, ta có thể thêm từ khóa `mut` vào phần khai báo tham số
`args` để tham số này có thể thay đổi.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-iterator-trait-methods-instead-of-indexing"></a>

#### Dùng các phương thức của trait `Iterator`

Tiếp theo, chúng ta sẽ sửa phần thân của `Config::build`. Vì `args` triển khai
trait `Iterator`, ta biết rằng có thể gọi phương thức `next` trên nó! Listing 13-20
cập nhật mã trong Listing 12-23 để dùng phương thức `next`.

<Listing number="13-20" file-name="src/main.rs" caption="Changing the body of `Config::build` to use iterator methods">

```rust,ignore,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-20/src/main.rs:here}}
```

</Listing>

Hãy nhớ rằng giá trị đầu tiên trong giá trị trả về của `env::args` là tên
chương trình. Chúng ta muốn bỏ qua giá trị đó để lấy giá trị tiếp theo, vì vậy
trước tiên ta gọi `next` và không làm gì với giá trị trả về. Sau đó, ta gọi
`next` để lấy giá trị cần đưa vào trường `query` của
`Config`. Nếu `next` trả về `Some`, ta dùng `match` để lấy
giá trị. Nếu nó trả về `None`, nghĩa là không có đủ đối số, nên ta
thoát sớm và trả về giá trị `Err`. Ta làm tương tự với giá trị
`file_path`.

<!-- Old headings. Do not remove or links may break. -->

<a id="making-code-clearer-with-iterator-adapters"></a>

### Làm rõ mã bằng các iterator adapter

Chúng ta cũng có thể tận dụng iterator trong hàm `search` của dự án I/O.
Hàm này được trình bày lại ở đây trong Listing 13-21, giống như trong Listing 12-19.

<Listing number="13-21" file-name="src/lib.rs" caption="The implementation of the `search` function from Listing 12-19">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-19/src/lib.rs:ch13}}
```

</Listing>

Chúng ta có thể viết đoạn mã này súc tích hơn bằng các phương thức iterator adapter.
Cách này cũng giúp tránh phải dùng một vector `results` trung gian có thể thay đổi.
Phong cách lập trình hàm ưu tiên giảm thiểu trạng thái có thể thay đổi để mã
rõ ràng hơn. Loại bỏ trạng thái có thể thay đổi có thể giúp chúng ta cải tiến
trong tương lai để việc tìm kiếm diễn ra song song, vì khi đó ta không cần quản lý
việc truy cập đồng thời vào vector `results`. Listing 13-22 cho thấy thay đổi này.

<Listing number="13-22" file-name="src/lib.rs" caption="Using iterator adapter methods in the implementation of the `search` function">

```rust,ignore
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-22/src/lib.rs:here}}
```

</Listing>

Hãy nhớ rằng mục đích của hàm `search` là trả về tất cả các dòng trong
`contents` có chứa `query`. Tương tự ví dụ `filter` trong Listing
13-16, đoạn mã này dùng adapter `filter` để chỉ giữ lại những dòng mà
`line.contains(query)` trả về `true`. Sau đó, ta thu thập các dòng khớp vào
một vector khác bằng `collect`. Đơn giản hơn nhiều! Bạn có thể thực hiện thay đổi
tương tự để dùng các phương thức iterator trong hàm `search_case_insensitive`.

Để cải tiến thêm, hãy trả về một iterator từ hàm `search` bằng cách
xóa lời gọi `collect` và đổi kiểu trả về thành `impl
Iterator<Item = &'a str>`, để hàm trở thành một iterator adapter.
Lưu ý rằng bạn cũng cần cập nhật các bài kiểm thử! Hãy dùng công cụ
`minigrep` để tìm kiếm trong một tệp lớn trước và sau khi thực hiện thay đổi
này, nhằm quan sát sự khác biệt về hành vi. Trước khi thay đổi, chương trình
sẽ không in ra kết quả nào cho đến khi thu thập được tất cả kết quả; sau khi
thay đổi, kết quả sẽ được in ra ngay khi tìm thấy từng dòng khớp, vì vòng lặp
`for` trong hàm `run` có thể tận dụng tính lazy của iterator.

<!-- Old headings. Do not remove or links may break. -->

<a id="choosing-between-loops-or-iterators"></a>

### Chọn giữa vòng lặp và iterator

Câu hỏi tiếp theo hợp lý là bạn nên chọn phong cách nào trong mã của mình và
vì sao: cách triển khai ban đầu trong Listing 13-21 hay phiên bản dùng
iterator trong Listing 13-22 (giả sử chúng ta thu thập tất cả kết quả trước
khi trả về, thay vì trả về iterator). Hầu hết lập trình viên Rust thích dùng
phong cách iterator hơn. Ban đầu, cách này hơi khó nắm bắt, nhưng một khi đã
quen với các iterator adapter khác nhau và chức năng của chúng, bạn sẽ thấy
iterator dễ hiểu hơn. Thay vì loay hoay với các đoạn mã vòng lặp và tạo vector
mới, mã nguồn tập trung vào mục tiêu tổng quát của vòng lặp. Cách này trừu tượng
hóa một số đoạn mã thường gặp, giúp dễ nhận ra những điểm riêng của đoạn mã,
chẳng hạn như điều kiện lọc mà mỗi phần tử trong iterator phải thỏa mãn.

Nhưng hai cách triển khai này có thực sự tương đương không? Có thể trực giác
khiến bạn nghĩ rằng vòng lặp ở mức thấp hơn sẽ chạy nhanh hơn. Hãy cùng bàn về
hiệu năng.

[impl-trait]: ch10-02-traits.html#traits-as-parameters