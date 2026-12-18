## Các kiểu nâng cao

Hệ thống kiểu của Rust có một số tính năng mà đến giờ chúng ta mới chỉ nhắc đến chứ chưa thảo luận. Trước tiên, chúng ta sẽ tìm hiểu newtype nói chung và xem xét vì sao chúng hữu ích với tư cách là các kiểu. Tiếp theo, chúng ta sẽ chuyển sang type alias, một tính năng tương tự newtype nhưng có ngữ nghĩa hơi khác. Chúng ta cũng sẽ thảo luận về kiểu `!` và các kiểu có kích thước động.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-the-newtype-pattern-for-type-safety-and-abstraction"></a>

### An toàn kiểu và tính trừu tượng với mẫu Newtype

Phần này giả định rằng bạn đã đọc phần trước [“Triển khai trait bên ngoài với mẫu Newtype”][newtype]<!-- ignore -->. Mẫu newtype cũng hữu ích cho những việc khác ngoài các trường hợp chúng ta đã thảo luận, bao gồm việc đảm bảo tĩnh rằng các giá trị không bao giờ bị nhầm lẫn và biểu thị đơn vị của một giá trị. Bạn đã thấy ví dụ về việc dùng newtype để biểu thị đơn vị trong Listing 20-16: Hãy nhớ lại rằng các struct `Millimeters` và `Meters` bọc các giá trị `u32` trong một newtype. Nếu viết một hàm có tham số kiểu `Millimeters`, chúng ta sẽ không thể biên dịch chương trình nếu vô tình gọi hàm đó với một giá trị kiểu `Meters` hoặc một giá trị `u32` thông thường.

Chúng ta cũng có thể dùng mẫu newtype để trừu tượng hóa một số chi tiết triển khai của kiểu: Kiểu mới có thể cung cấp một public API khác với API của kiểu bên trong vốn không được công khai.

Newtype cũng có thể ẩn phần triển khai bên trong. Ví dụ, chúng ta có thể cung cấp một kiểu `People` để bọc một `HashMap<i32, String>` lưu trữ ID của một người gắn với tên của họ. Mã sử dụng `People` chỉ tương tác với public API mà chúng ta cung cấp, chẳng hạn như một phương thức thêm chuỗi tên vào tập hợp `People`; đoạn mã đó không cần biết rằng bên trong chúng ta gán cho tên một ID `i32`. Mẫu newtype là một cách gọn nhẹ để đạt được tính đóng gói nhằm ẩn các chi tiết triển khai, như đã thảo luận trong phần [“Đóng gói để ẩn chi tiết triển khai”][encapsulation-that-hides-implementation-details]<!-- ignore --> ở Chương 18.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-type-synonyms-with-type-aliases"></a>

### Tên gọi khác của kiểu và Type Alias

Rust cho phép khai báo một _type alias_ để đặt tên khác cho một kiểu hiện có. Để làm điều này, chúng ta dùng từ khóa `type`. Ví dụ, chúng ta có thể tạo alias `Kilometers` cho `i32` như sau:

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-04-kilometers-alias/src/main.rs:here}}
```

Giờ đây, alias `Kilometers` là một _tên đồng nghĩa_ với `i32`; khác với các kiểu `Millimeters` và `Meters` mà chúng ta đã tạo trong Listing 20-16, `Kilometers` không phải là một kiểu mới riêng biệt. Các giá trị có kiểu `Kilometers` sẽ được xử lý giống như các giá trị kiểu `i32`:

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-04-kilometers-alias/src/main.rs:there}}
```

Vì `Kilometers` và `i32` là cùng một kiểu, chúng ta có thể cộng các giá trị thuộc cả hai kiểu và truyền các giá trị `Kilometers` cho những hàm nhận tham số `i32`. Tuy nhiên, khi dùng cách này, chúng ta không nhận được lợi ích kiểm tra kiểu như với mẫu newtype đã thảo luận trước đó. Nói cách khác, nếu nhầm lẫn các giá trị `Kilometers` và `i32` ở đâu đó, compiler sẽ không báo lỗi.

Trường hợp sử dụng chính của type alias là giảm sự lặp lại. Ví dụ, chúng ta có thể có một kiểu dài dòng như sau:

```rust,ignore
Box<dyn Fn() + Send + 'static>
```

Viết kiểu dài dòng này trong các chữ ký hàm và làm chú thích kiểu ở khắp nơi trong mã có thể gây mệt mỏi và dễ mắc lỗi. Hãy tưởng tượng một dự án đầy những đoạn mã như trong Listing 20-25.

<Listing number="20-25" caption="Using a long type in many places">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-25/src/main.rs:here}}
```

</Listing>

Type alias giúp mã này dễ quản lý hơn bằng cách giảm sự lặp lại. Trong Listing 20-26, chúng ta đã giới thiệu một alias tên là `Thunk` cho kiểu dài dòng đó và có thể thay mọi chỗ dùng kiểu này bằng alias ngắn hơn `Thunk`.

<Listing number="20-26" caption="Introducing a type alias, `Thunk`, to reduce repetition">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-26/src/main.rs:here}}
```

</Listing>

Mã này dễ đọc và dễ viết hơn nhiều! Chọn một tên có ý nghĩa cho type alias cũng có thể giúp truyền đạt ý định của bạn (_thunk_ là từ chỉ mã sẽ được đánh giá vào một thời điểm sau, nên đây là tên phù hợp cho một closure được lưu trữ).

Type alias cũng thường được dùng với kiểu `Result<T, E>` để giảm sự lặp lại. Hãy xét module `std::io` trong thư viện chuẩn. Các thao tác I/O thường trả về một `Result<T, E>` để xử lý những trường hợp thao tác thất bại. Thư viện này có một struct `std::io::Error` biểu thị mọi lỗi I/O có thể xảy ra. Nhiều hàm trong `std::io` sẽ trả về `Result<T, E>` với `E` là `std::io::Error`, chẳng hạn như các hàm sau trong trait `Write`:

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-05-write-trait/src/lib.rs}}
```

`Result<..., Error>` được lặp lại rất nhiều. Vì vậy, `std::io` có khai báo type alias sau:

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-06-result-alias/src/lib.rs:here}}
```

Vì khai báo này nằm trong module `std::io`, chúng ta có thể dùng alias đầy đủ `std::io::Result<T>`; tức là một `Result<T, E>` với `E` được điền là `std::io::Error`. Chữ ký hàm trong trait `Write` khi đó sẽ có dạng như sau:

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-06-result-alias/src/lib.rs:there}}
```

Type alias giúp ích theo hai cách: Nó giúp viết mã dễ hơn _và_ tạo ra một giao diện nhất quán trong toàn bộ `std::io`. Vì đây là một alias, nó chỉ là một `Result<T, E>` khác, nghĩa là chúng ta có thể dùng mọi phương thức hoạt động với `Result<T, E>` cho nó, cũng như cú pháp đặc biệt như toán tử `?`.

### Kiểu Never không bao giờ trả về

Rust có một kiểu đặc biệt tên là `!`, trong thuật ngữ lý thuyết kiểu được gọi là _kiểu rỗng_ vì nó không có giá trị nào. Chúng ta thích gọi nó là _kiểu never_ vì nó đứng ở vị trí kiểu trả về khi một hàm sẽ không bao giờ trả về. Dưới đây là một ví dụ:

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-07-never-type/src/lib.rs:here}}
```

Có thể đọc đoạn mã này là “hàm `bar` trả về never”. Các hàm trả về never được gọi là _hàm phân kỳ_. Chúng ta không thể tạo giá trị thuộc kiểu `!`, nên `bar` chắc chắn không bao giờ có thể trả về.

Nhưng một kiểu mà bạn không thể tạo giá trị thì có ích gì? Hãy nhớ lại mã trong Listing 2-5, một phần của trò chơi đoán số; chúng ta đã chép lại một đoạn trong Listing 20-27 dưới đây.

<Listing number="20-27" caption="A `match` with an arm that ends in `continue`">

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-05/src/main.rs:ch19}}
```

</Listing>

Khi đó, chúng ta đã bỏ qua một số chi tiết trong đoạn mã này. Trong phần [“Cấu trúc điều khiển `match`”][the-match-control-flow-construct]<!-- ignore --> ở Chương 6, chúng ta đã thảo luận rằng mọi nhánh `match` phải trả về cùng một kiểu. Vì vậy, chẳng hạn, đoạn mã sau sẽ không hoạt động:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-08-match-arms-different-types/src/main.rs:here}}
```

Kiểu của `guess` trong đoạn mã này sẽ phải vừa là số nguyên _vừa_ là chuỗi, nhưng Rust yêu cầu `guess` chỉ có một kiểu. Vậy `continue` trả về gì? Tại sao chúng ta được phép trả về một `u32` từ một nhánh, còn nhánh khác kết thúc bằng `continue` trong Listing 20-27?

Có lẽ bạn đã đoán ra, `continue` có giá trị `!`. Tức là khi Rust tính kiểu của `guess`, nó xét cả hai nhánh match: nhánh đầu có giá trị `u32`, còn nhánh sau có giá trị `!`. Vì `!` không bao giờ có thể có giá trị, Rust xác định rằng kiểu của `guess` là `u32`.

Cách mô tả chính thức cho hành vi này là các biểu thức kiểu `!` có thể được ép sang bất kỳ kiểu nào khác. Chúng ta được phép kết thúc nhánh `match` bằng `continue` vì `continue` không trả về giá trị; thay vào đó, nó chuyển quyền điều khiển về đầu vòng lặp, nên trong trường hợp `Err`, chúng ta không bao giờ gán giá trị cho `guess`.

Kiểu never cũng hữu ích với macro `panic!`. Hãy nhớ lại hàm `unwrap` mà chúng ta gọi trên các giá trị `Option<T>` để tạo ra một giá trị hoặc panic, với định nghĩa sau:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-09-unwrap-definition/src/lib.rs:here}}
```

Trong đoạn mã này, điều tương tự như với `match` trong Listing 20-27 xảy ra: Rust thấy rằng `val` có kiểu `T` và `panic!` có kiểu `!`, nên kết quả của toàn bộ biểu thức `match` là `T`. Đoạn mã này hoạt động vì `panic!` không tạo ra giá trị; nó kết thúc chương trình. Trong trường hợp `None`, chúng ta sẽ không trả về giá trị từ `unwrap`, nên đoạn mã này hợp lệ.

Một biểu thức cuối cùng có kiểu `!` là vòng lặp:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-10-loop-returns-never/src/main.rs:here}}
```

Ở đây, vòng lặp không bao giờ kết thúc, nên kiểu của biểu thức là `!`. Tuy nhiên, điều này sẽ không đúng nếu chúng ta thêm `break`, vì vòng lặp sẽ kết thúc khi đi đến `break`.

### Các kiểu có kích thước động và trait `Sized`

Rust cần biết một số chi tiết về các kiểu, chẳng hạn như cần cấp phát bao nhiêu bộ nhớ cho một giá trị thuộc kiểu cụ thể. Điều này khiến một phần trong hệ thống kiểu của Rust ban đầu hơi khó hiểu: khái niệm _kiểu có kích thước động_. Đôi khi còn được gọi là _DST_ hoặc _kiểu không có kích thước_, các kiểu này cho phép chúng ta viết mã sử dụng những giá trị mà chỉ có thể biết kích thước khi chương trình chạy.

Hãy cùng tìm hiểu chi tiết về một kiểu có kích thước động (dynamically sized type, DST) có tên là `str`, mà chúng ta đã dùng xuyên suốt cuốn sách. Đúng vậy, không phải `&str`, mà bản thân `str` mới là một DST. Trong nhiều trường hợp, chẳng hạn như khi lưu văn bản do người dùng nhập, chúng ta không thể biết chuỗi dài bao nhiêu cho đến khi chương trình chạy. Điều đó có nghĩa là chúng ta không thể tạo một biến có kiểu `str`, cũng không thể nhận một đối số có kiểu `str`. Hãy xem đoạn mã sau, đoạn mã này không hoạt động:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-11-cant-create-str/src/main.rs:here}}
```

Rust cần biết phải cấp phát bao nhiêu bộ nhớ cho mọi giá trị thuộc một kiểu nhất định, và mọi giá trị cùng kiểu phải dùng cùng một lượng bộ nhớ. Nếu Rust cho phép chúng ta viết đoạn mã này, hai giá trị `str` này sẽ cần chiếm cùng một lượng không gian. Nhưng chúng có độ dài khác nhau: `s1` cần 12 byte bộ nhớ, còn `s2` cần 15 byte. Đây là lý do không thể tạo một biến chứa kiểu có kích thước động.

Vậy chúng ta phải làm gì? Trong trường hợp này, bạn đã biết câu trả lời: Chúng ta đổi kiểu của `s1` và `s2` thành lát cắt chuỗi (`&str`) thay vì `str`. Hãy nhớ lại phần [“Lát cắt chuỗi”][string-slices]<!-- ignore --> ở Chương 4: cấu trúc dữ liệu lát cắt chỉ lưu vị trí bắt đầu và độ dài của lát cắt. Vì vậy, mặc dù `&T` là một giá trị đơn lưu địa chỉ bộ nhớ nơi `T` được đặt, lát cắt chuỗi lại gồm _hai_ giá trị: địa chỉ của `str` và độ dài của nó. Do đó, chúng ta có thể biết kích thước của một giá trị lát cắt chuỗi tại thời điểm biên dịch: nó bằng hai lần độ dài của một `usize`. Nói cách khác, chúng ta luôn biết kích thước của lát cắt chuỗi, bất kể chuỗi mà nó tham chiếu dài đến đâu. Nhìn chung, đây là cách sử dụng các kiểu có kích thước động trong Rust: chúng có thêm một phần siêu dữ liệu lưu kích thước của thông tin động. Quy tắc vàng của các kiểu có kích thước động là chúng ta luôn phải đặt giá trị của các kiểu này phía sau một loại con trỏ nào đó.

Chúng ta có thể kết hợp `str` với đủ loại con trỏ: chẳng hạn như `Box<str>` hoặc `Rc<str>`. Thực ra, bạn đã từng thấy điều này, nhưng với một kiểu có kích thước động khác: trait. Mọi trait đều là một kiểu có kích thước động mà chúng ta có thể tham chiếu bằng cách dùng tên của trait. Trong phần [“Dùng đối tượng trait để trừu tượng hóa hành vi dùng chung”][using-trait-objects-to-abstract-over-shared-behavior]<!--
ignore --> ở Chương 18, chúng ta đã đề cập rằng để dùng trait làm đối tượng trait, ta phải đặt chúng phía sau một con trỏ, chẳng hạn như `&dyn Trait` hoặc `Box<dyn
Trait>` (`Rc<dyn Trait>` cũng hoạt động).

Để làm việc với DST, Rust cung cấp trait `Sized` nhằm xác định liệu kích thước của một kiểu có được biết tại thời điểm biên dịch hay không. Trait này được tự động triển khai cho mọi kiểu có kích thước được biết tại thời điểm biên dịch. Ngoài ra, Rust ngầm thêm ràng buộc trên `Sized` vào mọi hàm generic. Nghĩa là, một định nghĩa hàm generic như sau:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-12-generic-fn-definition/src/lib.rs}}
```

thực chất được xử lý như thể chúng ta đã viết như sau:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-13-generic-implicit-sized-bound/src/lib.rs}}
```

Theo mặc định, các hàm generic chỉ hoạt động với những kiểu có kích thước được biết tại thời điểm biên dịch. Tuy nhiên, bạn có thể dùng cú pháp đặc biệt sau để nới lỏng giới hạn này:

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-14-generic-maybe-sized/src/lib.rs}}
```

Ràng buộc trait trên `?Sized` có nghĩa là “`T` có thể là hoặc không phải là `Sized`”, và ký hiệu này ghi đè mặc định rằng các kiểu generic phải có kích thước được biết tại thời điểm biên dịch. Cú pháp `?Trait` với ý nghĩa này chỉ dùng được cho `Sized`, chứ không áp dụng cho trait nào khác.

Cũng lưu ý rằng chúng ta đã đổi kiểu của tham số `t` từ `T` thành `&T`. Vì kiểu này có thể không phải là `Sized`, chúng ta cần dùng nó phía sau một loại con trỏ nào đó. Trong trường hợp này, chúng ta chọn một tham chiếu.

Tiếp theo, chúng ta sẽ nói về hàm và closure!

[encapsulation-that-hides-implementation-details]: ch18-01-what-is-oo.html#encapsulation-that-hides-implementation-details
[string-slices]: ch04-03-slices.html#string-slices
[the-match-control-flow-construct]: ch06-02-match.html#the-match-control-flow-construct
[using-trait-objects-to-abstract-over-shared-behavior]: ch18-02-trait-objects.html#using-trait-objects-to-abstract-over-shared-behavior
[newtype]: ch20-02-advanced-traits.html#implementing-external-traits-with-the-newtype-pattern