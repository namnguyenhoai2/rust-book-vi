## Tách các module vào những tệp riêng

Cho đến nay, tất cả ví dụ trong chương này đều định nghĩa nhiều module trong cùng một tệp.
Khi các module trở nên lớn hơn, bạn có thể muốn chuyển định nghĩa của chúng sang một
tệp riêng để dễ điều hướng mã hơn.

Ví dụ, hãy bắt đầu từ mã trong Listing 7-17, nơi có nhiều module nhà hàng. Chúng ta sẽ
tách các module vào những tệp riêng thay vì định nghĩa tất cả module trong tệp crate root.
Trong trường hợp này, tệp crate root là _src/lib.rs_, nhưng quy trình này cũng áp dụng
cho các crate nhị phân có tệp crate root là _src/main.rs_.

Trước tiên, chúng ta sẽ tách module `front_of_house` vào một tệp riêng. Xóa phần mã bên trong
dấu ngoặc nhọn của module `front_of_house`, chỉ giữ lại phần khai báo `mod front_of_house;`, để _src/lib.rs_
chứa mã như trong Listing 7-21. Lưu ý rằng mã sẽ chưa biên dịch được cho đến khi chúng ta tạo
tệp _src/front_of_house.rs_ trong Listing 7-22.

<Listing number="7-21" file-name="src/lib.rs" caption="Declaring the `front_of_house` module whose body will be in *src/front_of_house.rs*">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-21-and-22/src/lib.rs}}
```

</Listing>

Tiếp theo, đặt phần mã nằm trong dấu ngoặc nhọn vào một tệp mới có tên
_src/front_of_house.rs_, như trong Listing 7-22. Trình biên dịch biết cần tìm tệp này
vì nó đã gặp phần khai báo module trong crate root có tên `front_of_house`.

<Listing number="7-22" file-name="src/front_of_house.rs" caption="Definitions inside the `front_of_house` module in *src/front_of_house.rs*">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-21-and-22/src/front_of_house.rs}}
```

</Listing>

Lưu ý rằng bạn chỉ cần tải một tệp bằng khai báo `mod` _một lần_ trong cây
module. Khi trình biên dịch biết tệp là một phần của dự án (và biết mã nằm ở đâu trong cây
module nhờ vị trí bạn đặt câu lệnh `mod`), các tệp khác trong dự án nên tham chiếu đến mã
trong tệp đã tải bằng một đường dẫn đến nơi mã được khai báo, như đã trình bày trong phần
[“Đường dẫn để tham chiếu đến một mục trong cây module”][paths]<!-- ignore -->. Nói cách khác,
`mod` _không_ phải là thao tác “include” mà bạn có thể đã thấy trong các ngôn ngữ lập trình khác.

Tiếp theo, chúng ta sẽ tách module `hosting` vào một tệp riêng. Quy trình này hơi
khác vì `hosting` là module con của `front_of_house`, chứ không phải của module
gốc. Chúng ta sẽ đặt tệp của `hosting` trong một thư mục mới có tên theo các module tổ tiên
của nó trong cây module; trong trường hợp này là _src/front_of_house_.

Để bắt đầu chuyển `hosting`, chúng ta thay đổi _src/front_of_house.rs_ để tệp này chỉ chứa
phần khai báo module `hosting`:

<Listing file-name="src/front_of_house.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/no-listing-02-extracting-hosting/src/front_of_house.rs}}
```

</Listing>

Sau đó, chúng ta tạo thư mục _src/front_of_house_ và tệp _hosting.rs_ để
chứa các định nghĩa trong module `hosting`:

<Listing file-name="src/front_of_house/hosting.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/no-listing-02-extracting-hosting/src/front_of_house/hosting.rs}}
```

</Listing>

Nếu thay vào đó chúng ta đặt _hosting.rs_ trong thư mục _src_, trình biên dịch sẽ
mong đợi mã trong _hosting.rs_ nằm trong một module `hosting` được khai báo ở crate
root, chứ không phải là module con của module `front_of_house`. Các quy tắc của trình biên dịch về
việc cần kiểm tra tệp nào để tìm mã của từng module khiến cấu trúc thư mục và tệp khớp với
cây module hơn.

> ### Các đường dẫn tệp thay thế
>
> Cho đến nay, chúng ta đã tìm hiểu các đường dẫn tệp theo cách thông dụng nhất mà trình biên dịch Rust sử dụng,
> nhưng Rust cũng hỗ trợ một kiểu đường dẫn tệp cũ hơn. Với một module có tên
> `front_of_house` được khai báo trong crate root, trình biên dịch sẽ tìm mã của
> module trong:
>
> - _src/front_of_house.rs_ (cách chúng ta đã tìm hiểu)
> - _src/front_of_house/mod.rs_ (kiểu cũ, vẫn được hỗ trợ)
>
> Với một module có tên `hosting` là module con của `front_of_house`, trình biên dịch sẽ
> tìm mã của module trong:
>
> - _src/front_of_house/hosting.rs_ (cách chúng ta đã tìm hiểu)
> - _src/front_of_house/hosting/mod.rs_ (kiểu cũ, vẫn được hỗ trợ)
>
> Nếu bạn dùng cả hai kiểu cho cùng một module, trình biên dịch sẽ báo lỗi.
> Có thể kết hợp cả hai kiểu cho các module khác nhau trong cùng một dự án, nhưng điều này
> có thể gây khó hiểu cho những người điều hướng dự án của bạn.
>
> Nhược điểm chính của kiểu dùng các tệp có tên _mod.rs_ là dự án của bạn có thể có
> nhiều tệp cùng tên _mod.rs_, khiến mọi thứ trở nên khó hiểu khi bạn mở chúng cùng lúc
> trong trình soạn thảo.

Chúng ta đã chuyển mã của từng module sang một tệp riêng, còn cây module vẫn giữ nguyên.
Các lời gọi hàm trong `eat_at_restaurant` vẫn hoạt động mà không cần sửa đổi gì,
dù các định nghĩa nằm trong những tệp khác nhau. Kỹ thuật này cho phép bạn chuyển các module
sang tệp mới khi chúng ngày càng lớn.

Lưu ý rằng câu lệnh `pub use crate::front_of_house::hosting` trong
_src/lib.rs_ cũng không thay đổi, và `use` cũng không ảnh hưởng đến việc tệp nào
được biên dịch như một phần của crate. Từ khóa `mod` khai báo các module, còn Rust
tìm mã thuộc module đó trong một tệp có cùng tên với module.

## Tóm tắt

Rust cho phép bạn chia một package thành nhiều crate và chia một crate thành các module,
để bạn có thể tham chiếu đến các mục được định nghĩa trong module này từ module khác. Bạn có thể
làm điều này bằng cách chỉ định đường dẫn tuyệt đối hoặc tương đối. Có thể đưa các đường dẫn này
vào phạm vi với câu lệnh `use`, nhờ đó bạn có thể dùng đường dẫn ngắn hơn khi
sử dụng một mục nhiều lần trong phạm vi đó. Mã trong module mặc định là private, nhưng bạn
có thể công khai các định nghĩa bằng cách thêm từ khóa `pub`.

Trong chương tiếp theo, chúng ta sẽ tìm hiểu một số cấu trúc dữ liệu collection trong thư viện
chuẩn mà bạn có thể dùng trong mã được tổ chức gọn gàng.

[paths]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html