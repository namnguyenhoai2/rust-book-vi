## Xác thực tham chiếu bằng vòng đời

Vòng đời là một dạng generic khác mà chúng ta đã sử dụng. Thay vì đảm bảo một kiểu có hành vi mong muốn, vòng đời đảm bảo các tham chiếu vẫn hợp lệ trong khoảng thời gian chúng ta cần.

Một chi tiết chúng ta chưa thảo luận trong phần [“Tham chiếu và Mượn”][references-and-borrowing]<!-- ignore --> ở Chương 4 là mọi tham chiếu trong Rust đều có một vòng đời, tức phạm vi mà tham chiếu đó còn hợp lệ. Phần lớn thời gian, vòng đời được ngầm định và suy luận, giống như kiểu thường được suy luận. Chúng ta chỉ cần chú thích kiểu khi có thể có nhiều kiểu khác nhau. Tương tự, chúng ta cần chú thích vòng đời khi vòng đời của các tham chiếu có thể liên hệ với nhau theo một vài cách khác nhau. Rust yêu cầu chúng ta chú thích các mối quan hệ này bằng tham số vòng đời generic để đảm bảo những tham chiếu thực sự được dùng lúc runtime chắc chắn hợp lệ.

Chú thích vòng đời thậm chí không phải là khái niệm mà hầu hết ngôn ngữ lập trình khác có, nên ban đầu bạn sẽ thấy xa lạ. Mặc dù trong chương này chúng ta không đề cập toàn bộ về vòng đời, chúng ta sẽ thảo luận các cách phổ biến mà bạn có thể gặp cú pháp vòng đời để bạn làm quen với khái niệm này.

<!-- Old headings. Do not remove or links may break. -->

<a id="preventing-dangling-references-with-lifetimes"></a>

### Tham chiếu treo

Mục tiêu chính của vòng đời là ngăn tham chiếu treo, vốn sẽ khiến chương trình tham chiếu đến dữ liệu khác với dữ liệu mà nó dự định tham chiếu nếu được phép tồn tại. Hãy xem chương trình trong Liệt kê 10-16, có một phạm vi bên ngoài và một phạm vi bên trong.

<Listing number="10-16" caption="An attempt to use a reference whose value has gone out of scope">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-16/src/main.rs}}
```

</Listing>

> Lưu ý: Các ví dụ trong Liệt kê 10-16, 10-17 và 10-23 khai báo biến mà không gán giá trị ban đầu cho chúng, vì vậy tên biến tồn tại trong phạm vi bên ngoài. Thoạt nhìn, điều này có vẻ mâu thuẫn với việc Rust không có giá trị null. Tuy nhiên, nếu thử sử dụng một biến trước khi gán giá trị cho nó, chúng ta sẽ gặp lỗi lúc biên dịch, cho thấy Rust quả thật không cho phép giá trị null.

Phạm vi bên ngoài khai báo một biến tên là `r` mà không gán giá trị ban đầu, còn phạm vi bên trong khai báo một biến tên là `x` với giá trị ban đầu là `5`. Bên trong phạm vi bên trong, chúng ta thử đặt giá trị của `r` thành tham chiếu đến `x`. Sau đó, phạm vi bên trong kết thúc và chúng ta thử in giá trị trong `r`. Đoạn mã này không biên dịch được, vì giá trị mà `r` tham chiếu đến đã ra khỏi phạm vi trước khi chúng ta thử sử dụng nó. Đây là thông báo lỗi:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-16/output.txt}}
```

Thông báo lỗi cho biết biến `x` “không tồn tại đủ lâu”. Lý do là `x` sẽ ra khỏi phạm vi khi phạm vi bên trong kết thúc ở dòng 7. Nhưng `r` vẫn hợp lệ trong phạm vi bên ngoài; vì phạm vi của nó lớn hơn, ta nói rằng nó “tồn tại lâu hơn”. Nếu Rust cho phép đoạn mã này hoạt động, `r` sẽ tham chiếu đến vùng nhớ đã được giải phóng khi `x` ra khỏi phạm vi, và mọi thao tác chúng ta thử thực hiện với `r` đều sẽ không hoạt động chính xác. Vậy Rust xác định đoạn mã này không hợp lệ bằng cách nào? Rust sử dụng trình kiểm tra mượn.

### Trình kiểm tra mượn

Trình biên dịch Rust có một _trình kiểm tra mượn_ để so sánh các phạm vi và xác định xem mọi lượt mượn có hợp lệ hay không. Liệt kê 10-17 trình bày cùng đoạn mã như Liệt kê 10-16, nhưng có chú thích thể hiện vòng đời của các biến.

<Listing number="10-17" caption="Annotations of the lifetimes of `r` and `x`, named `'a` and `'b`, respectively">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-17/src/main.rs}}
```

</Listing>

Ở đây, chúng ta đã chú thích vòng đời của `r` là `'a` và vòng đời của `x` là `'b`. Như bạn thấy, khối `'b` bên trong nhỏ hơn nhiều so với khối vòng đời `'a` bên ngoài. Khi biên dịch, Rust so sánh độ dài của hai vòng đời và nhận thấy `r` có vòng đời `'a`, nhưng lại tham chiếu đến vùng nhớ có vòng đời `'b`. Chương trình bị từ chối vì `'b` ngắn hơn `'a`: đối tượng được tham chiếu không tồn tại lâu bằng tham chiếu.

Liệt kê 10-18 sửa đoạn mã để không còn tham chiếu treo và biên dịch mà không có lỗi.

<Listing number="10-18" caption="A valid reference because the data has a longer lifetime than the reference">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-18/src/main.rs}}
```

</Listing>

Ở đây, `x` có vòng đời `'b`, trong trường hợp này dài hơn `'a`. Điều này có nghĩa là `r` có thể tham chiếu đến `x`, vì Rust biết tham chiếu trong `r` sẽ luôn hợp lệ chừng nào `x` còn hợp lệ.

Giờ bạn đã biết vòng đời của các tham chiếu nằm ở đâu và cách Rust phân tích vòng đời để đảm bảo các tham chiếu luôn hợp lệ, hãy cùng tìm hiểu vòng đời generic trong tham số và giá trị trả về của hàm.

### Vòng đời generic trong hàm

Chúng ta sẽ viết một hàm trả về lát cắt chuỗi dài hơn trong hai lát cắt chuỗi. Hàm này nhận hai lát cắt chuỗi và trả về một lát cắt chuỗi duy nhất. Sau khi triển khai hàm `longest`, đoạn mã trong Liệt kê 10-19 sẽ in ra `The longest string is abcd`.

<Listing number="10-19" file-name="src/main.rs" caption="A `main` function that calls the `longest` function to find the longer of two string slices">

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-19/src/main.rs}}
```

</Listing>

Lưu ý rằng chúng ta muốn hàm nhận các lát cắt chuỗi, vốn là tham chiếu, thay vì các chuỗi, vì chúng ta không muốn hàm `longest` nhận quyền sở hữu các tham số. Hãy xem phần [“Lát cắt chuỗi làm tham số”][string-slices-as-parameters]<!-- ignore --> trong Chương 4 để biết thêm lý do vì sao các tham số dùng trong Liệt kê 10-19 là những tham số chúng ta cần.

Nếu thử triển khai hàm `longest` như trong Liệt kê 10-20, đoạn mã sẽ không biên dịch được.

<Listing number="10-20" file-name="src/main.rs" caption="An implementation of the `longest` function that returns the longer of two string slices but does not yet compile">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-20/src/main.rs:here}}
```

</Listing>

Thay vào đó, chúng ta nhận được lỗi sau liên quan đến vòng đời:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-20/output.txt}}
```

Phần trợ giúp cho biết kiểu trả về cần có tham số vòng đời generic, vì Rust không thể xác định tham chiếu được trả về trỏ đến `x` hay `y`. Thực ra, chính chúng ta cũng không biết, vì khối `if` trong thân hàm này trả về tham chiếu đến `x`, còn khối `else` trả về tham chiếu đến `y`!

Khi định nghĩa hàm này, chúng ta không biết những giá trị cụ thể nào sẽ được truyền vào, nên không biết trường hợp `if` hay trường hợp `else` sẽ được thực thi. Chúng ta cũng không biết vòng đời cụ thể của các tham chiếu sẽ được truyền vào, nên không thể xem xét các phạm vi như trong Liệt kê 10-17 và 10-18 để xác định liệu tham chiếu được trả về có luôn hợp lệ hay không. Trình kiểm tra mượn cũng không thể xác định điều này, vì nó không biết vòng đời của `x` và `y` liên hệ thế nào với vòng đời của giá trị trả về. Để sửa lỗi này, chúng ta sẽ thêm các tham số vòng đời generic nhằm xác định mối quan hệ giữa các tham chiếu, để trình kiểm tra mượn có thể tiến hành phân tích.

### Cú pháp chú thích vòng đời

Chú thích vòng đời không làm thay đổi thời gian tồn tại của bất kỳ tham chiếu nào. Thay vào đó, chúng mô tả mối quan hệ giữa vòng đời của nhiều tham chiếu mà không ảnh hưởng đến vòng đời của chúng. Cũng như hàm có thể nhận bất kỳ kiểu nào khi chữ ký khai báo tham số kiểu generic, hàm có thể nhận các tham chiếu với bất kỳ vòng đời nào bằng cách khai báo tham số vòng đời generic.

Chú thích vòng đời có cú pháp hơi khác thường: Tên của tham số vòng đời phải bắt đầu bằng dấu nháy đơn (`'`) và thường được viết bằng chữ thường, thật ngắn gọn, giống như kiểu generic. Hầu hết mọi người dùng tên `'a` cho chú thích vòng đời đầu tiên. Chúng ta đặt chú thích tham số vòng đời sau `&` của tham chiếu, dùng dấu cách để tách chú thích khỏi kiểu của tham chiếu.

Dưới đây là một số ví dụ—tham chiếu đến `i32` không có tham số vòng đời, tham chiếu đến `i32` có tham số vòng đời tên là `'a`, và tham chiếu có thể thay đổi đến `i32` cũng có vòng đời `'a`:

```rust,ignore
&i32        // a reference
&'a i32     // a reference with an explicit lifetime
&'a mut i32 // a mutable reference with an explicit lifetime
```

Một chú thích vòng đời đứng riêng không có nhiều ý nghĩa, vì các chú thích này nhằm cho Rust biết các tham số vòng đời generic của nhiều tham chiếu liên hệ với nhau như thế nào. Hãy cùng xem xét mối quan hệ giữa các chú thích vòng đời trong ngữ cảnh của hàm `longest`.

<!-- Old headings. Do not remove or links may break. -->

<a id="lifetime-annotations-in-function-signatures"></a>

### Trong chữ ký hàm

Để dùng chú thích vòng đời trong chữ ký hàm, chúng ta cần khai báo các tham số vòng đời generic bên trong dấu ngoặc nhọn, giữa tên hàm và danh sách tham số, giống như khi khai báo tham số kiểu generic.

Chúng ta muốn chữ ký thể hiện ràng buộc sau: Tham chiếu được trả về sẽ hợp lệ chừng nào cả hai tham số còn hợp lệ. Đây là mối quan hệ giữa vòng đời của các tham số và giá trị trả về. Chúng ta sẽ đặt tên vòng đời là `'a`, rồi thêm nó vào từng tham chiếu như trong Liệt kê 10-21.

<Listing number="10-21" file-name="src/main.rs" caption="The `longest` function definition specifying that all the references in the signature must have the same lifetime `'a`">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-21/src/main.rs:here}}
```

</Listing>

Đoạn mã này sẽ biên dịch và cho ra kết quả mong muốn khi dùng với hàm `main` trong Liệt kê 10-19.

Chữ ký hàm giờ cho Rust biết rằng với một lifetime `'a` nào đó, hàm nhận hai tham số, cả hai đều là lát cắt chuỗi có lifetime ít nhất dài bằng `'a`. Chữ ký hàm cũng cho Rust biết lát cắt chuỗi được trả về từ hàm sẽ có lifetime ít nhất dài bằng `'a`. Trên thực tế, điều này có nghĩa là lifetime của tham chiếu được hàm `longest` trả về bằng lifetime ngắn hơn trong các giá trị mà đối số của hàm tham chiếu đến. Đây là những mối quan hệ mà chúng ta muốn Rust sử dụng khi phân tích đoạn mã này.

Hãy nhớ rằng, khi chỉ định các tham số lifetime trong chữ ký hàm này, chúng ta không thay đổi lifetime của bất kỳ giá trị nào được truyền vào hoặc trả về. Thay vào đó, chúng ta quy định rằng borrow checker phải từ chối mọi giá trị không tuân theo các ràng buộc này. Lưu ý rằng hàm `longest` không cần biết chính xác `x` và `y` sẽ tồn tại trong bao lâu, mà chỉ cần biết rằng có thể thay thế `'a` bằng một phạm vi nào đó thỏa mãn chữ ký hàm này.

Khi chú thích lifetime trong hàm, các chú thích được đặt trong chữ ký hàm, không phải phần thân hàm. Các chú thích lifetime trở thành một phần của hợp đồng hàm, tương tự như các kiểu dữ liệu trong chữ ký. Việc đưa hợp đồng về lifetime vào chữ ký hàm giúp đơn giản hóa quá trình phân tích mà trình biên dịch Rust thực hiện. Nếu có vấn đề với cách chú thích hàm hoặc cách gọi hàm, lỗi của trình biên dịch có thể chỉ ra chính xác hơn phần mã và các ràng buộc liên quan. Ngược lại, nếu trình biên dịch Rust tự suy luận nhiều hơn về những mối quan hệ lifetime mà chúng ta dự định, nó có thể chỉ chỉ ra được một chỗ sử dụng mã cách nguyên nhân gây ra vấn đề nhiều bước.

Khi truyền các tham chiếu cụ thể vào `longest`, lifetime cụ thể được thay thế cho `'a` là phần phạm vi của `x` trùng với phạm vi của `y`. Nói cách khác, lifetime tổng quát `'a` sẽ nhận lifetime cụ thể bằng lifetime ngắn hơn trong các lifetime của `x` và `y`. Vì chúng ta đã chú thích tham chiếu được trả về bằng cùng tham số lifetime `'a`, tham chiếu được trả về cũng chỉ hợp lệ trong khoảng thời gian bằng lifetime ngắn hơn trong các lifetime của `x` và `y`.

Hãy xem các chú thích lifetime giới hạn hàm `longest` như thế nào bằng cách truyền vào các tham chiếu có lifetime cụ thể khác nhau. Ví dụ đơn giản trong Listing 10-22 minh họa điều này.

<Listing number="10-22" file-name="src/main.rs" caption="Using the `longest` function with references to `String` values that have different concrete lifetimes">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-22/src/main.rs:here}}
```

</Listing>

Trong ví dụ này, `string1` hợp lệ đến hết phạm vi bên ngoài, `string2` hợp lệ đến hết phạm vi bên trong, còn `result` tham chiếu đến một giá trị hợp lệ đến hết phạm vi bên trong. Chạy đoạn mã này, bạn sẽ thấy borrow checker chấp thuận: mã sẽ biên dịch và in ra `The longest string is long string is long`.

Tiếp theo, hãy thử một ví dụ cho thấy lifetime của tham chiếu trong `result` phải là lifetime ngắn hơn trong hai đối số. Chúng ta sẽ chuyển khai báo biến `result` ra ngoài phạm vi bên trong nhưng vẫn để phép gán giá trị cho biến `result` bên trong phạm vi chứa `string2`. Sau đó, chúng ta sẽ chuyển `println!` sử dụng `result` ra ngoài phạm vi bên trong, đến sau khi phạm vi bên trong kết thúc. Mã trong Listing 10-23 sẽ không biên dịch.

<Listing number="10-23" file-name="src/main.rs" caption="Attempting to use `result` after `string2` has gone out of scope">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-23/src/main.rs:here}}
```

</Listing>

Khi thử biên dịch đoạn mã này, chúng ta sẽ gặp lỗi sau:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-23/output.txt}}
```

Lỗi cho biết để `result` hợp lệ tại câu lệnh `println!`, thì `string2` phải hợp lệ đến hết phạm vi bên ngoài. Rust biết điều này vì chúng ta đã chú thích lifetime của các tham số và giá trị trả về của hàm bằng cùng tham số lifetime `'a`.

Là con người, chúng ta có thể nhìn vào đoạn mã này và thấy rằng `string1` tồn tại lâu hơn `string2`, do đó `result` sẽ chứa một tham chiếu đến `string1`. Vì `string1` vẫn chưa ra khỏi phạm vi, tham chiếu đến `string1` sẽ vẫn hợp lệ tại câu lệnh `println!`. Tuy nhiên, trong trường hợp này, trình biên dịch không thể nhận ra rằng tham chiếu là hợp lệ. Chúng ta đã nói với Rust rằng lifetime của tham chiếu được hàm `longest` trả về bằng lifetime ngắn hơn trong các lifetime của những tham chiếu được truyền vào. Vì vậy, borrow checker không cho phép mã trong Listing 10-23, vì có khả năng tham chiếu không hợp lệ.

Hãy thử thiết kế thêm các thí nghiệm bằng cách thay đổi giá trị và lifetime của những tham chiếu được truyền vào hàm `longest`, cũng như cách sử dụng tham chiếu được trả về. Trước khi biên dịch, hãy dự đoán xem các thí nghiệm của bạn có vượt qua borrow checker hay không; sau đó kiểm tra xem dự đoán có đúng không!

<!-- Old headings. Do not remove or links may break. -->

<a id="thinking-in-terms-of-lifetimes"></a>

### Các mối quan hệ

Cách bạn cần chỉ định các tham số lifetime phụ thuộc vào việc hàm của bạn làm gì. Ví dụ, nếu chúng ta thay đổi phần triển khai hàm `longest` để luôn trả về tham số thứ nhất thay vì lát cắt chuỗi dài nhất, thì không cần chỉ định lifetime cho tham số `y`. Đoạn mã sau sẽ biên dịch:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-08-only-one-reference-with-lifetime/src/main.rs:here}}
```

</Listing>

Chúng ta đã chỉ định tham số lifetime `'a` cho tham số `x` và kiểu trả về, nhưng không chỉ định cho tham số `y`, vì lifetime của `y` không liên quan đến lifetime của `x` hay giá trị trả về.

Khi trả về một tham chiếu từ hàm, tham số lifetime của kiểu trả về phải khớp với tham số lifetime của một trong các tham số. Nếu tham chiếu được trả về _không_ tham chiếu đến một trong các tham số, thì nó phải tham chiếu đến một giá trị được tạo bên trong hàm này. Tuy nhiên, đây sẽ là một tham chiếu treo vì giá trị đó sẽ ra khỏi phạm vi khi hàm kết thúc. Hãy xem cách triển khai hàm `longest` dưới đây; cách này sẽ không biên dịch:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-09-unrelated-lifetime/src/main.rs:here}}
```

</Listing>

Ở đây, mặc dù chúng ta đã chỉ định tham số lifetime `'a` cho kiểu trả về, phần triển khai này vẫn không biên dịch được vì lifetime của giá trị trả về hoàn toàn không liên quan đến lifetime của các tham số. Đây là thông báo lỗi chúng ta nhận được:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-09-unrelated-lifetime/output.txt}}
```

Vấn đề là `result` ra khỏi phạm vi và được giải phóng khi hàm `longest` kết thúc. Chúng ta cũng đang cố trả về một tham chiếu đến `result` từ hàm. Không có cách nào chỉ định các tham số lifetime để thay đổi tham chiếu treo này, và Rust sẽ không cho phép chúng ta tạo ra một tham chiếu treo. Trong trường hợp này, cách khắc phục tốt nhất là trả về một kiểu dữ liệu sở hữu giá trị thay vì một tham chiếu, để hàm gọi chịu trách nhiệm giải phóng giá trị đó.

Về bản chất, cú pháp lifetime dùng để kết nối lifetime của các tham số và giá trị trả về khác nhau trong hàm. Khi các lifetime đã được kết nối, Rust có đủ thông tin để cho phép các thao tác an toàn với bộ nhớ và ngăn các thao tác tạo ra con trỏ treo hoặc vi phạm tính an toàn bộ nhớ theo cách khác.

<!-- Old headings. Do not remove or links may break. -->

<a id="lifetime-annotations-in-struct-definitions"></a>

### Trong định nghĩa struct

Cho đến nay, các struct mà chúng ta định nghĩa đều chứa những kiểu dữ liệu sở hữu giá trị. Chúng ta có thể định nghĩa struct để chứa các tham chiếu, nhưng khi đó cần thêm chú thích lifetime cho từng tham chiếu trong định nghĩa struct. Listing 10-24 có một struct tên là `ImportantExcerpt` chứa một lát cắt chuỗi.

<Listing number="10-24" file-name="src/main.rs" caption="A struct that holds a reference, requiring a lifetime annotation">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-24/src/main.rs}}
```

</Listing>

Struct này có một trường duy nhất là `part`, chứa một lát cắt chuỗi, tức là một tham chiếu. Cũng như với các kiểu dữ liệu tổng quát, chúng ta khai báo tên của tham số lifetime tổng quát trong dấu ngoặc nhọn sau tên struct để có thể sử dụng tham số lifetime trong phần thân định nghĩa struct. Chú thích này có nghĩa là một thực thể của `ImportantExcerpt` không thể tồn tại lâu hơn tham chiếu mà nó chứa trong trường `part`.

Hàm `main` ở đây tạo một thực thể của struct `ImportantExcerpt`, chứa tham chiếu đến câu đầu tiên trong `String` do biến `novel` sở hữu. Dữ liệu trong `novel` tồn tại trước khi thực thể `ImportantExcerpt` được tạo. Ngoài ra, `novel` không ra khỏi phạm vi cho đến khi `ImportantExcerpt` ra khỏi phạm vi, vì vậy tham chiếu trong thực thể `ImportantExcerpt` là hợp lệ.

### Lược bỏ lifetime

Bạn đã học rằng mọi tham chiếu đều có lifetime và bạn cần chỉ định các tham số lifetime cho những hàm hoặc struct sử dụng tham chiếu. Tuy nhiên, chúng ta có một hàm trong Listing 4-9, được nhắc lại trong Listing 10-25, vẫn biên dịch được mà không cần chú thích lifetime.

<Listing number="10-25" file-name="src/lib.rs" caption="A function we defined in Listing 4-9 that compiled without lifetime annotations, even though the parameter and return type are references">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-25/src/main.rs:here}}
```

</Listing>

Lý do hàm này biên dịch được mà không cần chú thích lifetime có liên quan đến lịch sử: Trong các phiên bản đầu tiên của Rust (trước 1.0), đoạn mã này sẽ không biên dịch được vì mọi tham chiếu đều cần có lifetime tường minh. Khi đó, chữ ký hàm sẽ được viết như sau:

```rust,ignore
fn first_word<'a>(s: &'a str) -> &'a str {
```

Sau khi viết rất nhiều mã Rust, nhóm Rust nhận thấy rằng trong một số tình huống cụ thể, các lập trình viên Rust liên tục nhập cùng một chú thích lifetime. Những tình huống này có thể dự đoán được và tuân theo một vài mẫu xác định. Các nhà phát triển đã lập trình những mẫu này vào mã của compiler để borrow checker có thể suy luận lifetime trong các tình huống đó mà không cần chú thích tường minh.

Phần lịch sử Rust này có liên quan vì có thể sẽ xuất hiện thêm nhiều mẫu xác định và được bổ sung vào compiler. Trong tương lai, có thể sẽ cần ít chú thích lifetime hơn nữa.

Các mẫu được lập trình vào phần phân tích tham chiếu của Rust được gọi là _quy tắc lược bỏ lifetime_. Đây không phải là những quy tắc dành cho lập trình viên; chúng là một tập hợp các trường hợp cụ thể mà compiler sẽ xem xét. Nếu mã của bạn khớp với các trường hợp này, bạn không cần viết lifetime một cách tường minh.

Các quy tắc lược bỏ không cung cấp khả năng suy luận đầy đủ. Nếu sau khi Rust áp dụng các quy tắc mà vẫn còn mơ hồ về lifetime của các tham chiếu, compiler sẽ không đoán lifetime của những tham chiếu còn lại. Thay vì đoán, compiler sẽ báo lỗi để bạn có thể khắc phục bằng cách thêm chú thích lifetime.

Lifetime trên các tham số hàm hoặc phương thức được gọi là _lifetime đầu vào_, còn lifetime trên giá trị trả về được gọi là _lifetime đầu ra_.

Khi không có chú thích tường minh, compiler sử dụng ba quy tắc để xác định lifetime của các tham chiếu. Quy tắc đầu tiên áp dụng cho lifetime đầu vào, còn quy tắc thứ hai và thứ ba áp dụng cho lifetime đầu ra. Nếu compiler áp dụng hết cả ba quy tắc mà vẫn còn tham chiếu chưa xác định được lifetime, compiler sẽ dừng và báo lỗi. Các quy tắc này áp dụng cho cả định nghĩa `fn` lẫn khối `impl`.

Quy tắc đầu tiên là compiler gán một tham số lifetime cho mỗi tham số là tham chiếu. Nói cách khác, hàm có một tham số sẽ nhận một tham số lifetime: `fn foo<'a>(x: &'a i32)`; hàm có hai tham số sẽ nhận hai tham số lifetime riêng biệt: `fn foo<'a, 'b>(x: &'a i32,
y: &'b i32)`; và cứ thế tiếp tục.

Quy tắc thứ hai là nếu chỉ có đúng một tham số lifetime đầu vào, thì lifetime đó được gán cho tất cả tham số lifetime đầu ra: `fn foo<'a>(x: &'a i32)
-> &'a i32`.

Quy tắc thứ ba là nếu có nhiều tham số lifetime đầu vào, nhưng một trong số đó là `&self` hoặc `&mut self` vì đây là một phương thức, thì lifetime của `self` được gán cho tất cả tham số lifetime đầu ra. Quy tắc thứ ba này giúp các phương thức dễ đọc và dễ viết hơn nhiều vì cần ít ký hiệu hơn.

Hãy giả sử chúng ta là compiler. Ta sẽ áp dụng các quy tắc này để xác định lifetime của các tham chiếu trong chữ ký của hàm `first_word` ở Liệt kê 10-25. Ban đầu, chữ ký chưa có lifetime nào gắn với các tham chiếu:

```rust,ignore
fn first_word(s: &str) -> &str {
```

Tiếp theo, compiler áp dụng quy tắc đầu tiên, quy định rằng mỗi tham số sẽ có lifetime riêng. Như thường lệ, ta sẽ gọi lifetime đó là `'a`, vậy nên giờ chữ ký sẽ là:

```rust,ignore
fn first_word<'a>(s: &'a str) -> &str {
```

Quy tắc thứ hai được áp dụng vì chỉ có đúng một lifetime đầu vào. Quy tắc này quy định rằng lifetime của tham số đầu vào duy nhất được gán cho lifetime đầu ra, nên giờ chữ ký sẽ là:

```rust,ignore
fn first_word<'a>(s: &'a str) -> &'a str {
```

Giờ đây, mọi tham chiếu trong chữ ký hàm này đều có lifetime, nên compiler có thể tiếp tục phân tích mà không cần lập trình viên chú thích lifetime trong chữ ký hàm.

Hãy xem một ví dụ khác, lần này dùng hàm `longest`, vốn không có tham số lifetime khi chúng ta bắt đầu làm việc với nó trong Liệt kê 10-20:

```rust,ignore
fn longest(x: &str, y: &str) -> &str {
```

Hãy áp dụng quy tắc đầu tiên: mỗi tham số có lifetime riêng. Lần này ta có hai tham số thay vì một, nên sẽ có hai lifetime:

```rust,ignore
fn longest<'a, 'b>(x: &'a str, y: &'b str) -> &str {
```

Bạn có thể thấy quy tắc thứ hai không áp dụng vì có nhiều hơn một lifetime đầu vào. Quy tắc thứ ba cũng không áp dụng vì `longest` là một hàm chứ không phải phương thức, nên không có tham số nào là `self`. Sau khi áp dụng cả ba quy tắc, ta vẫn chưa xác định được lifetime của kiểu trả về. Đây là lý do khiến ta gặp lỗi khi biên dịch mã trong Liệt kê 10-20: compiler đã áp dụng các quy tắc lược bỏ lifetime nhưng vẫn không thể xác định hết lifetime của các tham chiếu trong chữ ký.

Vì quy tắc thứ ba thực sự chỉ áp dụng cho chữ ký phương thức, tiếp theo ta sẽ xem xét lifetime trong ngữ cảnh đó để hiểu vì sao quy tắc thứ ba giúp ta thường không cần chú thích lifetime trong chữ ký phương thức.

<!-- Old headings. Do not remove or links may break. -->

<a id="lifetime-annotations-in-method-definitions"></a>

### Trong định nghĩa phương thức

Khi triển khai phương thức trên một struct có lifetime, ta dùng cú pháp tương tự cú pháp của tham số kiểu generic, như minh họa trong Liệt kê 10-11. Vị trí khai báo và sử dụng tham số lifetime phụ thuộc vào việc chúng có liên quan đến các trường của struct hay đến tham số và giá trị trả về của phương thức.

Tên lifetime cho các trường của struct luôn cần được khai báo sau từ khóa `impl`, rồi được dùng sau tên struct vì các lifetime đó là một phần trong kiểu của struct.

Trong chữ ký phương thức bên trong khối `impl`, các tham chiếu có thể gắn với lifetime của những tham chiếu trong các trường của struct, hoặc có thể độc lập với chúng. Ngoài ra, các quy tắc lược bỏ lifetime thường giúp ta không cần chú thích lifetime trong chữ ký phương thức. Hãy xem một số ví dụ sử dụng struct có tên `ImportantExcerpt` mà ta đã định nghĩa trong Liệt kê 10-24.

Trước tiên, ta sẽ dùng một phương thức có tên `level`, với tham số duy nhất là tham chiếu đến `self` và giá trị trả về là một `i32`, không phải tham chiếu đến bất kỳ thứ gì:

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-10-lifetimes-on-methods/src/main.rs:1st}}
```

Cần khai báo tham số lifetime sau `impl` và dùng nó sau tên kiểu, nhưng nhờ quy tắc lược bỏ đầu tiên, ta không cần chú thích lifetime của tham chiếu đến `self`.

Dưới đây là ví dụ áp dụng quy tắc lược bỏ lifetime thứ ba:

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-10-lifetimes-on-methods/src/main.rs:3rd}}
```

Có hai lifetime đầu vào, nên Rust áp dụng quy tắc lược bỏ lifetime đầu tiên và gán lifetime riêng cho cả `&self` lẫn `announcement`. Sau đó, vì một trong các tham số là `&self`, kiểu trả về sẽ nhận lifetime của `&self`, và như vậy tất cả lifetime đều đã được xác định.

### Lifetime Static

Một lifetime đặc biệt cần đề cập là `'static`, biểu thị rằng tham chiếu tương ứng _có thể_ tồn tại trong suốt thời gian chạy của chương trình. Mọi string literal đều có lifetime `'static`, ta có thể chú thích như sau:

```rust
let s: &'static str = "I have a static lifetime.";
```

Nội dung của string này được lưu trực tiếp trong binary của chương trình, nơi luôn có sẵn. Vì vậy, lifetime của mọi string literal đều là `'static`.

Bạn có thể thấy thông báo lỗi gợi ý dùng lifetime `'static`. Nhưng trước khi chỉ định `'static` làm lifetime cho một tham chiếu, hãy cân nhắc xem tham chiếu đó có thực sự tồn tại trong suốt vòng đời của chương trình hay không, và bạn có muốn nó tồn tại như vậy hay không. Phần lớn trường hợp, thông báo lỗi gợi ý lifetime `'static` xuất hiện do cố tạo một tham chiếu treo hoặc do lifetime khả dụng không khớp. Trong những trường hợp đó, cách khắc phục là sửa các vấn đề ấy, chứ không phải chỉ định lifetime `'static`.

<!-- Old headings. Do not remove or links may break. -->

<a id="generic-type-parameters-trait-bounds-and-lifetimes-together"></a>

## Tham số kiểu generic, trait bound và lifetime

Hãy cùng xem qua cú pháp chỉ định tham số kiểu generic, trait bound và lifetime trong cùng một hàm!

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-11-generics-traits-and-lifetimes/src/main.rs:here}}
```

Đây là hàm `longest` trong Liệt kê 10-21, hàm trả về phần trong hai string slice dài hơn. Nhưng giờ hàm có thêm một tham số tên là `ann` thuộc kiểu generic `T`, có thể nhận bất kỳ kiểu nào triển khai trait `Display` theo chỉ định trong mệnh đề `where`. Tham số bổ sung này sẽ được in bằng `{}`, nên cần có trait bound `Display`. Vì lifetime cũng là một kiểu generic, phần khai báo tham số lifetime `'a` và tham số kiểu generic `T` nằm trong cùng một danh sách dấu ngoặc nhọn, ngay sau tên hàm.

## Tóm tắt

Chúng ta đã tìm hiểu rất nhiều trong chương này! Giờ đây, khi đã biết về tham số kiểu generic, trait và trait bound, cũng như tham số lifetime generic, bạn đã sẵn sàng viết mã không lặp lại và hoạt động trong nhiều tình huống khác nhau. Tham số kiểu generic cho phép bạn áp dụng mã cho các kiểu khác nhau. Trait và trait bound đảm bảo rằng dù các kiểu có tính generic, chúng vẫn có hành vi mà mã cần. Bạn đã học cách dùng chú thích lifetime để đảm bảo rằng mã linh hoạt này không có tham chiếu treo. Tất cả quá trình phân tích này diễn ra tại thời điểm biên dịch, nên không ảnh hưởng đến hiệu năng khi chạy!

Tin hay không thì tùy, vẫn còn nhiều điều cần tìm hiểu về các chủ đề đã thảo luận trong chương này: Chương 18 nói về trait object, một cách khác để sử dụng trait. Ngoài ra còn có những tình huống phức tạp hơn liên quan đến chú thích lifetime mà bạn chỉ cần trong các trường hợp rất nâng cao; với những tình huống đó, hãy đọc [Rust Reference][reference]. Nhưng tiếp theo, bạn sẽ học cách viết test trong Rust để đảm bảo mã hoạt động đúng như mong đợi.

[references-and-borrowing]: ch04-02-references-and-borrowing.html#references-and-borrowing
[string-slices-as-parameters]: ch04-03-slices.html#string-slices-as-parameters
[reference]: ../reference/trait-bounds.html