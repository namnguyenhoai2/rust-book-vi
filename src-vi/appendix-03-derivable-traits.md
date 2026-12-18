## Phụ lục C: Các trait có thể derive

Ở nhiều phần trong sách, chúng ta đã thảo luận về attribute `derive`, có thể áp dụng cho định nghĩa struct hoặc enum. Attribute `derive` tạo code để triển khai một trait có phần triển khai mặc định riêng trên kiểu mà bạn đã gắn cú pháp `derive`.

Trong phụ lục này, chúng tôi cung cấp tài liệu tham khảo về tất cả các trait trong thư viện chuẩn mà bạn có thể dùng với `derive`. Mỗi phần trình bày:

- Những toán tử và phương thức nào sẽ được hỗ trợ khi derive trait này
- Phần triển khai trait do `derive` cung cấp thực hiện điều gì
- Việc triển khai trait cho biết điều gì về kiểu
- Những điều kiện cho phép hoặc không cho phép bạn triển khai trait
- Ví dụ về các thao tác yêu cầu trait

Nếu muốn có hành vi khác với hành vi do attribute `derive` cung cấp, hãy tham khảo [tài liệu thư viện chuẩn](../std/index.html)<!-- ignore -->
của từng trait để biết chi tiết về cách triển khai thủ công.

Các trait được liệt kê ở đây là những trait duy nhất do thư viện chuẩn định nghĩa có thể được triển khai trên các kiểu của bạn bằng `derive`. Các trait khác do thư viện chuẩn định nghĩa không có hành vi mặc định hợp lý, vì vậy bạn cần tự triển khai chúng theo cách phù hợp với mục tiêu của mình.

Một ví dụ về trait không thể derive là `Display`, trait xử lý việc định dạng cho người dùng cuối. Bạn nên luôn cân nhắc cách phù hợp để hiển thị một kiểu cho người dùng cuối. Người dùng cuối nên được phép thấy những phần nào của kiểu? Phần nào sẽ hữu ích với họ? Định dạng dữ liệu nào sẽ hữu ích nhất với họ? Trình biên dịch Rust không có hiểu biết này, nên không thể cung cấp hành vi mặc định phù hợp cho bạn.

Danh sách các trait có thể derive trong phụ lục này không đầy đủ: Các thư viện có thể triển khai `derive` cho những trait của riêng mình, khiến danh sách trait bạn có thể dùng với `derive` thực sự không có giới hạn. Việc triển khai `derive` bao gồm sử dụng procedural macro, nội dung này được trình bày trong mục [“Macro `derive` tùy chỉnh”][custom-derive-macros]<!-- ignore --> ở Chương 20.

### `Debug` cho đầu ra dành cho lập trình viên

Trait `Debug` cho phép định dạng debug trong các chuỗi định dạng; bạn chỉ định điều này bằng cách thêm `:?` vào các placeholder `{}`.

Trait `Debug` cho phép bạn in các instance của một kiểu nhằm mục đích debug, để bạn và các lập trình viên khác sử dụng kiểu đó có thể kiểm tra một instance tại một thời điểm cụ thể trong quá trình thực thi chương trình.

Chẳng hạn, trait `Debug` là yêu cầu bắt buộc khi dùng macro `assert_eq!`. Macro này in các giá trị của những instance được truyền làm đối số nếu phép khẳng định bằng nhau thất bại, để lập trình viên có thể thấy vì sao hai instance không bằng nhau.

### `PartialEq` và `Eq` cho phép so sánh bằng nhau

Trait `PartialEq` cho phép bạn so sánh các instance của một kiểu để kiểm tra tính bằng nhau, đồng thời cho phép sử dụng các toán tử `==` và `!=`.

Derive `PartialEq` sẽ triển khai phương thức `eq`. Khi `PartialEq` được derive cho struct, hai instance chỉ bằng nhau khi _tất cả_ các trường đều bằng nhau, và hai instance không bằng nhau nếu _bất kỳ_ trường nào không bằng nhau. Khi được derive cho enum, mỗi variant bằng với chính nó và không bằng các variant khác.

Chẳng hạn, trait `PartialEq` là yêu cầu bắt buộc khi dùng macro `assert_eq!`, vì macro này cần có khả năng so sánh hai instance của một kiểu để kiểm tra tính bằng nhau.

Trait `Eq` không có phương thức nào. Mục đích của nó là xác nhận rằng với mọi giá trị thuộc kiểu được gắn trait này, giá trị đó bằng chính nó. Chỉ có thể áp dụng trait `Eq` cho các kiểu cũng triển khai `PartialEq`, dù không phải kiểu nào triển khai `PartialEq` cũng có thể triển khai `Eq`. Một ví dụ là các kiểu số dấu phẩy động: Phần triển khai số dấu phẩy động quy định rằng hai instance có giá trị không phải số (`NaN`) không bằng nhau.

Một ví dụ về trường hợp cần `Eq` là dùng làm khóa trong `HashMap<K, V>`, để `HashMap<K, V>` có thể xác định hai khóa có giống nhau hay không.

### `PartialOrd` và `Ord` cho phép so sánh thứ tự

Trait `PartialOrd` cho phép bạn so sánh các instance của một kiểu nhằm mục đích sắp xếp. Kiểu triển khai `PartialOrd` có thể dùng với các toán tử `<`, `>`, `<=` và `>=`. Bạn chỉ có thể áp dụng trait `PartialOrd` cho các kiểu cũng triển khai `PartialEq`.

Derive `PartialOrd` sẽ triển khai phương thức `partial_cmp`, trả về một `Option<Ordering>` có giá trị `None` khi các giá trị được truyền vào không tạo ra thứ tự so sánh. Một ví dụ về giá trị không tạo ra thứ tự so sánh, dù hầu hết giá trị thuộc kiểu đó có thể được so sánh, là giá trị dấu phẩy động `NaN`. Gọi `partial_cmp` với bất kỳ số dấu phẩy động nào và giá trị dấu phẩy động `NaN` sẽ trả về `None`.

Khi được derive cho struct, `PartialOrd` so sánh hai instance bằng cách so sánh giá trị trong từng trường theo thứ tự các trường xuất hiện trong định nghĩa struct. Khi được derive cho enum, các variant được khai báo trước trong định nghĩa enum được xem là nhỏ hơn những variant được liệt kê sau.

Chẳng hạn, trait `PartialOrd` là yêu cầu bắt buộc đối với phương thức `gen_range` trong crate `rand`, phương thức này tạo một giá trị ngẫu nhiên trong phạm vi được chỉ định bằng biểu thức phạm vi.

Trait `Ord` cho bạn biết rằng với bất kỳ hai giá trị nào thuộc kiểu được gắn trait này, luôn tồn tại một thứ tự so sánh hợp lệ. Trait `Ord` triển khai phương thức `cmp`, phương thức này trả về một `Ordering` thay vì một `Option<Ordering>`, vì luôn có thể xác định được thứ tự so sánh hợp lệ. Bạn chỉ có thể áp dụng trait `Ord` cho các kiểu cũng triển khai `PartialOrd` và `Eq` (mà `Eq` yêu cầu `PartialEq`). Khi được derive cho struct và enum, `cmp` hoạt động giống như phần triển khai được derive cho `partial_cmp` với `PartialOrd`.

Một ví dụ về trường hợp cần `Ord` là khi lưu giá trị trong `BTreeSet<T>`, một cấu trúc dữ liệu lưu trữ dữ liệu dựa trên thứ tự sắp xếp của các giá trị.

### `Clone` và `Copy` để nhân bản giá trị

Trait `Clone` cho phép bạn chủ động tạo một bản sao sâu của một giá trị; quá trình nhân bản có thể cần chạy code tùy ý và sao chép dữ liệu trên heap. Xem mục [“Biến và dữ liệu tương tác với Clone”][variables-and-data-interacting-with-clone]<!-- ignore --> ở Chương 4 để biết thêm thông tin về `Clone`.

Derive `Clone` sẽ triển khai phương thức `clone`; khi được triển khai cho toàn bộ kiểu, phương thức này gọi `clone` trên từng phần của kiểu. Điều này có nghĩa là tất cả trường hoặc giá trị trong kiểu cũng phải triển khai `Clone` thì mới có thể derive `Clone`.

Một ví dụ về trường hợp cần `Clone` là khi gọi phương thức `to_vec` trên một slice. Slice không sở hữu các instance kiểu mà nó chứa, nhưng vector được trả về từ `to_vec` cần sở hữu các instance của nó, nên `to_vec` gọi `clone` trên từng mục. Vì vậy, kiểu được lưu trong slice phải triển khai `Clone`.

Trait `Copy` cho phép bạn nhân bản một giá trị chỉ bằng cách sao chép các bit được lưu trên stack; không cần thực thi code tùy ý. Xem mục [“Dữ liệu chỉ lưu trên stack: Copy”][stack-only-data-copy]<!-- ignore --> ở Chương 4 để biết thêm thông tin về `Copy`.

Trait `Copy` không định nghĩa phương thức nào, nhằm ngăn lập trình viên ghi đè các phương thức đó và vi phạm giả định rằng không có code tùy ý nào được chạy. Nhờ vậy, mọi lập trình viên đều có thể giả định rằng việc sao chép một giá trị sẽ rất nhanh.

Bạn có thể derive `Copy` cho bất kỳ kiểu nào có tất cả các phần đều triển khai `Copy`. Kiểu triển khai `Copy` cũng phải triển khai `Clone`, vì kiểu triển khai `Copy` có phần triển khai `Clone` đơn giản, thực hiện cùng tác vụ như `Copy`.

Trait `Copy` hiếm khi cần thiết; các kiểu triển khai `Copy` có sẵn các tối ưu hóa, nghĩa là bạn không cần gọi `clone`, giúp code ngắn gọn hơn.

Mọi việc có thể thực hiện bằng `Copy` cũng có thể thực hiện bằng `Clone`, nhưng code có thể chậm hơn hoặc phải dùng `clone` ở một số chỗ.

### `Hash` để ánh xạ một giá trị sang giá trị có kích thước cố định

Trait `Hash` cho phép bạn lấy một instance có kích thước tùy ý và ánh xạ instance đó sang một giá trị có kích thước cố định bằng hàm băm. Derive `Hash` sẽ triển khai phương thức `hash`. Phần triển khai được derive của phương thức `hash` kết hợp kết quả gọi `hash` trên từng phần của kiểu, nghĩa là tất cả trường hoặc giá trị cũng phải triển khai `Hash` thì mới có thể derive `Hash`.

Ví dụ về trường hợp cần có `Hash` là khi lưu khóa trong một `HashMap<K, V>`
để lưu trữ dữ liệu hiệu quả.

### `Default` cho Giá trị Mặc định

Trait `Default` cho phép bạn tạo giá trị mặc định cho một kiểu. Dẫn xuất
`Default` sẽ triển khai hàm `default`. Phần triển khai được dẫn xuất của
hàm `default` gọi hàm `default` trên từng phần của kiểu,
nghĩa là tất cả các trường hoặc giá trị trong kiểu đó cũng phải triển khai `Default` thì mới có thể
dẫn xuất `Default`.

Hàm `Default::default` thường được dùng kết hợp với cú pháp cập nhật struct đã được thảo luận trong phần [“Tạo các thực thể từ những thực thể khác bằng
cú pháp cập nhật
struct”][creating-instances-from-other-instances-with-struct-update-syntax]<!--
ignore --> ở Chương 5. Bạn có thể tùy chỉnh một vài trường của struct,
rồi đặt và sử dụng giá trị mặc định cho các trường còn lại bằng cách dùng
`..Default::default()`.

Trait `Default` là bắt buộc khi bạn dùng phương thức `unwrap_or_default` trên
các thực thể `Option<T>`, chẳng hạn. Nếu `Option<T>` là `None`, phương thức
`unwrap_or_default` sẽ trả về kết quả của `Default::default` cho kiểu
`T` được lưu trong `Option<T>`.

[creating-instances-from-other-instances-with-struct-update-syntax]: ch05-01-defining-structs.html#creating-instances-from-other-instances-with-struct-update-syntax
[stack-only-data-copy]: ch04-01-what-is-ownership.html#stack-only-data-copy
[variables-and-data-interacting-with-clone]: ch04-01-what-is-ownership.html#variables-and-data-interacting-with-clone
[custom-derive-macros]: ch20-05-macros.html#custom-derive-macros