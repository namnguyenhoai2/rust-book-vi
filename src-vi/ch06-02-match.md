<!-- Old headings. Do not remove or links may break. -->

<a id="the-match-control-flow-operator"></a>

## Cấu trúc điều khiển `match`

Rust có một cấu trúc điều khiển cực kỳ mạnh mẽ tên là `match`, cho phép bạn so sánh một giá trị với một loạt mẫu (pattern), rồi thực thi mã dựa trên mẫu khớp. Mẫu có thể gồm các giá trị literal, tên biến, ký tự đại diện và nhiều thành phần khác; [Chương 19][ch19-00-patterns]<!-- ignore --> trình bày mọi loại mẫu khác nhau và chức năng của chúng. Sức mạnh của `match` đến từ khả năng biểu đạt của các mẫu và việc trình biên dịch xác nhận rằng mọi trường hợp có thể xảy ra đều được xử lý.

Hãy hình dung một biểu thức `match` giống như máy phân loại xu: Các đồng xu trượt dọc theo một đường ray có những lỗ với kích thước khác nhau, và mỗi đồng xu rơi qua lỗ đầu tiên mà nó lọt vừa. Tương tự như vậy, các giá trị lần lượt được so khớp với từng mẫu trong một `match`, và khi gặp mẫu đầu tiên mà giá trị “khớp”, giá trị sẽ đi vào khối mã tương ứng để được sử dụng trong quá trình thực thi.

Nhắc đến xu, hãy lấy chúng làm ví dụ với `match`! Ta có thể viết một hàm nhận vào một đồng xu Mỹ chưa biết loại, rồi xác định đó là đồng xu nào và trả về giá trị của nó tính bằng xu, tương tự như cách máy đếm hoạt động. Ví dụ được trình bày trong Liệt kê 6-3.

<Listing number="6-3" caption="An enum and a `match` expression that has the variants of the enum as its patterns">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-03/src/main.rs:here}}
```

</Listing>

Hãy cùng phân tích `match` trong hàm `value_in_cents`. Đầu tiên, ta liệt kê từ khóa `match`, theo sau là một biểu thức; trong trường hợp này, đó là giá trị `coin`. Điều này có vẻ rất giống một biểu thức điều kiện dùng với `if`, nhưng có một điểm khác biệt lớn: Với `if`, điều kiện phải cho ra giá trị Boolean, còn ở đây, nó có thể thuộc bất kỳ kiểu nào. Trong ví dụ này, kiểu của `coin` là enum `Coin` mà ta đã định nghĩa ở dòng đầu tiên.

Tiếp theo là các nhánh `match`. Một nhánh có hai phần: một mẫu và một đoạn mã. Nhánh đầu tiên ở đây có mẫu là giá trị `Coin::Penny`, sau đó là toán tử `=>` để phân tách mẫu và đoạn mã cần chạy. Trong trường hợp này, đoạn mã chỉ là giá trị `1`. Mỗi nhánh được phân tách với nhánh tiếp theo bằng dấu phẩy.

Khi biểu thức `match` được thực thi, nó lần lượt so sánh giá trị thu được với mẫu của từng nhánh. Nếu một mẫu khớp với giá trị, đoạn mã gắn với mẫu đó sẽ được thực thi. Nếu mẫu không khớp, quá trình thực thi tiếp tục đến nhánh tiếp theo, tương tự như cách hoạt động của máy phân loại xu. Ta có thể có bao nhiêu nhánh tùy ý: Trong Liệt kê 6-3, `match` có bốn nhánh.

Đoạn mã gắn với mỗi nhánh là một biểu thức, và giá trị thu được từ biểu thức trong nhánh khớp sẽ được trả về làm giá trị của toàn bộ biểu thức `match`.

Thông thường, ta không dùng dấu ngoặc nhọn nếu đoạn mã trong nhánh match ngắn, như trong Liệt kê 6-3, nơi mỗi nhánh chỉ trả về một giá trị. Nếu muốn chạy nhiều dòng mã trong một nhánh match, bạn phải dùng dấu ngoặc nhọn; khi đó, dấu phẩy theo sau nhánh là tùy chọn. Ví dụ, đoạn mã sau in “Lucky penny!” mỗi khi phương thức được gọi với giá trị `Coin::Penny`, nhưng vẫn trả về giá trị cuối cùng của khối, `1`:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-08-match-arm-multiple-lines/src/main.rs:here}}
```

### Mẫu liên kết với giá trị

Một tính năng hữu ích khác của các nhánh match là chúng có thể liên kết với những phần của giá trị khớp với mẫu. Đây là cách ta trích xuất giá trị từ các biến thể enum.

Ví dụ, hãy thay đổi một biến thể enum để chứa dữ liệu bên trong. Từ năm 1999 đến năm 2008, Hoa Kỳ đúc đồng quarter với các thiết kế khác nhau cho mỗi bang trong số 50 bang ở một mặt đồng xu. Không có đồng xu nào khác có thiết kế theo bang, vì vậy chỉ quarter có giá trị bổ sung này. Ta có thể thêm thông tin đó vào `enum` bằng cách sửa biến thể `Quarter` để chứa một giá trị `UsState`, như trong Liệt kê 6-4.

<Listing number="6-4" caption="A `Coin` enum in which the `Quarter` variant also holds a `UsState` value">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-04/src/main.rs:here}}
```

</Listing>

Hãy tưởng tượng một người bạn đang cố gắng sưu tập đủ 50 đồng quarter có thiết kế theo bang. Khi phân loại tiền lẻ theo loại đồng xu, ta cũng sẽ đọc tên bang tương ứng với mỗi đồng quarter để người bạn ấy có thể bổ sung vào bộ sưu tập nếu chưa có đồng đó.

Trong biểu thức match của đoạn mã này, ta thêm một biến tên là `state` vào mẫu khớp với các giá trị của biến thể `Coin::Quarter`. Khi một giá trị `Coin::Quarter` khớp, biến `state` sẽ liên kết với giá trị bang của đồng quarter đó. Sau đó, ta có thể dùng `state` trong đoạn mã của nhánh đó, như sau:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-09-variable-in-pattern/src/main.rs:here}}
```

Nếu gọi `value_in_cents(Coin::Quarter(UsState::Alaska))`, `coin` sẽ là `Coin::Quarter(UsState::Alaska)`. Khi so sánh giá trị đó với từng nhánh match, không nhánh nào khớp cho đến khi ta đến `Coin::Quarter(state)`. Khi đó, biến liên kết với `state` sẽ nhận giá trị `UsState::Alaska`. Ta có thể dùng biến liên kết đó trong biểu thức `println!`, qua đó lấy giá trị bang bên trong từ biến thể enum `Coin` cho `Quarter`.

<!-- Old headings. Do not remove or links may break. -->

<a id="matching-with-optiont"></a>

### Mẫu `Option<T>` `match`


Ở phần trước, ta muốn lấy giá trị `T` bên trong trường hợp `Some` khi dùng `Option<T>`; ta cũng có thể xử lý `Option<T>` bằng `match`, giống như với enum `Coin`! Thay vì so sánh các đồng xu, ta sẽ so sánh các biến thể của `Option<T>`, nhưng cách hoạt động của biểu thức `match` vẫn không đổi.

Giả sử ta muốn viết một hàm nhận vào một `Option<i32>` và cộng thêm 1 vào giá trị bên trong nếu có. Nếu bên trong không có giá trị, hàm cần trả về giá trị `None` mà không cố thực hiện bất kỳ phép toán nào.

Nhờ có `match`, hàm này rất dễ viết và sẽ giống như trong Liệt kê 6-5.

<Listing number="6-5" caption="A function that uses a `match` expression on an `Option<i32>`">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-05/src/main.rs:here}}
```

</Listing>

Hãy xem xét kỹ hơn lần thực thi đầu tiên của `plus_one`. Khi gọi `plus_one(five)`, biến `x` trong phần thân của `plus_one` sẽ có giá trị `Some(5)`. Sau đó, ta lần lượt so sánh giá trị đó với từng nhánh match:

```rust,ignore
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-05/src/main.rs:first_arm}}
```

Giá trị `Some(5)` không khớp với mẫu `None`, vì vậy ta chuyển sang nhánh tiếp theo:

```rust,ignore
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-05/src/main.rs:second_arm}}
```

`Some(5)` có khớp với `Some(i)` không? Có! Hai giá trị cùng một biến thể. `i` liên kết với giá trị chứa trong `Some`, vì vậy `i` nhận giá trị `5`. Đoạn mã trong nhánh match sau đó được thực thi, nên ta cộng thêm 1 vào giá trị của `i` và tạo một giá trị `Some` mới, bên trong chứa tổng `6`.

Bây giờ, hãy xét lần gọi thứ hai của `plus_one` trong Liệt kê 6-5, khi `x` là `None`. Ta đi vào `match` và so sánh với nhánh đầu tiên:

```rust,ignore
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-05/src/main.rs:first_arm}}
```

Nhánh này khớp! Không có giá trị nào để cộng thêm, vì vậy chương trình dừng và trả về giá trị `None` ở vế phải của `=>`. Vì nhánh đầu tiên đã khớp nên các nhánh khác không được so sánh.

Kết hợp `match` với enum rất hữu ích trong nhiều tình huống. Bạn sẽ thường gặp mẫu này trong mã Rust: dùng `match` với một enum, liên kết một biến với dữ liệu bên trong, rồi thực thi mã dựa trên dữ liệu đó. Lúc đầu mẫu này hơi khó hiểu, nhưng khi đã quen, bạn sẽ ước gì ngôn ngữ nào cũng có tính năng này. Đây luôn là một trong những tính năng được người dùng yêu thích.

### Match phải bao quát mọi trường hợp

Còn một khía cạnh khác của `match` mà ta cần bàn đến: Các mẫu trong những nhánh phải bao quát mọi khả năng. Hãy xem phiên bản sau của hàm `plus_one`; hàm này có lỗi và không thể biên dịch:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-10-non-exhaustive-match/src/main.rs:here}}
```

Ta chưa xử lý trường hợp `None`, vì vậy đoạn mã này sẽ gây ra lỗi. May là Rust có thể phát hiện lỗi đó. Nếu thử biên dịch đoạn mã này, ta sẽ nhận được lỗi sau:

```console
{{#include ../listings/ch06-enums-and-pattern-matching/no-listing-10-non-exhaustive-match/output.txt}}
```

Rust biết rằng ta chưa bao quát mọi trường hợp có thể xảy ra, thậm chí còn biết mẫu nào bị bỏ sót! Các biểu thức match trong Rust là _bao quát toàn bộ_: Ta phải xử lý hết mọi khả năng thì mã mới hợp lệ. Đặc biệt, khi Rust ngăn ta quên xử lý tường minh trường hợp `None` của `Option<T>`, nó giúp ta không mặc định rằng mình có một giá trị trong khi có thể giá trị đó là null; nhờ vậy, lỗi trị giá hàng tỷ đô la được đề cập trước đó sẽ không thể xảy ra.

### Mẫu bắt tất cả và ký tự đại diện `_`

Với enum, ta cũng có thể thực hiện hành động đặc biệt cho một vài giá trị cụ thể, đồng thời thực hiện một hành động mặc định cho tất cả giá trị còn lại. Hãy tưởng tượng ta đang triển khai một trò chơi: nếu tung xúc xắc ra 3, người chơi không di chuyển mà được một chiếc mũ mới thật đẹp; nếu tung ra 7, người chơi mất một chiếc mũ đẹp. Với mọi giá trị khác, người chơi di chuyển số ô tương ứng trên bàn cờ. Đây là một `match` triển khai logic đó; kết quả tung xúc xắc được viết cố định thay vì dùng giá trị ngẫu nhiên, còn các logic khác được thể hiện bằng những hàm không có phần thân vì việc triển khai chúng nằm ngoài phạm vi của ví dụ này:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-15-binding-catchall/src/main.rs:here}}
```

Với hai nhánh đầu tiên, các mẫu (pattern) là những giá trị cố định `3` và `7`. Với
nhánh cuối cùng bao quát mọi giá trị có thể còn lại, mẫu là biến mà chúng ta đã chọn đặt tên là `other`. Đoạn mã chạy trong nhánh `other`
sử dụng biến này bằng cách truyền nó vào hàm `move_player`.

Đoạn mã này biên dịch được dù chúng ta chưa liệt kê tất cả các giá trị mà
một `u8` có thể có, vì mẫu cuối cùng sẽ khớp với mọi giá trị chưa được
liệt kê cụ thể. Mẫu bao quát này đáp ứng yêu cầu rằng `match` phải
bao quát mọi trường hợp. Lưu ý rằng chúng ta phải đặt nhánh bao quát ở cuối vì
các mẫu được đánh giá theo thứ tự. Nếu đặt nhánh bao quát lên trước, các nhánh
khác sẽ không bao giờ chạy, vì vậy Rust sẽ cảnh báo nếu chúng ta thêm nhánh sau
một nhánh bao quát!

Rust cũng có một mẫu mà chúng ta có thể dùng khi muốn có một mẫu bao quát nhưng
không muốn _sử dụng_ giá trị trong mẫu đó: `_` là một mẫu đặc biệt khớp với
mọi giá trị và không gắn biến nào với giá trị đó. Điều này cho Rust biết rằng
chúng ta sẽ không sử dụng giá trị này, vì vậy Rust sẽ không cảnh báo về biến
không được sử dụng.

Hãy thay đổi luật chơi: Giờ đây, nếu bạn gieo được số khác 3 hoặc 7, bạn phải
gieo lại. Chúng ta không còn cần sử dụng giá trị bao quát nữa, nên có thể sửa
mã để dùng `_` thay cho biến có tên `other`:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-16-underscore-catchall/src/main.rs:here}}
```

Ví dụ này cũng đáp ứng yêu cầu bao quát mọi trường hợp vì chúng ta chủ động
bỏ qua mọi giá trị khác trong nhánh cuối cùng; chúng ta không bỏ sót giá trị nào.

Cuối cùng, chúng ta sẽ thay đổi luật chơi thêm một lần nữa: Nếu bạn gieo được
số khác 3 hoặc 7, sẽ không có việc gì khác xảy ra trong lượt của bạn. Chúng ta
có thể biểu đạt điều đó bằng cách dùng giá trị unit (kiểu tuple rỗng mà chúng ta
đã đề cập trong phần [“Kiểu Tuple”][tuples]<!-- ignore -->) làm đoạn mã đi kèm với nhánh `_`:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-17-underscore-unit/src/main.rs:here}}
```

Ở đây, chúng ta nói rõ với Rust rằng sẽ không sử dụng bất kỳ giá trị nào khác
không khớp với mẫu ở các nhánh trước, đồng thời không muốn chạy đoạn mã nào
trong trường hợp này.

Chúng ta sẽ tìm hiểu thêm về mẫu và việc khớp mẫu trong [Chương
19][ch19-00-patterns]<!-- ignore -->. Còn bây giờ, chúng ta sẽ chuyển sang cú pháp
`if let`, có thể hữu ích trong những trường hợp biểu thức `match`
hơi dài dòng.

[tuples]: ch03-02-data-types.html#the-tuple-type
[ch19-00-patterns]: ch19-00-patterns.html