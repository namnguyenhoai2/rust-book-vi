<!-- Old headings. Do not remove or links may break. -->

<a id="defining-modules-to-control-scope-and-privacy"></a>

## Kiểm soát phạm vi và quyền riêng tư bằng module

Trong phần này, chúng ta sẽ nói về module và các phần khác của hệ thống module,
cụ thể là _đường dẫn_ (path), cho phép bạn đặt tên cho các mục; từ khóa `use` đưa một
đường dẫn vào phạm vi; và từ khóa `pub` để công khai các mục. Chúng ta cũng sẽ thảo luận về
từ khóa `as`, các package bên ngoài và toán tử glob.

### Tóm tắt nhanh về module

Trước khi tìm hiểu chi tiết về module và đường dẫn, dưới đây là phần tham
khảo nhanh về cách module, đường dẫn, từ khóa `use` và từ khóa `pub` hoạt động
trong trình biên dịch, cũng như cách hầu hết lập trình viên tổ chức mã. Chúng ta sẽ
đi qua các ví dụ về từng quy tắc này trong suốt chương, nhưng đây là nơi hữu ích
để xem lại cách module hoạt động.

- **Bắt đầu từ crate root**: Khi biên dịch một crate, trước tiên trình biên dịch
  tìm mã cần biên dịch trong tệp crate root (thường là _src/lib.rs_ đối với crate
  thư viện và _src/main.rs_ đối với crate nhị phân).
- **Khai báo module**: Trong tệp crate root, bạn có thể khai báo module mới;
  chẳng hạn, giả sử bạn khai báo module “garden” bằng `mod garden;`. Trình biên dịch sẽ tìm
  mã của module ở các vị trí sau:
  - Viết trực tiếp bên trong cặp ngoặc nhọn thay cho dấu chấm phẩy sau `mod
    garden`
  - Trong tệp _src/garden.rs_
  - Trong tệp _src/garden/mod.rs_
- **Khai báo submodule**: Trong bất kỳ tệp nào không phải crate root, bạn có thể
  khai báo submodule. Ví dụ, bạn có thể khai báo `mod vegetables;` trong
  _src/garden.rs_. Trình biên dịch sẽ tìm mã của submodule trong thư mục được đặt
  tên theo module cha, ở các vị trí sau:
  - Viết trực tiếp sau `mod vegetables`, bên trong cặp ngoặc nhọn thay
    cho dấu chấm phẩy
  - Trong tệp _src/garden/vegetables.rs_
  - Trong tệp _src/garden/vegetables/mod.rs_
- **Đường dẫn đến mã trong module**: Khi một module đã là một phần của crate, bạn có thể
  tham chiếu đến mã trong module đó từ bất kỳ đâu trong cùng crate, miễn là
  các quy tắc quyền riêng tư cho phép, bằng cách sử dụng đường dẫn đến mã. Ví dụ,
  một kiểu `Asparagus` trong module garden vegetables sẽ nằm tại
  `crate::garden::vegetables::Asparagus`.
- **Riêng tư và công khai**: Theo mặc định, mã bên trong một module là riêng tư đối với các
  module cha của nó. Để công khai một module, hãy khai báo module đó bằng `pub mod`
  thay vì `mod`. Để các mục bên trong một module công khai cũng được công khai, hãy dùng
  `pub` trước khai báo của chúng.
- **Từ khóa `use`**: Trong một phạm vi, từ khóa `use` tạo lối tắt đến
  các mục để tránh lặp lại những đường dẫn dài. Trong bất kỳ phạm vi nào có thể tham chiếu đến
  `crate::garden::vegetables::Asparagus`, bạn có thể tạo lối tắt bằng `use
  crate::garden::vegetables::Asparagus;`, và từ đó trở đi, bạn chỉ cần viết
  `Asparagus` để sử dụng kiểu đó trong phạm vi.

Ở đây, chúng ta tạo một crate nhị phân có tên `backyard` để minh họa các quy tắc này.
Thư mục của crate, cũng có tên _backyard_, chứa các tệp và thư mục sau:

```text
backyard
├── Cargo.lock
├── Cargo.toml
└── src
    ├── garden
    │   └── vegetables.rs
    ├── garden.rs
    └── main.rs
```

Trong trường hợp này, tệp crate root là _src/main.rs_, và nội dung của tệp là:

<Listing file-name="src/main.rs">

```rust,noplayground,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/quick-reference-example/src/main.rs}}
```

</Listing>

Dòng `pub mod garden;` cho trình biên dịch biết cần đưa vào mã tìm thấy trong
_src/garden.rs_, có nội dung như sau:

<Listing file-name="src/garden.rs">

```rust,noplayground,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/quick-reference-example/src/garden.rs}}
```

</Listing>

Ở đây, `pub mod vegetables;` có nghĩa là mã trong _src/garden/vegetables.rs_ cũng được
đưa vào. Mã đó là:

```rust,noplayground,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/quick-reference-example/src/garden/vegetables.rs}}
```

Bây giờ, hãy tìm hiểu chi tiết các quy tắc này và xem chúng hoạt động như thế nào!

### Nhóm mã liên quan trong module

_Module_ cho phép chúng ta tổ chức mã trong một crate để dễ đọc và dễ tái sử dụng.
Module cũng cho phép chúng ta kiểm soát _quyền riêng tư_ của các mục, vì theo mặc định, mã bên trong
module là riêng tư. Các mục riêng tư là chi tiết triển khai nội bộ
không thể sử dụng từ bên ngoài. Chúng ta có thể chọn công khai module và các mục
bên trong, để mã bên ngoài có thể sử dụng và phụ thuộc vào chúng.

Ví dụ, hãy viết một crate thư viện cung cấp chức năng của một nhà hàng. Chúng ta sẽ định nghĩa
chữ ký của các hàm nhưng để trống phần thân, nhằm tập trung vào cách tổ chức mã
thay vì triển khai một nhà hàng.

Trong ngành nhà hàng, một số khu vực được gọi là khu vực phục vụ khách, còn những khu vực khác là khu vực hậu cần. _Khu vực phục vụ khách_ là nơi có khách hàng;
nơi này bao gồm khu vực nhân viên đón tiếp xếp chỗ cho khách, nhân viên phục vụ nhận món gọi
và thanh toán, cùng nhân viên pha chế đồ uống. _Khu vực hậu cần_ là nơi đầu bếp và phụ bếp làm việc trong bếp, nhân viên rửa bát dọn dẹp, còn quản lý làm công việc hành chính.

Để cấu trúc crate theo cách này, chúng ta có thể sắp xếp các hàm thành những module lồng nhau.
Tạo một thư viện mới có tên `restaurant` bằng cách chạy `cargo new
restaurant --lib`. Sau đó, nhập mã trong Liệt kê 7-1 vào _src/lib.rs_ để
định nghĩa một số module và chữ ký hàm; phần mã này là khu vực phục vụ khách.

<Listing number="7-1" file-name="src/lib.rs" caption="A `front_of_house` module containing other modules that then contain functions">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-01/src/lib.rs}}
```

</Listing>

Chúng ta định nghĩa một module bằng từ khóa `mod`, theo sau là tên module
(trong trường hợp này là `front_of_house`). Phần thân của module nằm bên trong cặp ngoặc nhọn.
Bên trong module, chúng ta có thể đặt các module khác, như hai module
`hosting` và `serving` trong ví dụ này. Module cũng có thể chứa định nghĩa của các
mục khác, chẳng hạn như struct, enum, hằng số, trait và, như trong Liệt kê 7-1,
hàm.

Bằng cách sử dụng module, chúng ta có thể nhóm các định nghĩa liên quan lại với nhau và đặt tên
cho mối liên hệ giữa chúng. Lập trình viên sử dụng mã này có thể duyệt mã theo
nhóm thay vì phải đọc qua tất cả các định nghĩa, nhờ đó dễ tìm thấy những định nghĩa
phù hợp với nhu cầu của họ hơn. Lập trình viên bổ sung chức năng mới vào mã này
sẽ biết nên đặt mã ở đâu để giữ cho chương trình được tổ chức tốt.

Trước đó, chúng ta đã nói rằng _src/main.rs_ và _src/lib.rs_ được gọi là _crate
root_. Sở dĩ có tên gọi này là vì nội dung của một trong hai tệp này tạo thành một module có tên
`crate` ở gốc của cấu trúc module trong crate, được gọi là _cây module_.

Liệt kê 7-2 cho thấy cây module của cấu trúc trong Liệt kê 7-1.

<Listing number="7-2" caption="The module tree for the code in Listing 7-1">

```text
crate
 └── front_of_house
     ├── hosting
     │   ├── add_to_waitlist
     │   └── seat_at_table
     └── serving
         ├── take_order
         ├── serve_order
         └── take_payment
```

</Listing>

Cây này cho thấy một số module lồng bên trong các module khác; ví dụ,
`hosting` lồng bên trong `front_of_house`. Cây cũng cho thấy một số module
là _module ngang hàng_, nghĩa là chúng được định nghĩa trong cùng một module; `hosting` và
`serving` là các module ngang hàng được định nghĩa bên trong `front_of_house`. Nếu module A
nằm trong module B, ta nói module A là _module con_ của module B và
module B là _module cha_ của module A. Lưu ý rằng toàn bộ cây module
được bắt nguồn từ module ẩn có tên `crate`.

Cây module có thể khiến bạn liên tưởng đến cây thư mục trong hệ thống tệp trên
máy tính; đây là một phép so sánh rất phù hợp! Cũng như thư mục trong hệ thống tệp,
bạn dùng module để tổ chức mã. Và cũng như các tệp trong một thư mục, chúng ta
cần có cách tìm các module của mình.