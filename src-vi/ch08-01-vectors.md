## Lưu trữ danh sách giá trị bằng vector

Kiểu tập hợp đầu tiên chúng ta sẽ tìm hiểu là `Vec<T>`, còn được gọi là vector.
Vector cho phép bạn lưu trữ nhiều giá trị trong một cấu trúc dữ liệu duy nhất, trong đó
tất cả các giá trị nằm liền kề nhau trong bộ nhớ. Vector chỉ có thể lưu trữ các giá trị
cùng kiểu. Chúng hữu ích khi bạn có một danh sách các mục, chẳng hạn như các dòng văn bản
trong một tệp hoặc giá của các mặt hàng trong giỏ hàng.

### Tạo một vector mới

Để tạo một vector mới, rỗng, ta gọi hàm `Vec::new`, như minh họa trong
Listing 8-1.

<Listing number="8-1" caption="Creating a new, empty vector to hold values of type `i32`">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-01/src/main.rs:here}}
```

</Listing>

Lưu ý rằng ở đây chúng ta đã thêm chú thích kiểu. Vì không chèn giá trị nào vào
vector này nên Rust không biết chúng ta định lưu trữ loại phần tử nào. Đây là một điểm
quan trọng. Vector được triển khai bằng generic; chúng ta sẽ tìm hiểu cách dùng generic
với các kiểu do bạn tự định nghĩa trong Chapter 10. Hiện tại, hãy nhớ rằng kiểu
`Vec<T>` do thư viện chuẩn cung cấp có thể chứa bất kỳ kiểu nào.
Khi tạo vector để chứa một kiểu cụ thể, ta có thể chỉ định kiểu đó trong dấu ngoặc nhọn.
Trong Listing 8-1, chúng ta đã cho Rust biết rằng `Vec<T>` trong `v` sẽ
chứa các phần tử thuộc kiểu `i32`.

Thông thường, bạn sẽ tạo một `Vec<T>` với các giá trị ban đầu, và Rust sẽ suy luận
kiểu giá trị bạn muốn lưu trữ, vì vậy hiếm khi bạn cần thêm chú thích kiểu này. Rust có
macro `vec!` rất tiện lợi, macro này sẽ tạo một vector mới chứa các giá trị bạn
truyền vào. Listing 8-2 tạo một `Vec<i32>` mới chứa các giá trị `1`, `2` và `3`.
Kiểu số nguyên là `i32` vì đó là kiểu số nguyên mặc định, như chúng ta đã thảo luận
trong phần [“Data
Types”][data-types]<!-- ignore --> của Chapter 3.

<Listing number="8-2" caption="Creating a new vector containing values">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-02/src/main.rs:here}}
```

</Listing>

Vì đã cung cấp các giá trị `i32` ban đầu nên Rust có thể suy luận rằng kiểu của `v`
là `Vec<i32>`, và không cần chú thích kiểu. Tiếp theo, chúng ta sẽ tìm hiểu cách
thay đổi một vector.

### Cập nhật vector

Để tạo một vector rồi thêm phần tử vào đó, ta có thể dùng phương thức `push`,
như minh họa trong Listing 8-3.

<Listing number="8-3" caption="Using the `push` method to add values to a vector">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-03/src/main.rs:here}}
```

</Listing>

Cũng như với mọi biến khác, nếu muốn có thể thay đổi giá trị của biến, ta cần khai báo
biến đó là mutable bằng từ khóa `mut`, như đã thảo luận trong Chapter 3. Các số
chúng ta đặt bên trong đều có kiểu `i32`, và Rust suy luận điều này từ dữ liệu, nên
không cần chú thích `Vec<i32>`.

### Đọc các phần tử của vector

Có hai cách tham chiếu đến một giá trị được lưu trữ trong vector: dùng cú pháp chỉ mục hoặc
phương thức `get`. Trong các ví dụ sau, chúng ta đã ghi chú kiểu của các giá trị
được những hàm này trả về để dễ hiểu hơn.

Listing 8-4 trình bày cả hai cách truy cập một giá trị trong vector: dùng cú pháp chỉ mục
và phương thức `get`.

<Listing number="8-4" caption="Using indexing syntax and using the `get` method to access an item in a vector">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-04/src/main.rs:here}}
```

</Listing>

Lưu ý một vài điểm ở đây. Chúng ta dùng giá trị chỉ mục `2` để lấy phần tử thứ ba
vì các vector được đánh chỉ mục bằng số, bắt đầu từ 0. Dùng `&` và `[]`
sẽ cho ta một tham chiếu đến phần tử tại giá trị chỉ mục đó. Khi dùng phương thức `get`
với chỉ mục được truyền vào làm đối số, ta nhận được một `Option<&T>` có thể dùng với `match`.

Rust cung cấp hai cách tham chiếu đến phần tử này để bạn có thể chọn cách chương trình
hoạt động khi cố dùng một giá trị chỉ mục nằm ngoài phạm vi các phần tử hiện có. Ví dụ,
hãy xem điều gì xảy ra khi ta có một vector gồm năm phần tử rồi thử truy cập phần tử ở chỉ
mục 100 bằng từng cách, như minh họa trong Listing 8-5.

<Listing number="8-5" caption="Attempting to access the element at index 100 in a vector containing five elements">

```rust,should_panic,panics
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-05/src/main.rs:here}}
```

</Listing>

Khi chạy đoạn mã này, phương thức `[]` đầu tiên sẽ khiến chương trình panic
vì nó tham chiếu đến một phần tử không tồn tại. Phương thức này phù hợp nhất khi bạn muốn
chương trình gặp sự cố nếu có thao tác truy cập phần tử vượt quá cuối vector.

Khi truyền vào phương thức `get` một chỉ mục nằm ngoài vector, phương thức này trả về
`None` mà không gây panic. Bạn nên dùng phương thức này nếu trong điều kiện bình thường,
đôi khi có thể xảy ra việc truy cập một phần tử nằm ngoài phạm vi của vector. Khi đó, mã của
bạn sẽ có logic xử lý cả trường hợp nhận được `Some(&element)` lẫn `None`, như đã thảo luận trong
Chapter 6. Ví dụ, chỉ mục có thể được lấy từ số do người dùng nhập. Nếu họ vô tình nhập một
số quá lớn và chương trình nhận được giá trị `None`, bạn có thể cho người dùng biết
vector hiện tại có bao nhiêu mục và cho họ cơ hội nhập lại một giá trị hợp lệ. Cách này
thân thiện với người dùng hơn là để chương trình gặp sự cố vì lỗi nhập liệu!

Khi chương trình có một tham chiếu hợp lệ, borrow checker sẽ thực thi các quy tắc về quyền
sở hữu và mượn (được đề cập trong Chapter 4) để đảm bảo rằng tham chiếu này và mọi tham chiếu
khác đến nội dung của vector vẫn hợp lệ. Hãy nhớ quy tắc không cho phép có tham chiếu mutable
và immutable trong cùng một scope. Quy tắc đó áp dụng trong Listing 8-6, nơi chúng ta giữ một
tham chiếu immutable đến phần tử đầu tiên trong vector rồi thử thêm phần tử vào cuối vector.
Chương trình này sẽ không chạy được nếu sau đó ta cũng cố tham chiếu đến phần tử đó trong
hàm.

<Listing number="8-6" caption="Attempting to add an element to a vector while holding a reference to an item">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-06/src/main.rs:here}}
```

</Listing>

Biên dịch đoạn mã này sẽ dẫn đến lỗi sau:

```console
{{#include ../listings/ch08-common-collections/listing-08-06/output.txt}}
```

Đoạn mã trong Listing 8-6 có vẻ như sẽ chạy được: Tại sao một tham chiếu đến phần tử đầu tiên
lại bị ảnh hưởng bởi những thay đổi ở cuối vector? Lỗi này xuất phát từ cách vector hoạt động:
Vì vector đặt các giá trị liền kề nhau trong bộ nhớ, việc thêm một phần tử mới vào cuối vector
có thể cần cấp phát bộ nhớ mới và sao chép các phần tử cũ sang vùng nhớ mới nếu không còn đủ
chỗ để đặt tất cả phần tử liền kề nhau tại vị trí hiện tại của vector. Trong trường hợp đó,
tham chiếu đến phần tử đầu tiên sẽ trỏ đến vùng nhớ đã được giải phóng. Các quy tắc mượn
ngăn chương trình rơi vào tình huống này.

> Lưu ý: Để tìm hiểu thêm về chi tiết triển khai kiểu `Vec<T>`, xem [“The
> Rustonomicon”][nomicon].

### Duyệt các giá trị trong vector

Để lần lượt truy cập từng phần tử trong vector, ta sẽ duyệt qua tất cả phần tử thay vì dùng
chỉ mục để truy cập từng phần tử một. Listing 8-7 trình bày cách dùng vòng lặp `for`
để lấy các tham chiếu immutable đến từng phần tử trong vector chứa các giá trị `i32`
và in chúng ra.

<Listing number="8-7" caption="Printing each element in a vector by iterating over the elements using a `for` loop">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-07/src/main.rs:here}}
```

</Listing>

Ta cũng có thể duyệt qua các tham chiếu mutable đến từng phần tử trong một vector mutable để
thay đổi tất cả phần tử. Vòng lặp `for` trong Listing 8-8 sẽ cộng `50` vào
mỗi phần tử.

<Listing number="8-8" caption="Iterating over mutable references to elements in a vector">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-08/src/main.rs:here}}
```

</Listing>

Để thay đổi giá trị mà tham chiếu mutable trỏ đến, ta phải dùng toán tử giải tham chiếu
`*` để truy cập giá trị trong `i` trước khi có thể dùng toán tử `+=`.
Chúng ta sẽ tìm hiểu thêm về toán tử giải tham chiếu trong phần [“Following the
Reference to the Value”][deref]<!-- ignore --> của Chapter 15.

Việc duyệt vector, dù là immutable hay mutable, đều an toàn nhờ các quy tắc của borrow checker.
Nếu cố chèn hoặc xóa các mục trong phần thân vòng lặp `for` ở Listing 8-7 và Listing 8-8,
ta sẽ gặp lỗi biên dịch tương tự lỗi trong đoạn mã ở Listing 8-6. Tham chiếu đến vector mà
vòng lặp `for` giữ sẽ ngăn việc sửa đổi toàn bộ vector cùng lúc.

### Dùng enum để lưu trữ nhiều kiểu

Vector chỉ có thể lưu trữ các giá trị cùng kiểu. Điều này có thể gây bất tiện; chắc chắn có
những trường hợp cần lưu trữ danh sách các mục thuộc nhiều kiểu khác nhau. May mắn là các
variant của enum được định nghĩa cùng một kiểu enum, nên khi cần một kiểu biểu diễn các phần
tử thuộc nhiều kiểu khác nhau, ta có thể định nghĩa và dùng một enum!

Ví dụ, giả sử ta muốn lấy các giá trị từ một hàng trong bảng tính, trong đó một số cột chứa
số nguyên, một số chứa số dấu phẩy động và một số chứa chuỗi. Ta có thể định nghĩa một enum
có các variant chứa những kiểu giá trị khác nhau; tất cả các variant của enum sẽ được xem là
cùng một kiểu: kiểu enum đó. Sau đó, ta có thể tạo một vector để chứa enum này, nhờ vậy có thể
lưu trữ các kiểu khác nhau. Listing 8-9 minh họa cách làm này.

<Listing number="8-9" caption="Defining an enum to store values of different types in one vector">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-09/src/main.rs:here}}
```

</Listing>

Rust cần biết những kiểu nào sẽ có trong vector tại thời điểm biên dịch để xác định chính xác
cần bao nhiêu bộ nhớ trên heap để lưu trữ từng phần tử. Ta cũng phải chỉ rõ những kiểu nào
được phép có trong vector này. Nếu Rust cho phép vector chứa bất kỳ kiểu nào, một hoặc nhiều
kiểu có thể gây lỗi với các thao tác thực hiện trên các phần tử của vector. Dùng enum kết hợp
với biểu thức `match` đồng nghĩa với việc Rust sẽ đảm bảo mọi trường hợp có thể xảy ra
đều được xử lý tại thời điểm biên dịch, như đã thảo luận trong Chapter 6.

Nếu bạn không biết đầy đủ các kiểu mà chương trình có thể nhận được lúc runtime để lưu vào
vector, cách dùng enum sẽ không phù hợp. Thay vào đó, bạn có thể dùng trait object, nội dung
này sẽ được đề cập trong Chapter 18.

Giờ đây, sau khi đã thảo luận về một số cách sử dụng vector phổ biến nhất, hãy nhớ xem lại [tài liệu API][vec-api]<!-- ignore --> để tìm hiểu tất cả các phương thức hữu ích được thư viện chuẩn định nghĩa trên `Vec<T>`. Ví dụ, ngoài `push`, phương thức `pop` sẽ xóa và trả về phần tử cuối cùng.

### Khi một Vector bị giải phóng, các phần tử của nó cũng bị giải phóng

Giống như bất kỳ `struct` nào khác, một vector sẽ được giải phóng khi ra khỏi phạm vi, như được minh họa trong Listing 8-10.

<Listing number="8-10" caption="Showing where the vector and its elements are dropped">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-10/src/main.rs:here}}
```

</Listing>

Khi vector bị giải phóng, tất cả nội dung của nó cũng bị giải phóng, nghĩa là các số nguyên mà nó chứa sẽ được dọn dẹp. Borrow checker đảm bảo rằng mọi tham chiếu đến nội dung của vector chỉ được sử dụng khi bản thân vector còn hợp lệ.

Hãy chuyển sang kiểu tập hợp tiếp theo: `String`!

[data-types]: ch03-02-data-types.html#data-types
[nomicon]: ../nomicon/vec/vec.html
[vec-api]: ../std/vec/struct.Vec.html
[deref]: ch15-02-deref.html#following-the-pointer-to-the-value-with-the-dereference-operator