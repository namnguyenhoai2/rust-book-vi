## Lưu trữ văn bản mã hóa UTF-8 bằng chuỗi

Chúng ta đã nói về chuỗi ở Chương 4, nhưng giờ sẽ tìm hiểu sâu hơn.
Người mới học Rust thường gặp khó khăn với chuỗi vì ba lý do kết hợp với
nhau: Rust có xu hướng bộc lộ những lỗi có thể xảy ra, chuỗi là cấu trúc dữ
liệu phức tạp hơn nhiều so với những gì nhiều lập trình viên nghĩ, và UTF-8.
Những yếu tố này kết hợp với nhau có thể khiến chuỗi trở nên khó hiểu nếu bạn
đến từ các ngôn ngữ lập trình khác.

Chúng ta thảo luận về chuỗi trong ngữ cảnh của các collection vì chuỗi được
triển khai dưới dạng một collection các byte, cùng một số phương thức cung cấp
chức năng hữu ích khi diễn giải những byte đó dưới dạng văn bản. Trong phần
này, chúng ta sẽ nói về các thao tác trên `String` mà mọi kiểu collection đều có, chẳng hạn như
tạo, cập nhật và đọc. Chúng ta cũng sẽ thảo luận về những điểm khác biệt của
`String` so với các collection khác, cụ thể là việc truy cập theo chỉ mục trong
`String` trở nên phức tạp do sự khác biệt giữa cách con người và máy tính diễn giải
dữ liệu `String`.

<!-- Old headings. Do not remove or links may break. -->

<a id="what-is-a-string"></a>

### Định nghĩa chuỗi

Trước tiên, chúng ta sẽ định nghĩa ý nghĩa của thuật ngữ _chuỗi_. Rust chỉ có
một kiểu chuỗi trong ngôn ngữ lõi, đó là lát cắt chuỗi `str`, thường xuất hiện
ở dạng được mượn là `&str`. Ở Chương 4, chúng ta đã nói về lát cắt chuỗi,
là các tham chiếu đến một số dữ liệu chuỗi được mã hóa UTF-8 lưu ở nơi khác. Ví
dụ, các literal chuỗi được lưu trong tệp nhị phân của chương trình và do đó là
lát cắt chuỗi.

Kiểu `String`, được cung cấp bởi thư viện chuẩn của Rust chứ không được
tích hợp vào ngôn ngữ lõi, là kiểu chuỗi có thể tăng kích thước, có thể thay
đổi, có quyền sở hữu và được mã hóa UTF-8. Khi các Rustacean nói đến “chuỗi”
trong Rust, họ có thể đang nói đến kiểu `String` hoặc kiểu lát cắt chuỗi `&str`,
chứ không chỉ một trong hai kiểu. Mặc dù phần này chủ yếu nói về `String`, cả hai kiểu
đều được dùng rộng rãi trong thư viện chuẩn của Rust, và cả `String` lẫn lát cắt chuỗi
đều được mã hóa UTF-8.

### Tạo chuỗi mới

Nhiều thao tác có sẵn với `Vec<T>` cũng có thể dùng với `String`
vì `String` thực chất được triển khai dưới dạng một wrapper quanh vector
byte, cùng một số đảm bảo, giới hạn và khả năng bổ sung. Ví dụ về hàm hoạt động
giống nhau với `Vec<T>` và `String` là hàm `new`
dùng để tạo một thực thể, được minh họa trong Listing 8-11.

<Listing number="8-11" caption="Creating a new, empty `String`">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-11/src/main.rs:here}}
```

</Listing>

Dòng này tạo một chuỗi rỗng mới có tên là `s`, sau đó chúng ta có thể nạp
dữ liệu vào đó. Thường thì chúng ta sẽ có một số dữ liệu ban đầu muốn dùng để
khởi tạo chuỗi. Trong trường hợp đó, chúng ta dùng phương thức `to_string`, có sẵn trên mọi kiểu
triển khai trait `Display`, như literal chuỗi. Listing 8-12 minh họa
hai ví dụ.

<Listing number="8-12" caption="Using the `to_string` method to create a `String` from a string literal">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-12/src/main.rs:here}}
```

</Listing>

Đoạn mã này tạo một chuỗi chứa `initial contents`.

Chúng ta cũng có thể dùng hàm `String::from` để tạo một `String` từ literal chuỗi.
Đoạn mã trong Listing 8-13 tương đương với đoạn mã trong Listing 8-12
sử dụng `to_string`.

<Listing number="8-13" caption="Using the `String::from` function to create a `String` from a string literal">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-13/src/main.rs:here}}
```

</Listing>

Vì chuỗi được dùng cho rất nhiều mục đích, chúng ta có thể dùng nhiều API
tổng quát khác nhau cho chuỗi, nhờ đó có thêm nhiều lựa chọn. Một số API có vẻ
thừa, nhưng mỗi API đều có vai trò riêng! Trong trường hợp này, `String::from` và
`to_string` làm cùng một việc, nên việc chọn cái nào tùy thuộc vào phong cách và
khả năng đọc hiểu.

Hãy nhớ rằng chuỗi được mã hóa UTF-8, vì vậy chúng ta có thể đưa vào chuỗi mọi
dữ liệu được mã hóa hợp lệ, như minh họa trong Listing 8-14.

<Listing number="8-14" caption="Storing greetings in different languages in strings">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-14/src/main.rs:here}}
```

</Listing>

Tất cả đều là các giá trị `String` hợp lệ.

### Cập nhật chuỗi

`String` có thể tăng kích thước và nội dung có thể thay đổi, giống như nội dung
của `Vec<T>`, nếu bạn thêm dữ liệu vào đó. Ngoài ra, bạn có thể thuận tiện
dùng toán tử `+` hoặc macro `format!` để nối các giá trị `String`.

<!-- Old headings. Do not remove or links may break. -->

<a id="appending-to-a-string-with-push_str-and-push"></a>

#### Thêm vào bằng `push_str` hoặc `push`

Chúng ta có thể mở rộng một `String` bằng cách dùng phương thức `push_str` để thêm một lát cắt chuỗi,
như minh họa trong Listing 8-15.

<Listing number="8-15" caption="Appending a string slice to a `String` using the `push_str` method">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-15/src/main.rs:here}}
```

</Listing>

Sau hai dòng này, `s` sẽ chứa `foobar`. Phương thức `push_str` nhận một
lát cắt chuỗi vì chúng ta không nhất thiết muốn chuyển quyền sở hữu tham số.
Ví dụ, trong đoạn mã ở Listing 8-16, chúng ta muốn có thể dùng
`s2` sau khi thêm nội dung của nó vào `s1`.

<Listing number="8-16" caption="Using a string slice after appending its contents to a `String`">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-16/src/main.rs:here}}
```

</Listing>

Nếu phương thức `push_str` nhận quyền sở hữu của `s2`, chúng ta sẽ không thể in
giá trị của nó ở dòng cuối. Tuy nhiên, đoạn mã này hoạt động như mong đợi!

Phương thức `push` nhận một ký tự làm tham số và thêm ký tự đó vào
`String`. Listing 8-17 dùng phương thức `push` để thêm chữ _l_ vào một
`String`.

<Listing number="8-17" caption="Adding one character to a `String` value using `push`">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-17/src/main.rs:here}}
```

</Listing>

Kết quả là `s` sẽ chứa `lol`.

<!-- Old headings. Do not remove or links may break. -->

<a id="concatenation-with-the--operator-or-the-format-macro"></a>

#### Nối bằng `+` hoặc `format!`

Thông thường, bạn sẽ muốn kết hợp hai chuỗi có sẵn. Một cách để làm điều đó là
dùng toán tử `+`, như minh họa trong Listing 8-18.

<Listing number="8-18" caption="Using the `+` operator to combine two `String` values into a new `String` value">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-18/src/main.rs:here}}
```

</Listing>

Chuỗi `s3` sẽ chứa `Hello, world!`. Lý do `s1` không còn
hợp lệ sau phép nối, cũng như lý do chúng ta dùng tham chiếu đến `s2`, liên quan đến
chữ ký của phương thức được gọi khi dùng toán tử `+`.
Toán tử `+` sử dụng phương thức `add`, có chữ ký gần giống như sau:

```rust,ignore
fn add(self, s: &str) -> String {
```

Trong thư viện chuẩn, bạn sẽ thấy `add` được định nghĩa bằng generic và
các kiểu liên kết. Ở đây, chúng ta đã thay chúng bằng các kiểu cụ thể, như điều
xảy ra khi gọi phương thức này với các giá trị `String`. Chúng ta sẽ thảo luận về generic ở Chương 10.
Chữ ký này cung cấp những gợi ý cần thiết để hiểu các điểm khó của toán tử
`+`.

Trước tiên, `s2` có một `&`, nghĩa là chúng ta đang thêm một tham chiếu của chuỗi thứ hai
vào chuỗi thứ nhất. Điều này là do tham số `s` trong hàm `add`:
chúng ta chỉ có thể thêm một lát cắt chuỗi vào `String`; không thể cộng hai giá trị
`String` với nhau. Nhưng khoan đã—kiểu của `&s2` là `&String`, chứ không phải `&str`,
như được chỉ định trong tham số thứ hai của `add`. Vậy tại sao Listing 8-18
lại biên dịch được?

Lý do chúng ta có thể dùng `&s2` trong lời gọi `add` là vì trình biên dịch
có thể ép kiểu đối số `&String` thành `&str`. Khi gọi phương thức `add`,
Rust dùng phép ép kiểu deref, trong trường hợp này chuyển `&s2` thành `&s2[..]`. Chúng ta sẽ
thảo luận sâu hơn về phép ép kiểu deref ở Chương 15. Vì `add` không nhận
quyền sở hữu tham số `s`, nên `s2` vẫn là một `String` hợp lệ sau thao tác này.

Thứ hai, ta thấy trong chữ ký rằng `add` nhận quyền sở hữu của `self`
vì `self` _không_ có một `&`. Điều này có nghĩa là `s1` trong Listing 8-18 sẽ
được chuyển vào lời gọi `add` và không còn hợp lệ sau đó. Vì vậy, mặc dù
`let s3 = s1 + &s2;` có vẻ sẽ sao chép cả hai chuỗi rồi tạo một chuỗi mới,
thực tế câu lệnh này nhận quyền sở hữu của `s1`, nối một bản sao nội dung
của `s2`, rồi trả lại quyền sở hữu của kết quả. Nói cách khác, trông có vẻ như
đoạn mã tạo nhiều bản sao, nhưng thực ra không phải vậy; cách triển khai hiệu quả
hơn so với việc sao chép.

Nếu cần nối nhiều chuỗi, cách hoạt động của toán tử `+` sẽ trở nên rườm rà:

```rust
{{#rustdoc_include ../listings/ch08-common-collections/no-listing-01-concat-multiple-strings/src/main.rs:here}}
```

Lúc này, `s` sẽ là `tic-tac-toe`. Với tất cả các ký tự `+` và `"`,
khó có thể nhìn ra điều gì đang diễn ra. Để kết hợp chuỗi theo những cách
phức tạp hơn, thay vào đó chúng ta có thể dùng macro `format!`:

```rust
{{#rustdoc_include ../listings/ch08-common-collections/no-listing-02-format/src/main.rs:here}}
```

Đoạn mã này cũng đặt `s` thành `tic-tac-toe`. Macro `format!` hoạt động giống
`println!`, nhưng thay vì in kết quả ra màn hình, nó trả về một
`String` chứa nội dung đó. Phiên bản mã dùng `format!` dễ đọc hơn nhiều, và
đoạn mã do macro `format!` tạo ra sử dụng các tham chiếu
để lời gọi này không nhận quyền sở hữu bất kỳ tham số nào.

### Truy cập theo chỉ mục trong chuỗi

Trong nhiều ngôn ngữ lập trình khác, việc truy cập từng ký tự trong
string bằng cách tham chiếu đến chỉ mục của chúng là thao tác hợp lệ và phổ biến. Tuy nhiên,
nếu bạn thử truy cập các phần của một `String` bằng cú pháp indexing trong Rust, bạn sẽ
gặp lỗi. Hãy xem đoạn code không hợp lệ trong Listing 8-19.

<Listing number="8-19" caption="Attempting to use indexing syntax with a `String`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-19/src/main.rs:here}}
```

</Listing>

Đoạn code này sẽ gây ra lỗi sau:

```console
{{#include ../listings/ch08-common-collections/listing-08-19/output.txt}}
```

Lỗi này đã nói lên vấn đề: string trong Rust không hỗ trợ indexing. Nhưng tại sao? Để
trả lời câu hỏi đó, chúng ta cần tìm hiểu cách Rust lưu trữ string trong bộ nhớ.

#### Biểu diễn nội bộ

Một `String` là một lớp bao quanh một `Vec<u8>`. Hãy xem một số string UTF-8 được mã hóa đúng cách trong Listing 8-14. Đầu tiên là string này:

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-14/src/main.rs:spanish}}
```

Trong trường hợp này, `len` sẽ là `4`, nghĩa là vector lưu trữ string
`"Hola"` có độ dài 4 byte. Mỗi chữ cái này chiếm 1 byte khi được mã hóa bằng
UTF-8. Tuy nhiên, dòng sau có thể khiến bạn ngạc nhiên (lưu ý rằng string này
bắt đầu bằng chữ cái Kirin hoa _Ze_, chứ không phải số 3):

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-14/src/main.rs:russian}}
```

Nếu được hỏi string này dài bao nhiêu, có thể bạn sẽ trả lời là 12. Thực tế, câu trả lời của Rust là 24: Đó là số byte cần để mã hóa “Здравствуйте” bằng
UTF-8, vì mỗi giá trị vô hướng Unicode trong string này cần 2 byte
bộ nhớ. Vì vậy, chỉ mục trong các byte của string không phải lúc nào cũng tương ứng
với một giá trị vô hướng Unicode hợp lệ. Để minh họa, hãy xem đoạn code Rust không hợp lệ sau:

```rust,ignore,does_not_compile
let hello = "Здравствуйте";
let answer = &hello[0];
```

Bạn đã biết rằng `answer` sẽ không phải là `З`, chữ cái đầu tiên. Khi được mã hóa
bằng UTF-8, byte đầu tiên của `З` là `208` và byte thứ hai là `151`, nên có vẻ như
`answer` thực ra phải là `208`, nhưng `208` không phải là ký tự hợp lệ
khi đứng riêng. Trả về `208` có lẽ không phải điều người dùng mong muốn nếu họ yêu cầu
lấy chữ cái đầu tiên của string này; tuy nhiên, đó là dữ liệu duy nhất mà Rust
có tại chỉ mục byte 0. Người dùng thường không muốn nhận về giá trị byte, ngay cả
khi string chỉ chứa các chữ cái Latin: Nếu `&"hi"[0]` là code hợp lệ trả về
giá trị byte, nó sẽ trả về `104`, chứ không phải `h`.

Vì vậy, để tránh trả về một giá trị không mong đợi và gây ra lỗi có thể không được phát hiện ngay, Rust không biên dịch đoạn code này
và ngăn ngừa những hiểu lầm ngay từ đầu trong quá trình phát triển.

<!-- Old headings. Do not remove or links may break. -->

<a id="bytes-and-scalar-values-and-grapheme-clusters-oh-my"></a>

#### Byte, giá trị vô hướng và cụm tự vị

Một điểm khác về UTF-8 là thực ra có ba cách liên quan để nhìn nhận string từ góc độ Rust: dưới dạng byte, giá trị vô hướng và cụm tự vị (gần nhất với thứ mà chúng ta gọi là _chữ cái_).

Nếu xem từ Hindi “नमस्ते” được viết bằng chữ Devanagari, từ này được
lưu dưới dạng một vector gồm các giá trị `u8` như sau:

```text
[224, 164, 168, 224, 164, 174, 224, 164, 184, 224, 165, 141, 224, 164, 164,
224, 165, 135]
```

Đó là 18 byte và cũng là cách máy tính lưu trữ dữ liệu này. Nếu xem chúng
dưới dạng giá trị vô hướng Unicode, chính là kiểu `char` của Rust, các byte đó sẽ trông như sau:

```text
['न', 'म', 'स', '्', 'त', 'े']
```

Ở đây có sáu giá trị `char`, nhưng giá trị thứ tư và thứ sáu không phải là chữ cái:
Chúng là các dấu phụ không có ý nghĩa khi đứng riêng. Cuối cùng, nếu xem
chúng dưới dạng cụm tự vị, ta sẽ có thứ mà mọi người gọi là bốn chữ cái
tạo nên từ Hindi này:

```text
["न", "म", "स्", "ते"]
```

Rust cung cấp nhiều cách khác nhau để diễn giải dữ liệu string thô mà máy tính
lưu trữ, để mỗi chương trình có thể chọn cách diễn giải phù hợp, bất kể
dữ liệu thuộc ngôn ngữ nào.

Một lý do cuối cùng khiến Rust không cho phép chúng ta indexing vào một `String` để lấy
ký tự là các thao tác indexing được kỳ vọng luôn có thời gian thực hiện hằng số
(O(1)). Nhưng không thể đảm bảo hiệu năng đó với một `String`,
vì Rust sẽ phải duyệt nội dung từ đầu đến vị trí chỉ mục để xác định có bao nhiêu ký tự hợp lệ.

### Cắt string

Indexing vào string thường là một ý tưởng không hay vì không rõ kiểu trả về của thao tác indexing string nên là gì: giá trị byte, ký tự, cụm tự vị hay string slice. Vì vậy, nếu thực sự cần dùng chỉ mục để tạo string slice, Rust yêu cầu bạn chỉ rõ hơn.

Thay vì indexing bằng `[]` với một số duy nhất, bạn có thể dùng `[]` với một
range để tạo string slice chứa các byte cụ thể:

```rust
let hello = "Здравствуйте";

let s = &hello[0..4];
```

Ở đây, `s` sẽ là một `&str` chứa 4 byte đầu tiên của string.
Trước đó, chúng ta đã đề cập rằng mỗi ký tự này có độ dài 2 byte, nghĩa là
`s` sẽ là `Зд`.

Nếu thử cắt chỉ một phần byte của ký tự, chẳng hạn bằng `&hello[0..1]`, Rust sẽ panic khi chạy, giống như khi truy cập một chỉ mục không hợp lệ trong vector:

```console
{{#include ../listings/ch08-common-collections/output-only-01-not-char-boundary/output.txt}}
```

Bạn nên thận trọng khi tạo string slice bằng range, vì thao tác này có thể khiến chương trình bị crash.

<!-- Old headings. Do not remove or links may break. -->

<a id="methods-for-iterating-over-strings"></a>

### Duyệt qua string

Cách tốt nhất để thao tác với các phần của string là nói rõ bạn muốn lấy ký tự hay byte. Để lấy từng giá trị vô hướng Unicode, hãy dùng phương thức `chars`. Khi gọi `chars` trên “Зд”, phương thức này tách ra và trả về hai giá trị kiểu `char`, rồi bạn có thể duyệt kết quả để truy cập từng phần tử:

```rust
for c in "Зд".chars() {
    println!("{c}");
}
```

Đoạn code này sẽ in ra như sau:

```text
З
д
```

Ngoài ra, phương thức `bytes` trả về từng byte thô, có thể phù hợp với trường hợp sử dụng của bạn:

```rust
for b in "Зд".bytes() {
    println!("{b}");
}
```

Đoạn code này sẽ in ra 4 byte tạo nên string này:

```text
208
151
208
180
```

Nhưng hãy nhớ rằng các giá trị vô hướng Unicode hợp lệ có thể gồm nhiều hơn 1 byte.

Việc lấy cụm tự vị từ string, chẳng hạn với chữ Devanagari, khá phức tạp, nên thư viện chuẩn không cung cấp chức năng này. Nếu cần chức năng đó, bạn có thể tìm các crate trên [crates.io](https://crates.io/)<!-- ignore -->.

<!-- Old headings. Do not remove or links may break. -->

<a id="strings-are-not-so-simple"></a>

### Xử lý những vấn đề phức tạp của string

Tóm lại, string là một chủ đề phức tạp. Các ngôn ngữ lập trình khác nhau lựa chọn những cách khác nhau để trình bày sự phức tạp này cho lập trình viên. Rust chọn cách xử lý đúng dữ liệu `String` làm hành vi mặc định cho mọi chương trình Rust, nghĩa là lập trình viên cần suy nghĩ kỹ hơn ngay từ đầu khi xử lý dữ liệu UTF-8. Sự đánh đổi này làm lộ rõ nhiều khía cạnh phức tạp của string hơn so với các ngôn ngữ lập trình khác, nhưng giúp bạn không phải xử lý lỗi liên quan đến ký tự không phải ASCII ở giai đoạn sau trong vòng đời phát triển.

Tin vui là thư viện chuẩn cung cấp nhiều chức năng xây dựng dựa trên các kiểu `String` và `&str` để giúp xử lý chính xác những tình huống phức tạp này. Hãy xem tài liệu để tìm các phương thức hữu ích như `contains` dùng để tìm kiếm trong string và `replace` dùng để thay thế một phần string bằng string khác.

Hãy chuyển sang một chủ đề đơn giản hơn một chút: hash map!