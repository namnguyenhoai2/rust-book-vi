## Phụ lục B: Toán tử và ký hiệu

Phụ lục này chứa bảng thuật ngữ về cú pháp của Rust, bao gồm các toán tử và
ký hiệu khác xuất hiện độc lập hoặc trong ngữ cảnh của đường dẫn, generic,
ràng buộc trait, macro, thuộc tính, chú thích, tuple và dấu ngoặc.

### Toán tử

Bảng B-1 liệt kê các toán tử trong Rust, ví dụ về cách toán tử xuất hiện trong
ngữ cảnh, phần giải thích ngắn và thông tin cho biết toán tử đó có thể được
nạp chồng hay không. Nếu toán tử có thể được nạp chồng, bảng sẽ liệt kê trait
tương ứng cần dùng để nạp chồng toán tử đó.

<span class="caption">Bảng B-1: Toán tử</span>

| Toán tử                  | Ví dụ                                                 | Giải thích                                                           | Có thể nạp chồng?  |
| ------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------- | -------------- |
| `!`                       | `ident!(...)`, `ident!{...}`, `ident![...]`             | Mở rộng macro                                                       |                |
| `!`                       | `!expr`                                                 | Phủ định bit hoặc logic                                         | `Not`          |
| `!=`                      | `expr != expr`                                          | So sánh không bằng                                                | `PartialEq`    |
| `%`                       | `expr % expr`                                           | Phép lấy phần dư                                                  | `Rem`          |
| `%=`                      | `var %= expr`                                           | Phép lấy phần dư và gán                                   | `RemAssign`    |
| `&`                       | `&expr`, `&mut expr`                                    | Mượn                                                                |                |
| `&`                       | `&type`, `&mut type`, `&'a type`, `&'a mut type`        | Kiểu con trỏ mượn                                                 |                |
| `&`                       | `expr & expr`                                           | AND bit                                                           | `BitAnd`       |
| `&=`                      | `var &= expr`                                           | AND bit và gán                                            | `BitAndAssign` |
| `&&`                      | `expr && expr`                                          | AND logic có đoản mạch                                          |                |
| `*`                       | `expr * expr`                                           | Phép nhân số học                                             | `Mul`          |
| `*=`                      | `var *= expr`                                           | Phép nhân số học và gán                              | `MulAssign`    |
| `*`                       | `*expr`                                                 | Giải tham chiếu                                                           | `Deref`        |
| `*`                       | `*const type`, `*mut type`                              | Con trỏ thô                                                           |                |
| `+`                       | `trait + trait`, `'a + trait`                           | Ràng buộc kiểu phức hợp                                              |                |
| `+`                      | `expr + expr`                                           | Phép cộng số học                                                   | `Add`          |
| `+=`                      | `var += expr`                                           | Phép cộng số học và gán                                    | `AddAssign`    |
| `,`                       | `expr, expr`                                            | Dấu phân cách đối số và phần tử                                        |                |
| `-`                       | `- expr`                                                | Phép phủ định số học                                                   | `Neg`          |
| `-`                       | `expr - expr`                                           | Phép trừ số học                                                | `Sub`          |
| `-=`                      | `var -= expr`                                           | Phép trừ số học và gán                                 | `SubAssign`    |
| `->`                      | `fn(...) -> type`, <code>&vert;...&vert; -> type</code> | Kiểu trả về của hàm và closure                                      |                |
| `.`                       | `expr.ident`                                            | Truy cập trường                                                          |                |
| `.`                       | `expr.ident(expr, ...)`                                 | Gọi phương thức                                                           |                |
| `.`                       | `expr.0`, `expr.1`, vân vân                           | Truy cập chỉ mục tuple                                                        |                |
| `..`                      | `..`, `expr..`, `..expr`, `expr..expr`                  | Literal phạm vi không bao gồm điểm cuối bên phải                                         | `PartialOrd`   |
| `..=`                     | `..=expr`, `expr..=expr`                                | Literal phạm vi bao gồm điểm cuối bên phải                                         | `PartialOrd`   |
| `..`                      | `..expr`                                                | Cú pháp cập nhật literal struct                                          |                |
| `..`                      | `variant(x, ..)`, `struct_type { x, .. }`               | Ràng buộc mẫu “và phần còn lại”                                        |                |
| `...`                     | `expr...expr`                                           | (Đã lỗi thời, hãy dùng `..=` thay thế) Trong một mẫu: mẫu phạm vi bao gồm cả hai đầu | `/`                       | `expr / expr`                                           | Phép chia số học                                                   | `Div`          |
| `/=`                      | `var /= expr`                                           | Phép chia số học và gán                                    | `DivAssign`    |
| `:`                       | `pat: type`, `ident: type`                              | Các ràng buộc                                                           |                |
| `:`                       | `ident: expr`                                           | Trình khởi tạo trường struct                                              |                |
| `:`                       | `'a: loop {...}`                                        | Nhãn vòng lặp                                                            |                |
| `;`                       | `expr;`                                                 | Dấu kết thúc câu lệnh và mục                                         |                |
| `;`                       | `[...; len]`                                            | Một phần của cú pháp mảng kích thước cố định                                       |                |
| `<<`                      | `expr << expr`                                          | Dịch trái                                                            | `Shl`          |
| `<<=`                     | `var <<= expr`                                          | Dịch trái và gán                                             | `ShlAssign`    |
| `<`                       | `expr < expr`                                           | So sánh nhỏ hơn                                                  | `PartialOrd`   |
| `<=`                      | `expr <= expr`                                          | So sánh nhỏ hơn hoặc bằng                                      | `PartialOrd`   |
| `=`                       | `var = expr`, `ident = type`                            | Phép gán/tương đương                                                |                |
| `==`                      | `expr == expr`                                          | So sánh bằng                                                   | `PartialEq`    |
| `=>`                      | `pat => expr`                                           | Một phần của cú pháp nhánh match                                              |                |
| `>`                       | `expr > expr`                                           | So sánh lớn hơn                                                       | `PartialOrd`   |
| `>=`                      | `expr >= expr`                                          | So sánh lớn hơn hoặc bằng                                             | `PartialOrd`   |
| `>>`                      | `expr >> expr`                                          | Dịch phải                                                             | `Shr`          |
| `>>=`                     | `var >>= expr`                                          | Dịch phải và gán                                                      | `ShrAssign`    |
| `@`                       | `ident @ pat`                                           | Liên kết mẫu                                                          |                |
| `^`                       | `expr ^ expr`                                           | XOR theo bit                                                          | `BitXor`       |
| `^=`                      | `var ^= expr`                                           | XOR theo bit và gán                                                   | `BitXorAssign` |
| <code>&vert;</code>       | <code>pat &vert; pat</code>                             | Các lựa chọn mẫu                                                      |                |
| <code>&vert;</code>       | <code>expr &vert; expr</code>                           | OR theo bit                                                           | `BitOr`        |
| <code>&vert;=</code>      | <code>var &vert;= expr</code>                           | OR theo bit và gán                                                    | `BitOrAssign`  |
| <code>&vert;&vert;</code> | <code>expr &vert;&vert; expr</code>                     | OR logic ngắn mạch                                                    |                |
| `?`                       | `expr?`                                                 | Lan truyền lỗi                                                        |                |### Các ký hiệu không phải toán tử

Các bảng sau liệt kê tất cả ký hiệu không hoạt động như toán tử; nghĩa là chúng không hoạt động như lời gọi hàm hoặc phương thức.

Bảng B-2 trình bày các ký hiệu xuất hiện độc lập và hợp lệ ở nhiều vị trí.

<span class="caption">Bảng B-2: Cú pháp độc lập</span>

| Ký hiệu                                                                 | Giải thích                                                            |
| ---------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `'ident`                                                               | lifetime được đặt tên hoặc nhãn vòng lặp                                           |
| Chữ số đứng ngay trước `u8`, `i32`, `f64`, `usize`, v.v.  | Literal số thuộc kiểu cụ thể                                       |
| `"..."`                                                                | Literal chuỗi                                                         |
| `r"..."`, `r#"..."#`, `r##"..."##`, v.v.                          | Literal chuỗi thô; các ký tự escape không được xử lý                    |
| `b"..."`                                                               | Literal chuỗi byte; tạo một mảng byte thay vì một chuỗi  |
| `br"..."`, `br#"..."#`, `br##"..."##`, v.v.                       | Literal chuỗi byte thô; kết hợp giữa literal chuỗi thô và literal chuỗi byte    |
| `'...'`                                                                | Literal ký tự                                                      |
| `b'...'`                                                               | Literal byte ASCII                                                     |
| <code>&vert;...&vert; expr</code>                                      | Closure                                                                |
| `!`                                                                    | Kiểu đáy luôn rỗng dành cho các hàm không trả về                       |
| `_`                                                                    | Khai báo ràng buộc mẫu hình bị “bỏ qua”; cũng được dùng để giúp dễ đọc các literal số nguyên |

Bảng B-3 trình bày các ký hiệu xuất hiện trong ngữ cảnh đường dẫn đi qua hệ phân cấp module đến một mục.

<span class="caption">Bảng B-3: Cú pháp liên quan đến đường dẫn</span>

| Ký hiệu                                  | Giải thích                                                                                                  |
| --------------------------------------- | -------------------------------------------------------------------------------------------------------------|
| `ident::ident`                          | Đường dẫn namespace                                                                                               |
| `::path`                                | Đường dẫn tương đối với gốc crate (tức là đường dẫn tuyệt đối được chỉ định rõ ràng)                                       |
| `self::path`                            | Đường dẫn tương đối với module hiện tại (tức là đường dẫn tương đối được chỉ định rõ ràng)                                   |
| `super::path`                           | Đường dẫn tương đối với module cha của module hiện tại                                                            |
| `type::ident`, `<type as trait>::ident` | Các hằng số, hàm và kiểu liên kết                                                                   |
| `<type>::...`                           | Mục liên kết dành cho một kiểu không thể được đặt tên trực tiếp (ví dụ: `<&T>::...`, `<[T]>::...`, v.v.) |
| `trait::method(...)`                    | Phân biệt lời gọi phương thức bằng cách nêu tên trait định nghĩa phương thức đó                                             |
| `type::method(...)`                     | Phân biệt lời gọi phương thức bằng cách nêu tên kiểu mà phương thức được định nghĩa cho kiểu đó                                       |
| `<type as trait>::method(...)`          | Phân biệt lời gọi phương thức bằng cách nêu tên trait và kiểu                                                    |

Bảng B-4 trình bày các ký hiệu xuất hiện trong ngữ cảnh sử dụng tham số kiểu generic.

<span class="caption">Bảng B-4: Generics</span>

| Ký hiệu                         | Giải thích                                                                                                                                         |
| ------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `path<...>`                    | Chỉ định tham số cho kiểu generic trong một kiểu (ví dụ: `Vec<u8>`)                                                                           |
| `path::<...>`, `method::<...>` | Chỉ định tham số cho kiểu generic, hàm hoặc phương thức trong một biểu thức; thường được gọi là _turbofish_ (ví dụ: `"42".parse::<i32>()`) |
| `fn ident<...> ...`            | Định nghĩa hàm generic                                                                                                                             |
| `struct ident<...> ...`        | Định nghĩa cấu trúc generic                                                                                                                            |
| `enum ident<...> ...`          | Định nghĩa kiểu liệt kê generic                                                                                                                          |
| `impl<...> ...`                | Định nghĩa phần triển khai generic                                                                                                                       |
| `for<...> type`                | Các ràng buộc lifetime có thứ hạng cao hơn                                                                                                                       |
| `type<ident=type>`             | Một kiểu generic trong đó một hoặc nhiều kiểu liên kết có phần gán cụ thể (ví dụ: `Iterator<Item=T>`)                                       |

Bảng B-5 trình bày các ký hiệu xuất hiện trong ngữ cảnh ràng buộc tham số kiểu generic bằng trait bound.

<span class="caption">Bảng B-5: Ràng buộc trait bound</span>

| Ký hiệu                        | Giải thích                                                                                                                                |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `T: U`                        | Tham số generic `T` bị ràng buộc chỉ nhận các kiểu triển khai `U`                                                                              |
| `T: 'a`                       | Kiểu generic `T` phải sống lâu hơn lifetime `'a` (nghĩa là kiểu này không thể chứa gián tiếp bất kỳ tham chiếu nào có lifetime ngắn hơn `'a`) |
| `T: 'static`                  | Kiểu generic `T` không chứa tham chiếu mượn nào ngoài các tham chiếu `'static`                                                                 |
| `'b: 'a`                      | Lifetime generic `'b` phải sống lâu hơn lifetime `'a`                                                                                           |
| `T: ?Sized`                   | Cho phép tham số kiểu generic là kiểu có kích thước động                                                                                |
| `'a + trait`, `trait + trait` | Ràng buộc kiểu kết hợp                                                                                                                   |

Bảng B-6 trình bày các ký hiệu xuất hiện trong ngữ cảnh gọi hoặc định nghĩa macro và chỉ định thuộc tính cho một mục.

<span class="caption">Bảng B-6: Macro và thuộc tính</span>

| Ký hiệu                                      | Giải thích        |
| ------------------------------------------- | ------------------ |
| `#[meta]`                                   | Thuộc tính bên ngoài    |
| `#![meta]`                                  | Thuộc tính bên trong    |
| `$ident`                                    | Phép thay thế macro |
| `$ident:kind`                               | Siêu biến macro |
| `$(...)...`                                 | Phép lặp macro   |
| `ident!(...)`, `ident!{...}`, `ident![...]` | Lời gọi macro   |

Bảng B-7 trình bày các ký hiệu tạo chú thích.

<span class="caption">Bảng B-7: Chú thích</span>

| Ký hiệu     | Giải thích             |
| ---------- | ----------------------- |
| `//`       | Chú thích dòng            |
| `//!`      | Chú thích tài liệu dòng bên trong  |
| `///`      | Chú thích tài liệu dòng bên ngoài  |
| `/*...*/`  | Chú thích khối           |
| `/*!...*/` | Chú thích tài liệu khối bên trong |
| `/**...*/` | Chú thích tài liệu khối bên ngoài |

Bảng B-8 trình bày các ngữ cảnh sử dụng dấu ngoặc đơn.

<span class="caption">Bảng B-8: Dấu ngoặc đơn</span>

| Symbol                   | Explanation                                                                                 |
| ------------------------ | ------------------------------------------------------------------------------------------- |
| `()`                     | Tuple rỗng (còn gọi là unit), dùng cho cả literal và kiểu                                               |
| `(expr)`                 | Biểu thức đặt trong ngoặc                                                                    |
| `(expr,)`                | Biểu thức tuple một phần tử                                                             |
| `(type,)`                | Kiểu tuple một phần tử                                                                   |
| `(expr, ...)`            | Biểu thức tuple                                                                            |
| `(type, ...)`            | Kiểu tuple                                                                                  |
| `expr(expr, ...)`        | Biểu thức gọi hàm; cũng được dùng để khởi tạo các tuple `struct`s và các biến thể tuple `enum` |

Bảng B-9 trình bày các ngữ cảnh sử dụng dấu ngoặc nhọn.

<span class="caption">Bảng B-9: Dấu ngoặc nhọn</span>

| Ngữ cảnh      | Giải thích      |
| ------------ | ---------------- |
| `{...}`      | Biểu thức khối |
| `Type {...}` | Literal struct   |

Bảng B-10 trình bày các ngữ cảnh sử dụng dấu ngoặc vuông.

<span class="caption">Bảng B-10: Dấu ngoặc vuông</span>

| Ngữ cảnh                                            | Giải thích                                                                                                                   |
| -------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `[...]`                                            | Literal mảng                                                                                                                 |
| `[expr; len]`                                      | Literal mảng chứa `len` bản sao của `expr`                                                                               |
| `[type; len]`                                      | Kiểu mảng chứa `len` phần tử của `type`                                                                               |
| `expr[expr]`                                       | Truy cập collection theo chỉ mục; có thể overload (`Index`, `IndexMut`)                                                                       |
| `expr[..]`, `expr[a..]`, `expr[..b]`, `expr[a..b]` | Truy cập collection theo chỉ mục, giả lập thao tác cắt collection bằng cách dùng `Range`, `RangeFrom`, `RangeTo` hoặc `RangeFull` làm “chỉ mục” |