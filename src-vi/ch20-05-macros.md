## Macro

Chúng ta đã sử dụng các macro như `println!` trong suốt cuốn sách này, nhưng chưa tìm hiểu đầy đủ macro là gì và hoạt động như thế nào. Thuật ngữ _macro_ chỉ một nhóm tính năng trong Rust—macro khai báo với `macro_rules!` và ba loại macro thủ tục:

- Macro `#[derive]` tùy chỉnh, dùng để chỉ định mã được thêm bằng thuộc tính `derive` trên các struct và enum
- Macro dạng thuộc tính, dùng để định nghĩa các thuộc tính tùy chỉnh có thể áp dụng cho mọi item
- Macro dạng hàm, trông giống lời gọi hàm nhưng hoạt động trên các token được chỉ định làm đối số

Chúng ta sẽ lần lượt tìm hiểu từng loại, nhưng trước tiên, hãy xem tại sao ta cần macro khi đã có hàm.

### Sự khác nhau giữa macro và hàm

Về cơ bản, macro là cách viết mã để tạo ra mã khác, một kỹ thuật được gọi là _metaprogramming_. Trong Phụ lục C, chúng ta sẽ tìm hiểu thuộc tính `derive`, thuộc tính này tạo ra phần triển khai cho nhiều trait khác nhau. Chúng ta cũng đã sử dụng các macro `println!` và `vec!` trong suốt cuốn sách. Tất cả các macro này đều _mở rộng_ để tạo ra nhiều mã hơn phần mã bạn viết thủ công.

Metaprogramming hữu ích vì giúp giảm lượng mã bạn phải viết và bảo trì, đây cũng là một trong những vai trò của hàm. Tuy nhiên, macro còn có một số khả năng mà hàm không có.

Chữ ký hàm phải khai báo số lượng và kiểu của các tham số mà hàm nhận vào. Ngược lại, macro có thể nhận số lượng tham số thay đổi: Ta có thể gọi `println!("hello")` với một đối số hoặc `println!("hello {}", name)` với hai đối số. Ngoài ra, macro được mở rộng trước khi compiler diễn giải ý nghĩa của mã, vì vậy macro có thể, chẳng hạn, triển khai một trait cho một kiểu nhất định. Hàm không thể làm được điều đó vì hàm được gọi ở runtime, còn trait cần được triển khai ở compile time.

Nhược điểm của việc triển khai macro thay vì hàm là định nghĩa macro phức tạp hơn định nghĩa hàm, bởi bạn đang viết mã Rust để tạo ra mã Rust. Do có lớp gián tiếp này, định nghĩa macro thường khó đọc, hiểu và bảo trì hơn định nghĩa hàm.

Một khác biệt quan trọng khác giữa macro và hàm là bạn phải định nghĩa macro hoặc đưa macro vào phạm vi trước khi gọi chúng trong một file, trong khi bạn có thể định nghĩa hàm ở bất cứ đâu và gọi hàm ở bất cứ đâu.

<!-- Các tiêu đề cũ. Đừng xóa, nếu không các liên kết có thể bị hỏng. -->

<a id="declarative-macros-with-macro_rules-for-general-metaprogramming"></a>

### Macro khai báo cho metaprogramming tổng quát

Loại macro được sử dụng rộng rãi nhất trong Rust là _macro khai báo_. Đôi khi chúng còn được gọi là “macro bằng ví dụ”, “macro `macro_rules!`” hoặc đơn giản là “macro”. Về cốt lõi, macro khai báo cho phép bạn viết thứ gì đó tương tự như một biểu thức `match` trong Rust. Như đã đề cập ở Chương 6, biểu thức `match` là cấu trúc điều khiển nhận một biểu thức, so sánh giá trị thu được từ biểu thức đó với các mẫu, rồi chạy mã tương ứng với mẫu khớp. Macro cũng so sánh một giá trị với các mẫu được liên kết với mã cụ thể: Trong trường hợp này, giá trị là mã nguồn Rust nguyên văn được truyền vào macro; các mẫu được so khớp với cấu trúc của mã nguồn đó; và khi một mẫu khớp, mã liên kết với mẫu đó sẽ thay thế phần mã được truyền vào macro. Tất cả những việc này diễn ra trong quá trình biên dịch.

Để định nghĩa macro, bạn dùng cấu trúc `macro_rules!`. Hãy tìm hiểu cách sử dụng `macro_rules!` bằng cách xem macro `vec!` được định nghĩa như thế nào. Ở Chương 8, chúng ta đã tìm hiểu cách dùng macro `vec!` để tạo một vector mới chứa các giá trị cụ thể. Ví dụ, macro sau tạo một vector mới chứa ba số nguyên:

```rust
let v: Vec<u32> = vec![1, 2, 3];
```

Chúng ta cũng có thể dùng macro `vec!` để tạo một vector gồm hai số nguyên hoặc một vector gồm năm lát chuỗi. Ta không thể dùng hàm để làm điều tương tự vì không thể biết trước số lượng hay kiểu của các giá trị.

Listing 20-35 cho thấy định nghĩa được đơn giản hóa đôi chút của macro `vec!`.

<Listing number="20-35" file-name="src/lib.rs" caption="A simplified version of the `vec!` macro definition">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-35/src/lib.rs}}
```

</Listing>

> Lưu ý: Định nghĩa thực tế của macro `vec!` trong thư viện chuẩn có thêm mã để cấp phát trước lượng bộ nhớ phù hợp. Đó là một tối ưu hóa mà chúng ta không đưa vào đây để ví dụ được đơn giản hơn.

Chú thích `#[macro_export]` cho biết macro này cần được cung cấp để sử dụng bất cứ khi nào crate định nghĩa macro được đưa vào phạm vi. Nếu không có chú thích này, macro sẽ không thể được đưa vào phạm vi.

Tiếp theo, chúng ta bắt đầu định nghĩa macro bằng `macro_rules!` và tên của macro đang định nghĩa _không có_ dấu chấm than. Trong trường hợp này, tên `vec` được theo sau bởi dấu ngoặc nhọn, dùng để bao quanh phần thân của định nghĩa macro.

Cấu trúc trong phần thân `vec!` tương tự cấu trúc của một biểu thức `match`. Ở đây, ta có một nhánh với mẫu `( $( $x:expr ),* )`, theo sau là `=>` và khối mã liên kết với mẫu này. Nếu mẫu khớp, khối mã tương ứng sẽ được sinh ra. Vì đây là mẫu duy nhất trong macro này, nên chỉ có một cách khớp hợp lệ; mọi mẫu khác đều gây ra lỗi. Các macro phức tạp hơn sẽ có nhiều nhánh.

Cú pháp mẫu hợp lệ trong định nghĩa macro khác với cú pháp mẫu đã tìm hiểu ở Chương 19, vì mẫu macro được so khớp với cấu trúc mã Rust thay vì giá trị. Hãy cùng tìm hiểu ý nghĩa của các phần trong mẫu ở Listing 20-29; để xem đầy đủ cú pháp mẫu macro, hãy tham khảo [Rust Reference][ref].

Trước tiên, ta dùng một cặp dấu ngoặc đơn để bao quanh toàn bộ mẫu. Ta dùng dấu đô la (`## Macro

Chúng ta đã sử dụng các macro như `println!` trong suốt cuốn sách này, nhưng chưa tìm hiểu đầy đủ macro là gì và hoạt động như thế nào. Thuật ngữ _macro_ chỉ một nhóm tính năng trong Rust—macro khai báo với `macro_rules!` và ba loại macro thủ tục:

- Macro `#[derive]` tùy chỉnh, dùng để chỉ định mã được thêm bằng thuộc tính `derive` trên các struct và enum
- Macro dạng thuộc tính, dùng để định nghĩa các thuộc tính tùy chỉnh có thể áp dụng cho mọi item
- Macro dạng hàm, trông giống lời gọi hàm nhưng hoạt động trên các token được chỉ định làm đối số

Chúng ta sẽ lần lượt tìm hiểu từng loại, nhưng trước tiên, hãy xem tại sao ta cần macro khi đã có hàm.

### Sự khác nhau giữa macro và hàm

Về cơ bản, macro là cách viết mã để tạo ra mã khác, một kỹ thuật được gọi là _metaprogramming_. Trong Phụ lục C, chúng ta sẽ tìm hiểu thuộc tính `derive`, thuộc tính này tạo ra phần triển khai cho nhiều trait khác nhau. Chúng ta cũng đã sử dụng các macro `println!` và `vec!` trong suốt cuốn sách. Tất cả các macro này đều _mở rộng_ để tạo ra nhiều mã hơn phần mã bạn viết thủ công.

Metaprogramming hữu ích vì giúp giảm lượng mã bạn phải viết và bảo trì, đây cũng là một trong những vai trò của hàm. Tuy nhiên, macro còn có một số khả năng mà hàm không có.

Chữ ký hàm phải khai báo số lượng và kiểu của các tham số mà hàm nhận vào. Ngược lại, macro có thể nhận số lượng tham số thay đổi: Ta có thể gọi `println!("hello")` với một đối số hoặc `println!("hello {}", name)` với hai đối số. Ngoài ra, macro được mở rộng trước khi compiler diễn giải ý nghĩa của mã, vì vậy macro có thể, chẳng hạn, triển khai một trait cho một kiểu nhất định. Hàm không thể làm được điều đó vì hàm được gọi ở runtime, còn trait cần được triển khai ở compile time.

Nhược điểm của việc triển khai macro thay vì hàm là định nghĩa macro phức tạp hơn định nghĩa hàm, bởi bạn đang viết mã Rust để tạo ra mã Rust. Do có lớp gián tiếp này, định nghĩa macro thường khó đọc, hiểu và bảo trì hơn định nghĩa hàm.

Một khác biệt quan trọng khác giữa macro và hàm là bạn phải định nghĩa macro hoặc đưa macro vào phạm vi trước khi gọi chúng trong một file, trong khi bạn có thể định nghĩa hàm ở bất cứ đâu và gọi hàm ở bất cứ đâu.

<!-- Các tiêu đề cũ. Đừng xóa, nếu không các liên kết có thể bị hỏng. -->

<a id="declarative-macros-with-macro_rules-for-general-metaprogramming"></a>

### Macro khai báo cho metaprogramming tổng quát

Loại macro được sử dụng rộng rãi nhất trong Rust là _macro khai báo_. Đôi khi chúng còn được gọi là “macro bằng ví dụ”, “macro `macro_rules!`” hoặc đơn giản là “macro”. Về cốt lõi, macro khai báo cho phép bạn viết thứ gì đó tương tự như một biểu thức `match` trong Rust. Như đã đề cập ở Chương 6, biểu thức `match` là cấu trúc điều khiển nhận một biểu thức, so sánh giá trị thu được từ biểu thức đó với các mẫu, rồi chạy mã tương ứng với mẫu khớp. Macro cũng so sánh một giá trị với các mẫu được liên kết với mã cụ thể: Trong trường hợp này, giá trị là mã nguồn Rust nguyên văn được truyền vào macro; các mẫu được so khớp với cấu trúc của mã nguồn đó; và khi một mẫu khớp, mã liên kết với mẫu đó sẽ thay thế phần mã được truyền vào macro. Tất cả những việc này diễn ra trong quá trình biên dịch.

Để định nghĩa macro, bạn dùng cấu trúc `macro_rules!`. Hãy tìm hiểu cách sử dụng `macro_rules!` bằng cách xem macro `vec!` được định nghĩa như thế nào. Ở Chương 8, chúng ta đã tìm hiểu cách dùng macro `vec!` để tạo một vector mới chứa các giá trị cụ thể. Ví dụ, macro sau tạo một vector mới chứa ba số nguyên:

```rust
let v: Vec<u32> = vec![1, 2, 3];
```

Chúng ta cũng có thể dùng macro `vec!` để tạo một vector gồm hai số nguyên hoặc một vector gồm năm lát chuỗi. Ta không thể dùng hàm để làm điều tương tự vì không thể biết trước số lượng hay kiểu của các giá trị.

Listing 20-35 cho thấy định nghĩa được đơn giản hóa đôi chút của macro `vec!`.

<Listing number="20-35" file-name="src/lib.rs" caption="A simplified version of the `vec!` macro definition">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-35/src/lib.rs}}
```

</Listing>

> Lưu ý: Định nghĩa thực tế của macro `vec!` trong thư viện chuẩn có thêm mã để cấp phát trước lượng bộ nhớ phù hợp. Đó là một tối ưu hóa mà chúng ta không đưa vào đây để ví dụ được đơn giản hơn.

Chú thích `#[macro_export]` cho biết macro này cần được cung cấp để sử dụng bất cứ khi nào crate định nghĩa macro được đưa vào phạm vi. Nếu không có chú thích này, macro sẽ không thể được đưa vào phạm vi.

Tiếp theo, chúng ta bắt đầu định nghĩa macro bằng `macro_rules!` và tên của macro đang định nghĩa _không có_ dấu chấm than. Trong trường hợp này, tên `vec` được theo sau bởi dấu ngoặc nhọn, dùng để bao quanh phần thân của định nghĩa macro.

Cấu trúc trong phần thân `vec!` tương tự cấu trúc của một biểu thức `match`. Ở đây, ta có một nhánh với mẫu `( $( $x:expr ),* )`, theo sau là `=>` và khối mã liên kết với mẫu này. Nếu mẫu khớp, khối mã tương ứng sẽ được sinh ra. Vì đây là mẫu duy nhất trong macro này, nên chỉ có một cách khớp hợp lệ; mọi mẫu khác đều gây ra lỗi. Các macro phức tạp hơn sẽ có nhiều nhánh.

Cú pháp mẫu hợp lệ trong định nghĩa macro khác với cú pháp mẫu đã tìm hiểu ở Chương 19, vì mẫu macro được so khớp với cấu trúc mã Rust thay vì giá trị. Hãy cùng tìm hiểu ý nghĩa của các phần trong mẫu ở Listing 20-29; để xem đầy đủ cú pháp mẫu macro, hãy tham khảo [Rust Reference][ref].

Trước tiên, ta dùng một cặp dấu ngoặc đơn để bao quanh toàn bộ mẫu. Ta dùng dấu đô la () để khai báo một biến trong hệ thống macro, biến này sẽ chứa phần mã Rust khớp với mẫu. Dấu đô la cho biết đây là biến macro, không phải biến Rust thông thường. Tiếp theo là một cặp dấu ngoặc đơn để thu thập các giá trị khớp với mẫu bên trong cặp ngoặc, nhằm dùng chúng trong mã thay thế. Bên trong `$()` là `$x:expr`, khớp với mọi biểu thức Rust và đặt tên cho biểu thức đó là `$x`.

Dấu phẩy theo sau `$()` cho biết giữa mỗi phần mã khớp với `$()` phải có ký tự phân cách dấu phẩy nguyên văn. `*` chỉ định rằng mẫu khớp với không hoặc nhiều lần xuất hiện của phần đứng trước `*`.

Khi gọi macro này với `vec![1, 2, 3];`, mẫu `$x` khớp ba lần với ba biểu thức `1`, `2` và `3`.

Giờ hãy xem mẫu trong phần thân mã liên kết với nhánh này: `temp_vec.push()` bên trong `$()*` được sinh ra cho mỗi phần khớp với `$()` trong mẫu, từ không đến nhiều lần tùy theo số lần mẫu khớp. `$x` được thay thế bằng từng biểu thức đã khớp. Khi gọi macro này với `vec![1, 2, 3];`, mã được sinh ra để thay thế lời gọi macro sẽ như sau:

```rust,ignore
{
    let mut temp_vec = Vec::new();
    temp_vec.push(1);
    temp_vec.push(2);
    temp_vec.push(3);
    temp_vec
}
```

Chúng ta đã định nghĩa một macro có thể nhận số lượng đối số bất kỳ với kiểu bất kỳ và sinh mã để tạo một vector chứa các phần tử được chỉ định.

Để tìm hiểu thêm về cách viết macro, hãy tham khảo tài liệu trực tuyến hoặc các nguồn khác, chẳng hạn như [“The Little Book of Rust Macros”][tlborm], do Daniel Keep khởi xướng và Lukas Wirth tiếp tục biên soạn.

### Macro thủ tục để tạo mã từ thuộc tính

Loại macro thứ hai là macro thủ tục, hoạt động giống hàm hơn (và là một dạng thủ tục). _Macro thủ tục_ nhận một đoạn mã làm đầu vào, xử lý đoạn mã đó và tạo ra mã khác làm đầu ra, thay vì so khớp các mẫu rồi thay thế mã bằng đoạn mã khác như macro khai báo. Có ba loại macro thủ tục: `derive` tùy chỉnh, macro dạng thuộc tính và macro dạng hàm; tất cả đều hoạt động theo cách tương tự nhau.

Khi tạo macro thủ tục, định nghĩa phải nằm trong crate riêng có kiểu crate đặc biệt. Điều này là do một số lý do kỹ thuật phức tạp mà chúng tôi hy vọng sẽ loại bỏ trong tương lai. Listing 20-36 cho thấy cách định nghĩa macro thủ tục, trong đó `some_attribute` là phần giữ chỗ cho một loại macro cụ thể.

<Listing number="20-36" file-name="src/lib.rs" caption="An example of defining a procedural macro">

```rust,ignore
use proc_macro::TokenStream;

#[some_attribute]
pub fn some_name(input: TokenStream) -> TokenStream {
}
```

</Listing>

Hàm định nghĩa macro thủ tục nhận một `TokenStream` làm đầu vào và tạo ra một `TokenStream` làm đầu ra. Kiểu `TokenStream` được định nghĩa trong crate `proc_macro` đi kèm với Rust và đại diện cho một chuỗi token. Đây là phần cốt lõi của macro: Mã nguồn mà macro xử lý tạo thành đầu vào `TokenStream`, còn mã mà macro tạo ra là đầu ra `TokenStream`. Hàm cũng có một thuộc tính gắn kèm để chỉ định loại macro thủ tục đang tạo. Ta có thể có nhiều loại macro thủ tục trong cùng một crate.

Hãy cùng xem các loại macro thủ tục khác nhau. Chúng ta sẽ bắt đầu với macro `derive` tùy chỉnh, sau đó giải thích những khác biệt nhỏ khiến các dạng còn lại không giống macro này.

<!-- Các tiêu đề cũ. Đừng xóa, nếu không các liên kết có thể bị hỏng. -->

<a id="how-to-write-a-custom-derive-macro"></a>

### Macro `derive` tùy chỉnh

Hãy tạo một crate tên `hello_macro` định nghĩa một trait tên
`HelloMacro` với một associated function tên
`hello_macro`. Thay vì yêu cầu người dùng triển khai trait
`HelloMacro` cho từng kiểu của họ, chúng ta sẽ cung cấp một procedural macro
để người dùng có thể thêm `#[derive(HelloMacro)]` vào kiểu của mình và nhận được
phần triển khai mặc định cho hàm `hello_macro`. Phần triển khai mặc định sẽ in ra `Hello, Macro! My name is
TypeName!` where `TypeName` là tên của kiểu mà trait này được định nghĩa cho nó. Nói cách khác, chúng ta sẽ viết một crate cho phép lập trình viên khác viết đoạn mã như Listing 20-37 bằng crate của chúng ta.

<Listing number="20-37" file-name="src/main.rs" caption="The code a user of our crate will be able to write when using our procedural macro">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-37/src/main.rs}}
```

</Listing>

Khi hoàn tất, đoạn mã này sẽ in ra `Hello, Macro! My name is Pancakes!`. Bước đầu tiên là tạo một library crate mới như sau:

```console
$ cargo new hello_macro --lib
```

Tiếp theo, trong Listing 20-38, chúng ta sẽ định nghĩa trait `HelloMacro` và associated function của nó.

<Listing file-name="src/lib.rs" number="20-38" caption="A simple trait that we will use with the `derive` macro">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-38/hello_macro/src/lib.rs}}
```

</Listing>

Chúng ta đã có một trait và hàm của nó. Ở thời điểm này, người dùng crate của chúng ta có thể triển khai trait để đạt được chức năng mong muốn, như trong Listing 20-39.

<Listing number="20-39" file-name="src/main.rs" caption="How it would look if users wrote a manual implementation of the `HelloMacro` trait">

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-39/pancakes/src/main.rs}}
```

</Listing>

Tuy nhiên, họ sẽ cần viết implementation block cho từng kiểu muốn dùng với `hello_macro`; chúng ta muốn giúp họ khỏi phải làm việc này.

Ngoài ra, hiện tại chúng ta chưa thể cung cấp cho hàm `hello_macro` một phần triển khai mặc định có thể in tên kiểu mà trait được triển khai cho nó: Rust không có khả năng reflection, vì vậy nó không thể tra cứu tên kiểu trong runtime. Chúng ta cần một macro để tạo mã trong thời gian biên dịch.

Bước tiếp theo là định nghĩa procedural macro. Tại thời điểm viết nội dung này, procedural macro phải nằm trong crate riêng. Có thể về sau hạn chế này sẽ được gỡ bỏ. Quy ước tổ chức crate và macro crate như sau: Với một crate tên `foo`, procedural macro tùy chỉnh `derive` sẽ được đặt tên là `foo_derive`. Hãy bắt đầu một crate mới tên `hello_macro_derive` bên trong dự án `hello_macro`:

```console
$ cargo new hello_macro_derive --lib
```

Hai crate của chúng ta có liên quan chặt chẽ với nhau, vì vậy chúng ta tạo procedural macro crate trong thư mục của crate `hello_macro`. Nếu thay đổi định nghĩa trait trong `hello_macro`, chúng ta cũng sẽ phải thay đổi phần triển khai procedural macro trong `hello_macro_derive`. Hai crate sẽ cần được publish riêng, và lập trình viên sử dụng các crate này sẽ cần thêm cả hai làm dependencies và đưa cả hai vào scope. Thay vào đó, chúng ta có thể để crate `hello_macro` dùng `hello_macro_derive` làm dependency và re-export mã procedural macro. Tuy nhiên, cách tổ chức dự án này cho phép lập trình viên sử dụng `hello_macro` ngay cả khi họ không cần chức năng `derive`.

Chúng ta cần khai báo crate `hello_macro_derive` là procedural macro crate.
Chúng ta cũng sẽ cần chức năng từ các crate `syn` và `quote`, như bạn sẽ thấy ngay sau đây, nên cần thêm chúng làm dependencies. Thêm nội dung sau vào tệp _Cargo.toml_ của `hello_macro_derive`:

<Listing file-name="hello_macro_derive/Cargo.toml">

```toml
{{#include ../listings/ch20-advanced-features/listing-20-40/hello_macro/hello_macro_derive/Cargo.toml:6:12}}
```

</Listing>

Để bắt đầu định nghĩa procedural macro, hãy đặt mã trong Listing 20-40 vào tệp _src/lib.rs_ của crate `hello_macro_derive`. Lưu ý rằng đoạn mã này sẽ không biên dịch cho đến khi chúng ta định nghĩa hàm `impl_hello_macro`.

<Listing number="20-40" file-name="hello_macro_derive/src/lib.rs" caption="Code that most procedural macro crates will require in order to process Rust code">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-40/hello_macro/hello_macro_derive/src/lib.rs}}
```

</Listing>

Hãy chú ý rằng chúng ta đã chia mã thành hàm `hello_macro_derive`, chịu trách nhiệm phân tích cú pháp `TokenStream`, và hàm `impl_hello_macro`, chịu trách nhiệm biến đổi cây cú pháp: cách này giúp việc viết procedural macro thuận tiện hơn. Mã trong hàm bên ngoài (`hello_macro_derive` trong trường hợp này) sẽ giống nhau ở hầu hết procedural macro crate mà bạn gặp hoặc tạo. Mã bạn viết trong thân hàm bên trong (`impl_hello_macro` trong trường hợp này) sẽ khác nhau tùy theo mục đích của procedural macro.

Chúng ta đã giới thiệu ba crate mới: `proc_macro`, [`syn`][syn]<!-- ignore -->,
và [`quote`][quote]<!-- ignore -->. Crate `proc_macro` có sẵn trong Rust, nên chúng ta không cần thêm nó vào dependencies trong _Cargo.toml_. Crate `proc_macro` là API của compiler, cho phép chúng ta đọc và thao tác với mã Rust từ mã của mình.

Crate `syn` phân tích mã Rust từ một chuỗi thành cấu trúc dữ liệu để chúng ta có thể thao tác. Crate `quote` chuyển các cấu trúc dữ liệu `syn` trở lại thành mã Rust. Các crate này giúp việc phân tích mọi dạng mã Rust mà chúng ta cần xử lý trở nên đơn giản hơn nhiều: Viết một parser hoàn chỉnh cho mã Rust không phải là việc đơn giản.

Hàm `hello_macro_derive` sẽ được gọi khi người dùng thư viện của chúng ta chỉ định `#[derive(HelloMacro)]` cho một kiểu. Điều này có thể thực hiện được vì ở đây chúng ta đã gắn `proc_macro_derive` cho hàm `hello_macro_derive` và chỉ định tên `HelloMacro`, trùng với tên trait của chúng ta; đây là quy ước mà hầu hết procedural macro tuân theo.

Trước tiên, hàm `hello_macro_derive` chuyển `input` từ kiểu `TokenStream` thành cấu trúc dữ liệu để chúng ta có thể diễn giải và thao tác. Đây là lúc `syn` phát huy tác dụng. Hàm `parse` trong `syn` nhận một `TokenStream` và trả về một struct `DeriveInput` đại diện cho mã Rust đã được phân tích cú pháp. Listing 20-41 cho thấy các phần liên quan của struct `DeriveInput` mà chúng ta nhận được khi phân tích chuỗi `struct Pancakes;`.

<Listing number="20-41" caption="The `DeriveInput` instance we get when parsing the code that has the macro’s attribute in Listing 20-37">

```rust,ignore
DeriveInput {
    // --snip--

    ident: Ident {
        ident: "Pancakes",
        span: #0 bytes(95..103)
    },
    data: Struct(
        DataStruct {
            struct_token: Struct,
            fields: Unit,
            semi_token: Some(
                Semi
            )
        }
    )
}
```

</Listing>

Các trường của struct này cho thấy mã Rust mà chúng ta đã phân tích là một unit struct có `ident` (_identifier_, tức là tên) là `Pancakes`. Struct này còn có nhiều trường khác để mô tả đủ loại mã Rust; hãy xem tài liệu [`syn` dành cho `DeriveInput`][syn-docs] để biết thêm thông tin.

Ngay sau đây, chúng ta sẽ định nghĩa hàm `impl_hello_macro`, nơi tạo mã Rust mới mà chúng ta muốn đưa vào. Nhưng trước khi làm vậy, hãy lưu ý rằng đầu ra của macro `derive` cũng là một `TokenStream`. Giá trị `TokenStream` được trả về sẽ được thêm vào mã mà người dùng crate viết, để khi họ biên dịch crate, họ sẽ nhận được chức năng bổ sung mà chúng ta cung cấp trong `TokenStream` đã được sửa đổi.

Có thể bạn đã nhận ra rằng chúng ta gọi `unwrap` để khiến hàm `hello_macro_derive` panic nếu lời gọi hàm `syn::parse` thất bại ở đây. Procedural macro cần panic khi gặp lỗi vì các hàm `proc_macro_derive` phải trả về `TokenStream` thay vì `Result` để tuân thủ API của procedural macro. Chúng ta đã đơn giản hóa ví dụ này bằng cách dùng `unwrap`; trong mã dùng cho production, bạn nên cung cấp thông báo lỗi cụ thể hơn về sự cố đã xảy ra bằng cách dùng `panic!` hoặc `expect`.

Giờ đây, khi đã có mã để chuyển mã Rust được gắn attribute từ `TokenStream` thành một instance `DeriveInput`, hãy tạo mã triển khai trait `HelloMacro` cho kiểu được gắn attribute, như trong Listing 20-42.

<Listing number="20-42" file-name="hello_macro_derive/src/lib.rs" caption="Implementing the `HelloMacro` trait using the parsed Rust code">

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-42/hello_macro/hello_macro_derive/src/lib.rs:here}}
```

</Listing>

Chúng ta lấy một instance struct `Ident` chứa tên (identifier) của kiểu được gắn attribute bằng cách dùng `ast.ident`. Struct trong Listing 20-41 cho thấy rằng khi chạy hàm `impl_hello_macro` trên mã trong Listing 20-37, giá trị `ident` nhận được sẽ có trường `ident` mang giá trị `"Pancakes"`. Do đó, biến `name` trong Listing 20-42 sẽ chứa một instance struct `Ident`, khi được in ra sẽ là chuỗi `"Pancakes"`, tên của struct trong Listing 20-37.

Macro `quote!` cho phép chúng ta định nghĩa mã Rust muốn trả về. Compiler mong đợi một kiểu khác với kết quả trực tiếp của quá trình thực thi macro `quote!`, vì vậy chúng ta cần chuyển nó thành một `TokenStream`. Chúng ta làm điều này bằng cách gọi phương thức `into`, phương thức này tiêu thụ biểu diễn trung gian và trả về một giá trị thuộc kiểu `TokenStream` được yêu cầu.

Macro `quote!` cũng cung cấp một số cơ chế templating rất hữu ích: Chúng ta có thể viết `#name`, và `quote!` sẽ thay thế nó bằng giá trị trong biến `name`. Bạn thậm chí có thể lặp lại nội dung theo cách tương tự như macro thông thường. Hãy xem [tài liệu của crate `quote`][quote-docs] để tìm hiểu chi tiết.

Chúng ta muốn procedural macro tạo phần triển khai trait `HelloMacro` cho kiểu mà người dùng đã gắn attribute, có thể lấy kiểu đó bằng cách dùng `#name`. Phần triển khai trait có một hàm duy nhất là `hello_macro`, phần thân chứa chức năng mà chúng ta muốn cung cấp: in ra `Hello, Macro! My name is`, sau đó là tên của kiểu được gắn attribute.

Macro `stringify!` được dùng ở đây là macro dựng sẵn trong Rust. Macro này nhận một biểu thức Rust, chẳng hạn như `1 + 2`, rồi chuyển biểu thức thành một string literal tại thời điểm biên dịch, chẳng hạn như `"1 + 2"`. Điều này khác với `format!` hoặc `println!`, là các macro đánh giá biểu thức rồi chuyển kết quả thành một `String`. Có khả năng đầu vào `#name` là một biểu thức cần được in ra nguyên văn, nên chúng ta dùng `stringify!`. Dùng `stringify!` cũng giúp tránh một lần cấp phát bộ nhớ bằng cách chuyển `#name` thành string literal tại thời điểm biên dịch.

Đến đây, `cargo build` sẽ chạy thành công trong cả `hello_macro` lẫn `hello_macro_derive`. Hãy kết nối các crate này với đoạn mã trong Liệt kê 20-37 để xem procedural macro hoạt động! Tạo một dự án binary mới trong thư mục _projects_ bằng `cargo new pancakes`. Chúng ta cần thêm `hello_macro` và `hello_macro_derive` làm dependencies trong _Cargo.toml_ của crate `pancakes`. Nếu bạn phát hành các phiên bản `hello_macro` và `hello_macro_derive` của mình lên [crates.io](https://crates.io/)<!-- ignore -->, chúng sẽ là dependencies thông thường; nếu không, bạn có thể khai báo chúng là dependencies `path` như sau:

```toml
{{#include ../listings/ch20-advanced-features/no-listing-21-pancakes/pancakes/Cargo.toml:6:8}}
```

Đặt đoạn mã trong Liệt kê 20-37 vào _src/main.rs_, rồi chạy `cargo run`: chương trình sẽ in ra `Hello, Macro! My name is Pancakes!`. Phần triển khai trait `HelloMacro` từ procedural macro đã được thêm vào mà không cần crate `pancakes` triển khai trait này; `#[derive(HelloMacro)]` đã bổ sung phần triển khai trait.

Tiếp theo, hãy tìm hiểu các loại procedural macro khác với custom `derive` macro như thế nào.

### Macro Dạng Attribute

Macro dạng attribute tương tự custom `derive` macro, nhưng thay vì tạo mã cho attribute `derive`, chúng cho phép bạn tạo attribute mới. Chúng cũng linh hoạt hơn: `derive` chỉ hoạt động với struct và enum; còn attribute có thể được áp dụng cho các item khác, chẳng hạn như function. Sau đây là ví dụ về cách dùng macro dạng attribute. Giả sử bạn có một attribute tên là `route` dùng để đánh dấu các function khi sử dụng framework ứng dụng web:

```rust,ignore
#[route(GET, "/")]
fn index() {
```

Framework sẽ định nghĩa attribute `#[route]` này dưới dạng procedural macro. Chữ ký của function định nghĩa macro sẽ trông như sau:

```rust,ignore
#[proc_macro_attribute]
pub fn route(attr: TokenStream, item: TokenStream) -> TokenStream {
```

Ở đây, chúng ta có hai tham số thuộc kiểu `TokenStream`. Tham số thứ nhất chứa nội dung của attribute: phần `GET, "/"`. Tham số thứ hai chứa phần thân của item được gắn attribute: trong trường hợp này là `fn index() {}` và phần còn lại trong thân function.

Ngoài điểm đó ra, macro dạng attribute hoạt động giống custom `derive` macro: Bạn tạo một crate có kiểu crate là `proc-macro` rồi triển khai một function để tạo ra đoạn mã mong muốn!

### Macro Dạng Function

Macro dạng function định nghĩa các macro có hình thức giống lời gọi function. Tương tự như macro `macro_rules!`, chúng linh hoạt hơn function; chẳng hạn, chúng có thể nhận số lượng đối số không xác định. Tuy nhiên, macro `macro_rules!` chỉ có thể được định nghĩa bằng cú pháp dạng match mà chúng ta đã thảo luận trong phần [“Macro Khai Báo Cho Siêu Lập Trình Tổng Quát”][decl]<!-- ignore --> ở trên. Macro dạng function nhận một tham số `TokenStream`, và phần định nghĩa của chúng thao tác với `TokenStream` bằng mã Rust, giống như hai loại procedural macro còn lại. Một ví dụ về macro dạng function là macro `sql!`, có thể được gọi như sau:

```rust,ignore
let sql = sql!(SELECT * FROM posts WHERE id=1);
```

Macro này sẽ phân tích câu lệnh SQL bên trong và kiểm tra xem cú pháp có chính xác hay không. Đây là quá trình xử lý phức tạp hơn nhiều so với những gì macro `macro_rules!` có thể thực hiện. Macro `sql!` sẽ được định nghĩa như sau:

```rust,ignore
#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream {
```

Định nghĩa này tương tự chữ ký của custom `derive` macro: Chúng ta nhận các token nằm bên trong dấu ngoặc đơn rồi trả về đoạn mã cần tạo.

## Tóm tắt

Phù! Giờ đây, bạn đã có thêm một số tính năng Rust trong bộ công cụ của mình. Có lẽ bạn sẽ không thường dùng đến chúng, nhưng bạn sẽ biết chúng có sẵn trong những trường hợp rất cụ thể. Chúng ta đã giới thiệu một số chủ đề phức tạp để khi gặp chúng trong gợi ý của thông báo lỗi hoặc trong mã của người khác, bạn có thể nhận ra các khái niệm và cú pháp này. Hãy dùng chương này làm tài liệu tham khảo để tìm hướng giải quyết.

Tiếp theo, chúng ta sẽ áp dụng mọi điều đã thảo luận trong sách và thực hiện thêm một dự án nữa!

[ref]: ../reference/macros-by-example.html
[tlborm]: https://veykril.github.io/tlborm/
[syn]: https://crates.io/crates/syn
[quote]: https://crates.io/crates/quote
[syn-docs]: https://docs.rs/syn/2.0/syn/struct.DeriveInput.html
[quote-docs]: https://docs.rs/quote
[decl]: #declarative-macros-with-macro_rules-for-general-metaprogramming