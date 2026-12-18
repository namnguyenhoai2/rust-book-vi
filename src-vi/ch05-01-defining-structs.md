## Định nghĩa và khởi tạo struct

Struct tương tự tuple, được đề cập trong phần [“Kiểu Tuple”][tuples]<!--
ignore -->, ở chỗ cả hai đều chứa nhiều giá trị có liên quan với nhau. Giống như tuple, các thành phần của struct có thể thuộc những kiểu khác nhau. Khác với tuple, trong struct, bạn sẽ đặt tên cho từng thành phần dữ liệu để làm rõ ý nghĩa của các giá trị. Việc đặt tên này giúp struct linh hoạt hơn tuple: Bạn không cần dựa vào thứ tự dữ liệu để xác định hoặc truy cập các giá trị của một instance.

Để định nghĩa một struct, chúng ta nhập từ khóa `struct` rồi đặt tên cho toàn bộ struct. Tên struct nên mô tả ý nghĩa của các thành phần dữ liệu được nhóm lại với nhau. Sau đó, bên trong cặp dấu ngoặc nhọn, chúng ta định nghĩa tên và kiểu của các thành phần dữ liệu, gọi là _field_. Ví dụ, Listing 5-1 cho thấy một struct lưu trữ thông tin về tài khoản người dùng.

<Listing number="5-1" file-name="src/main.rs" caption="A `User` struct definition">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-01/src/main.rs:here}}
```

</Listing>

Để sử dụng một struct sau khi định nghĩa, chúng ta tạo một _instance_ của struct đó bằng cách chỉ định các giá trị cụ thể cho từng field. Chúng ta tạo instance bằng cách nêu tên struct, rồi thêm cặp dấu ngoặc nhọn chứa các cặp _`key:
value`_, trong đó key là tên của các field còn value là dữ liệu chúng ta muốn lưu trong các field đó. Chúng ta không cần chỉ định các field theo cùng thứ tự đã khai báo trong struct. Nói cách khác, định nghĩa struct giống như một mẫu tổng quát cho kiểu, còn các instance điền dữ liệu cụ thể vào mẫu đó để tạo ra các giá trị thuộc kiểu này. Ví dụ, chúng ta có thể khai báo một người dùng cụ thể như trong Listing 5-2.

<Listing number="5-2" file-name="src/main.rs" caption="Creating an instance of the `User` struct">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-02/src/main.rs:here}}
```

</Listing>

Để lấy một giá trị cụ thể từ struct, chúng ta dùng ký pháp dấu chấm. Ví dụ, để truy cập địa chỉ email của người dùng này, chúng ta dùng `user1.email`. Nếu instance có thể thay đổi, chúng ta có thể thay đổi một giá trị bằng cách dùng ký pháp dấu chấm và gán giá trị cho một field cụ thể. Listing 5-3 cho thấy cách thay đổi giá trị trong field `email` của một instance `User` có thể thay đổi.

<Listing number="5-3" file-name="src/main.rs" caption="Changing the value in the `email` field of a `User` instance">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-03/src/main.rs:here}}
```

</Listing>

Lưu ý rằng toàn bộ instance phải có thể thay đổi; Rust không cho phép chúng ta chỉ đánh dấu một số field là có thể thay đổi. Cũng như với mọi biểu thức, chúng ta có thể tạo một instance mới của struct làm biểu thức cuối cùng trong thân hàm để ngầm trả về instance mới đó.

Listing 5-4 cho thấy một hàm `build_user` trả về một instance `User` với email và tên người dùng đã cho. Field `active` nhận giá trị `true`, còn `sign_in_count` nhận giá trị `1`.

<Listing number="5-4" file-name="src/main.rs" caption="A `build_user` function that takes an email and username and returns a `User` instance">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-04/src/main.rs:here}}
```

</Listing>

Việc đặt tên tham số hàm trùng với tên field của struct là hợp lý, nhưng phải lặp lại tên field `email` và `username` cùng các biến thì hơi rườm rà. Nếu struct có nhiều field hơn, việc lặp lại từng tên sẽ càng phiền phức. May là có một cách viết tắt tiện lợi!

<!-- Old headings. Do not remove or links may break. -->

<a id="using-the-field-init-shorthand-when-variables-and-fields-have-the-same-name"></a>

### Dùng cú pháp viết tắt khởi tạo field

Vì tên tham số và tên field của struct trong Listing 5-4 hoàn toàn giống nhau, chúng ta có thể dùng cú pháp _viết tắt khởi tạo field_ để viết lại `build_user` sao cho hoạt động chính xác như cũ nhưng không phải lặp lại `username` và `email`, như trong Listing 5-5.

<Listing number="5-5" file-name="src/main.rs" caption="A `build_user` function that uses field init shorthand because the `username` and `email` parameters have the same name as struct fields">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-05/src/main.rs:here}}
```

</Listing>

Ở đây, chúng ta tạo một instance mới của struct `User`, có field tên là `email`. Chúng ta muốn đặt giá trị của field `email` bằng giá trị trong tham số `email` của hàm `build_user`. Vì field `email` và tham số `email` có cùng tên, chúng ta chỉ cần viết `email` thay vì `email: email`.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-instances-from-other-instances-with-struct-update-syntax"></a>

### Tạo instance bằng cú pháp cập nhật struct

Thông thường, việc tạo một instance mới của struct bao gồm hầu hết giá trị từ một instance khác cùng kiểu nhưng thay đổi một vài giá trị là rất hữu ích. Bạn có thể làm việc này bằng cú pháp cập nhật struct.

Trước tiên, trong Listing 5-6, chúng ta trình bày cách tạo một instance `User` mới trong `user2` theo cách thông thường, không dùng cú pháp cập nhật. Chúng ta đặt giá trị mới cho `email` nhưng dùng các giá trị còn lại từ `user1`, instance đã được tạo trong Listing 5-2.

<Listing number="5-6" file-name="src/main.rs" caption="Creating a new `User` instance using all but one of the values from `user1`">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-06/src/main.rs:here}}
```

</Listing>

Như trong Listing 5-7, chúng ta có thể đạt được kết quả tương tự với ít mã hơn bằng cú pháp cập nhật struct. Cú pháp `..` chỉ định rằng các field còn lại chưa được đặt giá trị tường minh sẽ có cùng giá trị với các field trong instance đã cho.

<Listing number="5-7" file-name="src/main.rs" caption="Using struct update syntax to set a new `email` value for a `User` instance but to use the rest of the values from `user1`">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/listing-05-07/src/main.rs:here}}
```

</Listing>

Mã trong Listing 5-7 cũng tạo một instance trong `user2` có giá trị `email` khác, nhưng có cùng giá trị cho các field `username`, `active` và `sign_in_count` như trong `user1`. `..user1` phải nằm cuối để chỉ định rằng mọi field còn lại sẽ nhận giá trị từ field tương ứng trong `user1`, nhưng chúng ta có thể chọn chỉ định giá trị cho bao nhiêu field tùy ý, theo bất kỳ thứ tự nào, bất kể thứ tự các field trong định nghĩa struct.

Lưu ý rằng cú pháp cập nhật struct dùng `=` như một phép gán; lý do là cú pháp này di chuyển dữ liệu, giống như điều chúng ta đã thấy trong phần [“Biến và dữ liệu tương tác với Move”][move]<!-- ignore -->. Trong ví dụ này, chúng ta không còn dùng được `user1` sau khi tạo `user2`, vì `String` trong field `username` của `user1` đã được chuyển vào `user2`. Nếu chúng ta gán cho `user2` các giá trị `String` mới cho cả `email` và `username`, và do đó chỉ dùng các giá trị `active` và `sign_in_count` từ `user1`, thì `user1` vẫn hợp lệ sau khi tạo `user2`. Cả `active` và `sign_in_count` đều là kiểu triển khai trait `Copy`, nên hành vi được thảo luận trong phần [“Dữ liệu chỉ nằm trên stack: Copy”][copy]<!-- ignore --> sẽ được áp dụng. Chúng ta cũng vẫn dùng được `user1.email` trong ví dụ này, vì giá trị của nó không bị di chuyển ra khỏi `user1`.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-tuple-structs-without-named-fields-to-create-different-types"></a>

### Tạo các kiểu khác nhau bằng tuple struct

Rust cũng hỗ trợ các struct trông giống tuple, được gọi là _tuple struct_. Tuple struct có thêm ý nghĩa từ tên struct nhưng không đặt tên cho các field; thay vào đó, chúng chỉ có kiểu của các field. Tuple struct hữu ích khi bạn muốn đặt tên cho toàn bộ tuple và biến tuple thành một kiểu khác với các tuple khác, cũng như khi việc đặt tên từng field như trong struct thông thường sẽ dài dòng hoặc dư thừa.

Để định nghĩa một tuple struct, hãy bắt đầu bằng từ khóa `struct`, tiếp theo là tên struct rồi đến các kiểu trong tuple. Ví dụ, ở đây chúng ta định nghĩa và sử dụng hai tuple struct có tên `Color` và `Point`:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-01-tuple-structs/src/main.rs}}
```

</Listing>

Lưu ý rằng các giá trị `black` và `origin` có kiểu khác nhau vì chúng là instance của hai tuple struct khác nhau. Mỗi struct bạn định nghĩa là một kiểu riêng, ngay cả khi các field trong struct có thể cùng kiểu. Ví dụ, một hàm nhận tham số kiểu `Color` không thể nhận `Point` làm đối số, dù cả hai kiểu đều gồm ba giá trị `i32`. Còn lại, instance của tuple struct tương tự tuple ở chỗ bạn có thể phân rã chúng thành từng thành phần riêng lẻ và dùng `.` theo sau là chỉ mục để truy cập một giá trị riêng lẻ. Khác với tuple, khi phân rã tuple struct, bạn phải nêu tên kiểu của struct. Ví dụ, chúng ta sẽ viết `let Point(x, y, z) = origin;` để phân rã các giá trị trong điểm `origin` thành các biến có tên `x`, `y` và `z`.

<!-- Old headings. Do not remove or links may break. -->

<a id="unit-like-structs-without-any-fields"></a>

### Định nghĩa struct dạng đơn vị

Bạn cũng có thể định nghĩa struct không có field nào! Các struct này được gọi là _struct dạng đơn vị_ vì chúng hoạt động tương tự `()`, kiểu đơn vị đã được đề cập trong phần [“Kiểu Tuple”][tuples]<!-- ignore -->. Struct dạng đơn vị có thể hữu ích khi bạn cần triển khai một trait cho một kiểu nào đó nhưng không có dữ liệu nào muốn lưu trữ trong chính kiểu đó. Chúng ta sẽ thảo luận về trait trong Chương 10. Sau đây là ví dụ khai báo và khởi tạo một struct dạng đơn vị có tên `AlwaysEqual`:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch05-using-structs-to-structure-related-data/no-listing-04-unit-like-structs/src/main.rs}}
```

</Listing>

Để định nghĩa `AlwaysEqual`, chúng ta dùng từ khóa `struct`, tên mà ta muốn đặt, rồi đến dấu chấm phẩy. Không cần dấu ngoặc nhọn hay dấu ngoặc đơn! Sau đó, ta có thể lấy một thực thể của `AlwaysEqual` vào biến `subject` theo cách tương tự: dùng tên đã định nghĩa mà không cần dấu ngoặc nhọn hay dấu ngoặc đơn. Hãy tưởng tượng rằng sau này ta sẽ triển khai hành vi cho kiểu này sao cho mọi thực thể của `AlwaysEqual` luôn bằng mọi thực thể của bất kỳ kiểu nào khác, chẳng hạn để có kết quả xác định phục vụ mục đích kiểm thử. Ta sẽ không cần dữ liệu nào để triển khai hành vi đó! Trong Chương 10, bạn sẽ thấy cách định nghĩa trait và triển khai chúng cho bất kỳ kiểu nào, bao gồm cả struct dạng unit (unit-like struct).

> ### Quyền sở hữu dữ liệu của Struct
>
> Trong định nghĩa struct `User` ở Listing 5-1, chúng ta dùng kiểu `String` được sở hữu thay vì kiểu string slice `&str`. Đây là lựa chọn có chủ ý, vì chúng ta muốn mỗi thực thể của struct này sở hữu toàn bộ dữ liệu của nó và dữ liệu đó luôn hợp lệ chừng nào toàn bộ struct còn hợp lệ.
>
> Struct cũng có thể lưu các tham chiếu đến dữ liệu do một thứ khác sở hữu, nhưng để làm vậy cần sử dụng _lifetime_, một tính năng của Rust mà chúng ta sẽ thảo luận trong Chương 10. Lifetime đảm bảo rằng dữ liệu được struct tham chiếu đến vẫn hợp lệ chừng nào struct còn hợp lệ. Giả sử bạn thử lưu một tham chiếu trong struct mà không chỉ định lifetime, như ví dụ sau trong *src/main.rs*; cách này sẽ không hoạt động:
>
> <Listing file-name="src/main.rs">
>
> <!-- CAN'T EXTRACT SEE https://github.com/rust-lang/mdBook/issues/1127 -->
>
> ```rust,ignore,does_not_compile
> struct User {
>     active: bool,
>     username: &str,
>     email: &str,
>     sign_in_count: u64,
> }
>
> fn main() {
>     let user1 = User {
>         active: true,
>         username: "someusername123",
>         email: "someone@example.com",
>         sign_in_count: 1,
>     };
> }
> ```
>
> </Listing>
>
> Trình biên dịch sẽ báo rằng cần có các bộ chỉ định lifetime:
>
> ```console
> $ cargo run
>    Compiling structs v0.1.0 (file:///projects/structs)
> error[E0106]: missing lifetime specifier
>  --> src/main.rs:3:15
>   |
> 3 |     username: &str,
>   |               ^ expected named lifetime parameter
>   |
> help: consider introducing a named lifetime parameter
>   |
> 1 ~ struct User<'a> {
> 2 |     active: bool,
> 3 ~     username: &'a str,
>   |
>
> error[E0106]: missing lifetime specifier
>  --> src/main.rs:4:12
>   |
> 4 |     email: &str,
>   |            ^ expected named lifetime parameter
>   |
> help: consider introducing a named lifetime parameter
>   |
> 1 ~ struct User<'a> {
> 2 |     active: bool,
> 3 |     username: &str,
> 4 ~     email: &'a str,
>   |
>
> For more information about this error, try `rustc --explain E0106`.
> error: could not compile `structs` (bin "structs") due to 2 previous errors
> ```
>
> Trong Chương 10, chúng ta sẽ thảo luận cách sửa các lỗi này để bạn có thể lưu tham chiếu trong struct. Còn bây giờ, chúng ta sẽ sửa những lỗi như thế này bằng cách dùng các kiểu sở hữu như `String` thay vì các tham chiếu như `&str`.

<!-- manual-regeneration
for the error above
after running update-rustc.sh:
pbcopy < listings/ch05-using-structs-to-structure-related-data/no-listing-02-reference-in-struct/output.txt
paste above
add `> ` before every line -->

[tuples]: ch03-02-data-types.html#the-tuple-type
[move]: ch04-01-what-is-ownership.html#variables-and-data-interacting-with-move
[copy]: ch04-01-what-is-ownership.html#stack-only-data-copy