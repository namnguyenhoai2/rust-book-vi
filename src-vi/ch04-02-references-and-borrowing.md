## Tham chiếu và mượn

Vấn đề với đoạn mã tuple trong Listing 4-5 là chúng ta phải trả về
`String` cho hàm gọi để vẫn có thể sử dụng `String` sau
lệnh gọi `calculate_length`, vì `String` đã được chuyển vào
`calculate_length`. Thay vào đó, chúng ta có thể cung cấp một tham chiếu đến giá trị
`String`. Tham chiếu giống như con trỏ ở chỗ nó là một địa chỉ mà ta có thể lần theo để truy cập
dữ liệu được lưu tại địa chỉ đó; dữ liệu này thuộc quyền sở hữu của một biến khác.
Không giống con trỏ, tham chiếu được đảm bảo luôn trỏ đến một giá trị hợp lệ thuộc
một kiểu cụ thể trong suốt vòng đời của tham chiếu đó.

Dưới đây là cách định nghĩa và sử dụng một hàm `calculate_length` có tham số là
tham chiếu đến một đối tượng, thay vì nhận quyền sở hữu giá trị:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-07-reference/src/main.rs:all}}
```

</Listing>

Trước tiên, hãy chú ý rằng toàn bộ mã tuple trong khai báo biến và giá trị trả về
của hàm đã biến mất. Tiếp theo, lưu ý rằng chúng ta truyền `&s1` vào
`calculate_length` và trong phần định nghĩa, chúng ta nhận `&String` thay vì
`String`. Các dấu và này biểu thị tham chiếu, cho phép bạn tham chiếu đến
một giá trị mà không cần nhận quyền sở hữu nó. Hình 4-6 minh họa khái niệm này.

<img alt="Three tables: the table for s contains only a pointer to the table
for s1. The table for s1 contains the stack data for s1 and points to the
string data on the heap." src="img/trpl04-06.svg" class="center" />

<span class="caption">Hình 4-6: Sơ đồ `&String` `s` trỏ đến
`String` `s1`</span>

> Lưu ý: Ngược lại với việc tham chiếu bằng cách sử dụng `&` là _giải tham chiếu_, được
> thực hiện bằng toán tử giải tham chiếu `*`. Chúng ta sẽ xem một số cách dùng toán tử
> giải tham chiếu trong Chương 8 và thảo luận chi tiết về việc giải tham chiếu trong
> Chương 15.

Hãy cùng xem kỹ hơn lời gọi hàm ở đây:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-07-reference/src/main.rs:here}}
```

Cú pháp `&s1` cho phép chúng ta tạo một tham chiếu _tham chiếu đến_ giá trị của `s1`
nhưng không sở hữu giá trị đó. Vì tham chiếu không sở hữu giá trị này nên giá trị mà nó trỏ
đến sẽ không bị hủy khi tham chiếu không còn được sử dụng.

Tương tự, chữ ký của hàm sử dụng `&` để cho biết kiểu của tham số
`s` là kiểu tham chiếu. Hãy thêm một số chú thích giải thích:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-08-reference-with-annotations/src/main.rs:here}}
```

Phạm vi mà biến `s` có hiệu lực cũng giống như phạm vi của mọi tham số hàm,
nhưng giá trị mà tham chiếu trỏ đến sẽ không bị hủy khi `s` không còn được sử dụng,
vì `s` không có quyền sở hữu. Khi các hàm nhận tham chiếu làm tham số thay vì
nhận chính các giá trị, chúng ta không cần trả về giá trị để chuyển lại quyền sở hữu,
vì ngay từ đầu chúng ta chưa từng sở hữu chúng.

Chúng ta gọi hành động tạo một tham chiếu là _mượn_. Cũng như trong đời thực, nếu một
người sở hữu thứ gì đó, bạn có thể mượn nó từ họ. Khi dùng xong, bạn phải trả lại.
Bạn không sở hữu nó.

Vậy điều gì xảy ra nếu chúng ta cố sửa đổi thứ mình đang mượn? Hãy thử đoạn mã trong
Listing 4-6. Xin bật mí: Nó không hoạt động!

<Listing number="4-6" file-name="src/main.rs" caption="Attempting to modify a borrowed value">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-06/src/main.rs}}
```

</Listing>

Đây là lỗi:

```console
{{#include ../listings/ch04-understanding-ownership/listing-04-06/output.txt}}
```

Cũng như biến mặc định là bất biến, tham chiếu cũng vậy. Chúng ta không được phép sửa
đổi thứ mà mình có tham chiếu đến.

### Tham chiếu có thể thay đổi

Chúng ta có thể sửa đoạn mã trong Listing 4-6 để cho phép sửa đổi giá trị được mượn
chỉ với một vài điều chỉnh nhỏ, bằng cách sử dụng _tham chiếu có thể thay đổi_:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-09-fixes-listing-04-06/src/main.rs}}
```

</Listing>

Trước tiên, chúng ta đổi `s` thành `mut`. Sau đó, chúng ta tạo một tham chiếu có thể thay đổi bằng
`&mut s` tại nơi gọi hàm `change` và cập nhật chữ ký hàm
để nhận một tham chiếu có thể thay đổi bằng `some_string: &mut String`. Như vậy sẽ
nói rõ rằng hàm `change` sẽ thay đổi giá trị mà nó mượn.

Tham chiếu có thể thay đổi có một hạn chế lớn: Nếu bạn có một tham chiếu có thể thay đổi đến
một giá trị, bạn không thể có bất kỳ tham chiếu nào khác đến giá trị đó. Đoạn mã
cố tạo hai tham chiếu có thể thay đổi đến `s` sau đây sẽ không chạy được:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-10-multiple-mut-not-allowed/src/main.rs:here}}
```

</Listing>

Đây là lỗi:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-10-multiple-mut-not-allowed/output.txt}}
```

Lỗi này cho biết đoạn mã không hợp lệ vì chúng ta không thể mượn `s` theo
cách có thể thay đổi nhiều hơn một lần tại cùng một thời điểm. Lần mượn có thể thay đổi đầu tiên nằm ở `r1` và phải
kéo dài đến khi được sử dụng trong `println!`, nhưng giữa lúc tạo tham chiếu có thể thay đổi đó
và lúc sử dụng nó, chúng ta lại cố tạo một tham chiếu có thể thay đổi khác
ở `r2`, mượn cùng dữ liệu với `r1`.

Hạn chế không cho phép có nhiều tham chiếu có thể thay đổi đến cùng một dữ liệu tại
cùng một thời điểm giúp cho việc thay đổi dữ liệu diễn ra theo cách rất có kiểm soát.
Đây là điều mà những người mới học Rust thường gặp khó khăn, vì hầu hết các ngôn ngữ đều cho phép
bạn thay đổi dữ liệu bất cứ khi nào muốn. Lợi ích của hạn chế này là Rust có thể
ngăn chặn data race ngay tại thời điểm biên dịch. _Data race_ tương tự race
condition và xảy ra khi có đủ ba hành vi sau:

- Hai hoặc nhiều con trỏ truy cập cùng một dữ liệu tại cùng một thời điểm.
- Ít nhất một con trỏ đang được dùng để ghi vào dữ liệu.
- Không có cơ chế nào được sử dụng để đồng bộ hóa việc truy cập dữ liệu.

Data race gây ra hành vi không xác định và có thể khó chẩn đoán, khắc phục khi
bạn cố tìm ra chúng lúc chạy chương trình; Rust ngăn vấn đề này bằng cách
từ chối biên dịch mã có data race!

Như mọi khi, chúng ta có thể dùng dấu ngoặc nhọn để tạo phạm vi mới, nhờ đó cho phép
có nhiều tham chiếu có thể thay đổi, miễn là chúng không _đồng thời_ tồn tại:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-11-muts-in-separate-scopes/src/main.rs:here}}
```

Rust áp dụng quy tắc tương tự khi kết hợp tham chiếu có thể thay đổi với tham chiếu bất biến.
Đoạn mã này gây ra lỗi:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-12-immutable-and-mutable-not-allowed/src/main.rs:here}}
```

Đây là lỗi:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-12-immutable-and-mutable-not-allowed/output.txt}}
```

Chà! Chúng ta _cũng_ không thể có tham chiếu có thể thay đổi khi đang có một tham chiếu bất biến
đến cùng giá trị.

Người dùng một tham chiếu bất biến không mong đợi giá trị đột nhiên thay đổi
ngay trước mắt mình! Tuy nhiên, cho phép có nhiều tham chiếu bất biến vì
những người chỉ đọc dữ liệu không thể ảnh hưởng đến việc đọc dữ liệu của nhau.

Lưu ý rằng phạm vi của một tham chiếu bắt đầu từ nơi nó được khai báo và kéo dài
đến lần cuối cùng tham chiếu đó được sử dụng. Ví dụ, đoạn mã này sẽ biên dịch được
vì lần cuối các tham chiếu bất biến được sử dụng là ở `println!`,
trước khi tham chiếu có thể thay đổi được khai báo:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-13-reference-scope-ends/src/main.rs:here}}
```

Phạm vi của các tham chiếu bất biến `r1` và `r2` kết thúc sau `println!`
nơi chúng được sử dụng lần cuối, tức là trước khi tham chiếu có thể thay đổi `r3` được
tạo. Các phạm vi này không chồng lấn nên đoạn mã này được phép: Trình biên dịch có thể
xác định rằng tham chiếu không còn được sử dụng tại một thời điểm trước khi phạm vi kết thúc.

Dù đôi lúc lỗi mượn có thể khiến bạn bực bội, hãy nhớ rằng trình biên dịch Rust đang
chỉ ra một lỗi tiềm ẩn từ sớm (tại thời điểm biên dịch thay vì khi chạy chương trình)
và cho bạn biết chính xác vấn đề nằm ở đâu. Nhờ vậy, bạn không cần mất công tìm hiểu
vì sao dữ liệu không như bạn nghĩ.

### Tham chiếu treo

Trong các ngôn ngữ có con trỏ, rất dễ vô tình tạo ra một _con trỏ treo_—một con trỏ
tham chiếu đến vị trí bộ nhớ có thể đã được cấp cho người khác—bằng cách giải phóng
một vùng bộ nhớ nhưng vẫn giữ lại con trỏ đến vùng nhớ đó. Ngược lại, trong Rust,
trình biên dịch đảm bảo rằng các tham chiếu sẽ không bao giờ bị treo: Nếu bạn có tham chiếu
đến một dữ liệu nào đó, trình biên dịch sẽ đảm bảo dữ liệu đó không ra khỏi phạm vi
trước khi tham chiếu đến dữ liệu đó ra khỏi phạm vi.

Hãy thử tạo một tham chiếu treo để xem Rust ngăn chặn chúng bằng lỗi biên dịch
như thế nào:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-14-dangling-reference/src/main.rs}}
```

</Listing>

Đây là lỗi:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-14-dangling-reference/output.txt}}
```

Thông báo lỗi này đề cập đến một tính năng chúng ta chưa tìm hiểu: lifetime. Chúng ta sẽ
thảo luận chi tiết về lifetime trong Chương 10. Tuy nhiên, nếu bỏ qua những phần
nói về lifetime, thông báo vẫn nêu lên lý do chính khiến đoạn mã này có vấn đề:

```text
this function's return type contains a borrowed value, but there is no value
for it to be borrowed from
```

Hãy xem kỹ hơn chính xác điều gì xảy ra ở từng giai đoạn trong đoạn mã `dangle`
của chúng ta:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-15-dangling-reference-annotated/src/main.rs:here}}
```

</Listing>

Vì `s` được tạo bên trong `dangle`, khi mã của `dangle` chạy xong,
`s` sẽ được giải phóng. Nhưng chúng ta lại cố trả về một tham chiếu đến nó. Điều đó có nghĩa là
tham chiếu này sẽ trỏ đến một `String` không hợp lệ. Như vậy không ổn! Rust
sẽ không cho phép chúng ta làm thế.

Giải pháp ở đây là trả về trực tiếp `String`:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-16-no-dangle/src/main.rs:here}}
```

Đoạn mã này hoạt động không có vấn đề gì. Quyền sở hữu được chuyển ra ngoài, và không có gì
bị giải phóng.

### Các quy tắc về tham chiếu

Hãy cùng tóm tắt những gì chúng ta đã thảo luận về tham chiếu:

- Tại bất kỳ thời điểm nào, bạn chỉ có thể có _hoặc_ một tham chiếu có thể thay đổi _hoặc_ bất kỳ
  số lượng tham chiếu bất biến nào.
- Tham chiếu phải luôn hợp lệ.

Tiếp theo, chúng ta sẽ tìm hiểu một kiểu tham chiếu khác: slice.