## Cú pháp mẫu

Trong phần này, chúng ta tổng hợp tất cả cú pháp hợp lệ trong mẫu và thảo luận
lý do cũng như thời điểm bạn có thể muốn sử dụng từng cú pháp.

### Khớp với giá trị literal

Như bạn đã thấy ở Chương 6, bạn có thể khớp trực tiếp mẫu với các giá trị
literal. Đoạn mã sau đưa ra một số ví dụ:

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-01-literals/src/main.rs:here}}
```

Đoạn mã này in ra `one` vì giá trị trong `x` là `1`. Cú pháp này hữu ích
khi bạn muốn mã của mình thực hiện một hành động nếu nhận được một giá trị cụ thể.

### Khớp với biến có tên

Biến có tên là các mẫu không thể bác bỏ (irrefutable pattern), khớp với mọi giá trị, và chúng ta đã sử dụng chúng nhiều lần trong cuốn sách này. Tuy nhiên, sẽ có một điểm phức tạp khi bạn dùng biến có tên trong các biểu thức `match`, `if let` hoặc `while let`. Vì mỗi loại biểu thức này tạo ra một phạm vi mới, các biến được khai báo như một phần của mẫu bên trong những biểu thức này sẽ che khuất các biến cùng tên bên ngoài những cấu trúc đó, giống như mọi biến khác. Trong Listing 19-11, chúng ta khai báo một biến tên là `x` có giá trị `Some(5)` và một biến `y` có giá trị
`10`. Sau đó, chúng ta tạo một biểu thức `match` trên giá trị `x`. Hãy xem các
mẫu trong những nhánh match và `println!` ở cuối, rồi thử đoán kết quả mà đoạn mã sẽ in ra trước khi chạy mã hoặc đọc tiếp.

<Listing number="19-11" file-name="src/main.rs" caption="A `match` expression with an arm that introduces a new variable which shadows an existing variable `y`">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-11/src/main.rs:here}}
```

</Listing>

Hãy cùng xem điều gì xảy ra khi biểu thức `match` chạy. Mẫu trong nhánh match đầu tiên không khớp với giá trị đã định nghĩa của `x`, nên mã tiếp tục chạy.

Mẫu trong nhánh match thứ hai giới thiệu một biến mới tên là `y`, biến này sẽ khớp với mọi giá trị bên trong một giá trị `Some`. Vì chúng ta đang ở trong một phạm vi mới bên trong biểu thức `match`, đây là một biến `y` mới, không phải biến `y` mà chúng ta đã khai báo ở đầu với giá trị `10`. Liên kết mới của `y` này sẽ khớp với mọi giá trị bên trong một giá trị `Some`, đúng như giá trị trong `x`. Vì vậy, `y` mới này được liên kết với giá trị bên trong của `Some` trong `x`. Giá trị đó là `5`, nên biểu thức của nhánh này được thực thi và in ra `Matched, y = 5`.

Nếu `x` là một giá trị `None` thay vì `Some(5)`, các mẫu trong hai nhánh đầu tiên sẽ không khớp, nên giá trị sẽ khớp với dấu gạch dưới. Chúng ta không giới thiệu biến `x` trong mẫu của nhánh dấu gạch dưới, vì vậy `x` trong biểu thức vẫn là biến `x` bên ngoài chưa bị che khuất. Trong tình huống giả định này, `match` sẽ in ra `Default case,
x = None`.

Khi biểu thức `match` kết thúc, phạm vi của nó cũng kết thúc, và phạm vi của `y` bên trong cũng vậy. Lệnh `println!` cuối cùng tạo ra `at the end: x = Some(5), y = 10`.

Để tạo một biểu thức `match` so sánh giá trị của `x` bên ngoài với
`y`, thay vì giới thiệu một biến mới che khuất biến `y` hiện có, chúng ta cần dùng điều kiện match guard. Chúng ta sẽ thảo luận về match guard sau, trong phần [“Thêm điều kiện bằng match
guard”](#adding-conditionals-with-match-guards)<!-- ignore -->.

<!-- Old headings. Do not remove or links may break. -->
<a id="multiple-patterns"></a>

### Khớp với nhiều mẫu

Trong các biểu thức `match`, bạn có thể khớp nhiều mẫu bằng cú pháp `|`,
đây là toán tử _hoặc_ của mẫu. Ví dụ, trong đoạn mã sau, chúng ta so khớp giá trị của `x` với các nhánh match. Nhánh đầu tiên có một lựa chọn _hoặc_, nghĩa là nếu giá trị của `x` khớp với một trong hai giá trị trong nhánh đó, mã của nhánh sẽ chạy:


```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-02-multiple-patterns/src/main.rs:here}}
```

Đoạn mã này in ra `one or two`.

### Khớp với khoảng giá trị bằng `..=`

Cú pháp `..=` cho phép chúng ta khớp với một khoảng giá trị bao gồm cả hai đầu mút. Trong đoạn mã sau, khi một mẫu khớp với bất kỳ giá trị nào trong khoảng đã cho, nhánh tương ứng sẽ được thực thi:

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-03-ranges/src/main.rs:here}}
```

Nếu `x` là `1`, `2`, `3`, `4` hoặc `5`, nhánh đầu tiên sẽ khớp. Cú pháp này tiện hơn khi cần khớp với nhiều giá trị so với việc dùng toán tử `|` để diễn đạt cùng ý tưởng; nếu dùng `|`, chúng ta sẽ phải ghi `1 | 2 |
3 | 4 | 5`. Khai báo một khoảng ngắn gọn hơn nhiều, đặc biệt nếu chúng ta muốn khớp, chẳng hạn, với mọi số từ 1 đến 1.000!

Compiler kiểm tra lúc biên dịch để bảo đảm khoảng không rỗng. Vì các kiểu duy nhất mà Rust có thể xác định được khoảng có rỗng hay không là `char` và các giá trị số, nên chỉ được dùng khoảng với giá trị số hoặc giá trị `char`.

Sau đây là một ví dụ sử dụng các khoảng giá trị `char`:

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-04-ranges-of-char/src/main.rs:here}}
```

Rust có thể xác định `'c'` nằm trong khoảng của mẫu đầu tiên và in ra `early
ASCII letter`.

### Phân rã giá trị

Chúng ta cũng có thể dùng mẫu để phân rã struct, enum và tuple, từ đó sử dụng các phần khác nhau của những giá trị này. Hãy cùng tìm hiểu từng loại giá trị.

<!-- Old headings. Do not remove or links may break. -->

<a id="destructuring-structs"></a>

#### Struct

Listing 19-12 cho thấy một struct `Point` có hai trường là `x` và `y`, mà chúng ta có thể
phân rã bằng mẫu trong một câu lệnh `let`.

<Listing number="19-12" file-name="src/main.rs" caption="Destructuring a struct’s fields into separate variables">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-12/src/main.rs}}
```

</Listing>

Đoạn mã này tạo các biến `a` và `b`, khớp với giá trị của các trường `x`
và `y` trong struct `p`. Ví dụ này cho thấy tên biến trong mẫu không nhất thiết phải trùng với tên trường của struct. Tuy nhiên, việc đặt tên biến trùng với tên trường là điều phổ biến, giúp chúng ta dễ nhớ biến nào đến từ trường nào. Vì cách dùng này phổ biến, và vì cách viết `let Point { x: x, y: y } = p;` có nhiều phần bị lặp lại, Rust có một cú pháp rút gọn cho mẫu khớp với các trường của struct: Bạn chỉ cần liệt kê tên trường của struct, các biến được tạo từ mẫu sẽ có cùng tên. Listing 19-13 hoạt động giống như mã trong Listing 19-12, nhưng các biến được tạo trong mẫu `let` là `x` và `y` thay vì `a` và `b`.

<Listing number="19-13" file-name="src/main.rs" caption="Destructuring struct fields using struct field shorthand">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-13/src/main.rs}}
```

</Listing>

Đoạn mã này tạo các biến `x` và `y`, khớp với các trường `x` và `y`
của biến `p`. Kết quả là các biến `x` và `y` chứa các giá trị từ struct `p`.

Chúng ta cũng có thể phân rã bằng các giá trị literal trong mẫu struct thay vì tạo biến cho tất cả các trường. Cách này cho phép chúng ta kiểm tra xem một số trường có giá trị cụ thể hay không, đồng thời tạo biến để phân rã các trường còn lại.

Trong Listing 19-14, chúng ta có một biểu thức `match` chia các giá trị `Point` thành ba trường hợp: các điểm nằm ngay trên trục `x` (điều này đúng khi `y = 0`), trên trục `y` (`x = 0`), hoặc không nằm trên trục nào.

<Listing number="19-14" file-name="src/main.rs" caption="Destructuring and matching literal values in one pattern">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-14/src/main.rs:here}}
```

</Listing>

Nhánh đầu tiên khớp với mọi điểm nằm trên trục `x` bằng cách chỉ định rằng trường `y` khớp khi giá trị của nó khớp với literal `0`. Mẫu này vẫn tạo một biến `x` để chúng ta dùng trong mã của nhánh này.

Tương tự, nhánh thứ hai khớp với mọi điểm nằm trên trục `y` bằng cách chỉ định rằng trường `x` khớp khi giá trị của nó là `0`, đồng thời tạo biến `y` cho giá trị của trường `y`. Nhánh thứ ba không chỉ định literal nào, nên nó khớp với mọi giá trị `Point` khác và tạo biến cho cả hai trường `x` và `y`.

Trong ví dụ này, giá trị `p` khớp với nhánh thứ hai vì `x`
chứa một giá trị `0`, nên đoạn mã này sẽ in ra `On the y axis at 7`.

Hãy nhớ rằng biểu thức `match` ngừng kiểm tra các nhánh ngay khi tìm được mẫu khớp đầu tiên. Vì vậy, dù `Point { x: 0, y: 0 }` nằm trên cả trục `x` lẫn trục `y`, đoạn mã này vẫn chỉ in ra `On the x axis at 0`.

<!-- Old headings. Do not remove or links may break. -->

<a id="destructuring-enums"></a>

#### Enum

Chúng ta đã phân rã enum trong cuốn sách này (ví dụ, Listing 6-5 ở Chương 6),
nhưng chưa thảo luận cụ thể rằng mẫu dùng để phân rã enum tương ứng với cách
định nghĩa dữ liệu được lưu trữ bên trong enum đó. Ví dụ, trong Listing 19-15, chúng ta dùng enum `Message` từ Listing 6-2 và viết một biểu thức `match` với các mẫu để phân rã từng giá trị bên trong.

<Listing number="19-15" file-name="src/main.rs" caption="Destructuring enum variants that hold different kinds of values">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-15/src/main.rs}}
```

</Listing>

Đoạn mã này sẽ in `Change color to red 0, green 160, and blue 255`. Hãy thử
thay đổi giá trị của `msg` để xem mã trong các nhánh còn lại chạy.

Với các biến thể enum không có dữ liệu, chẳng hạn như `Message::Quit`, chúng ta không thể phân rã
giá trị thêm nữa. Chúng ta chỉ có thể khớp với giá trị `Message::Quit` cố định,
và không có biến nào trong mẫu đó.

Với các biến thể enum dạng struct, chẳng hạn như `Message::Move`, chúng ta có thể dùng một mẫu
tương tự mẫu dùng để khớp với struct. Sau tên biến thể, chúng ta đặt dấu ngoặc nhọn
rồi liệt kê các trường cùng với các biến để tách
các phần cần dùng trong mã của nhánh này. Ở đây, chúng ta dùng dạng viết tắt
như trong Listing 19-13.

Với các biến thể enum dạng tuple, chẳng hạn như `Message::Write` chứa một tuple có một
phần tử và `Message::ChangeColor` chứa một tuple có ba phần tử, mẫu sẽ tương tự mẫu dùng
để khớp với tuple. Số biến trong mẫu phải bằng số phần tử trong biến thể
mà chúng ta đang khớp.

<!-- Old headings. Do not remove or links may break. -->

<a id="destructuring-nested-structs-and-enums"></a>

#### Struct và enum lồng nhau

Cho đến nay, các ví dụ của chúng ta đều khớp với struct hoặc enum chỉ sâu một cấp,
nhưng việc khớp cũng có thể áp dụng cho các mục lồng nhau! Ví dụ, chúng ta có thể tái cấu trúc
mã trong Listing 19-15 để hỗ trợ màu RGB và HSV trong thông điệp `ChangeColor`,
như minh họa trong Listing 19-16.

<Listing number="19-16" caption="Matching on nested enums">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-16/src/main.rs}}
```

</Listing>

Mẫu ở nhánh đầu tiên trong biểu thức `match` khớp với một biến thể enum
`Message::ChangeColor` chứa một biến thể `Color::Rgb`; sau đó,
mẫu liên kết với ba giá trị `i32` bên trong. Mẫu ở nhánh thứ hai
cũng khớp với một biến thể enum `Message::ChangeColor`, nhưng enum bên trong
khớp với `Color::Hsv`. Chúng ta có thể chỉ định những điều kiện phức tạp này trong một
biểu thức `match`, dù có liên quan đến hai enum.

<!-- Old headings. Do not remove or links may break. -->

<a id="destructuring-structs-and-tuples"></a>

#### Struct và tuple

Chúng ta có thể kết hợp và lồng các mẫu phân rã theo những cách phức tạp hơn nữa.
Ví dụ sau minh họa một cách phân rã phức tạp, trong đó chúng ta lồng struct và
tuple bên trong một tuple rồi phân rã tất cả các giá trị nguyên thủy:

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/no-listing-05-destructuring-structs-and-tuples/src/main.rs:here}}
```

Đoạn mã này cho phép chúng ta tách các kiểu phức tạp thành những phần cấu thành để
có thể dùng riêng các giá trị mình cần.

Phân rã bằng mẫu là một cách thuận tiện để sử dụng riêng từng phần của giá trị,
chẳng hạn như giá trị của từng trường trong một struct.

### Bỏ qua giá trị trong một mẫu

Bạn đã thấy rằng đôi khi việc bỏ qua giá trị trong một mẫu rất hữu ích, chẳng hạn như
ở nhánh cuối của `match`, để tạo một nhánh khớp mọi trường hợp nhưng thực ra không làm gì
mà vẫn bao quát tất cả các giá trị còn lại có thể có. Có một vài cách để bỏ qua toàn bộ
giá trị hoặc một phần giá trị trong mẫu: dùng mẫu `_`
(mà bạn đã thấy), dùng mẫu `_` bên trong một mẫu khác,
dùng tên bắt đầu bằng dấu gạch dưới hoặc dùng `..` để bỏ qua các
phần còn lại của một giá trị. Hãy cùng tìm hiểu cách dùng và lý do sử dụng từng mẫu này.

<!-- Old headings. Do not remove or links may break. -->

<a id="ignoring-an-entire-value-with-_"></a>

#### Toàn bộ giá trị với `_`

Chúng ta đã dùng dấu gạch dưới làm mẫu ký tự đại diện, khớp với mọi giá trị nhưng
không liên kết với giá trị đó. Cách này đặc biệt hữu ích ở nhánh cuối trong một biểu thức
`match`, nhưng chúng ta cũng có thể dùng nó trong mọi mẫu, kể cả tham số hàm,
như minh họa trong Listing 19-17.

<Listing number="19-17" file-name="src/main.rs" caption="Using `_` in a function signature">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-17/src/main.rs}}
```

</Listing>

Đoạn mã này sẽ hoàn toàn bỏ qua giá trị `3` được truyền vào làm đối số đầu tiên,
và in `This code only uses the y parameter: 4`.

Trong hầu hết trường hợp, khi không còn cần một tham số hàm cụ thể, bạn nên thay đổi
khai báo hàm để loại bỏ tham số không dùng đó.
Việc bỏ qua tham số hàm đặc biệt hữu ích trong những trường hợp như khi bạn
triển khai một trait yêu cầu một kiểu chữ ký nhất định, nhưng phần thân hàm trong
phần triển khai của bạn không cần một trong các tham số. Khi đó, bạn sẽ tránh được cảnh báo
của trình biên dịch về tham số hàm không được dùng, vốn sẽ xuất hiện nếu bạn dùng tên biến.

<!-- Old headings. Do not remove or links may break. -->

<a id="ignoring-parts-of-a-value-with-a-nested-_"></a>

#### Một phần của giá trị với mẫu `_` lồng nhau

Chúng ta cũng có thể dùng `_` bên trong một mẫu khác để bỏ qua chỉ một phần
của giá trị, chẳng hạn khi muốn kiểm tra một phần của giá trị nhưng không cần
các phần còn lại trong đoạn mã tương ứng sẽ chạy. Listing 19-18 cho thấy mã
quản lý giá trị của một cài đặt. Yêu cầu nghiệp vụ là không cho phép người dùng
ghi đè tùy chỉnh hiện có của một cài đặt, nhưng cho phép bỏ cài đặt và gán giá trị
cho nó nếu hiện tại chưa được đặt.

<Listing number="19-18" caption="Using an underscore within patterns that match `Some` variants when we don’t need to use the value inside the `Some`">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-18/src/main.rs:here}}
```

</Listing>

Đoạn mã này sẽ in `Can't overwrite an existing customized value`, rồi
`setting is Some(5)`. Trong nhánh khớp đầu tiên, chúng ta không cần khớp hoặc dùng
các giá trị bên trong một trong hai biến thể `Some`, nhưng cần kiểm tra trường hợp
`setting_value` và `new_setting_value` đều là biến thể `Some`. Trong trường hợp đó,
chúng ta in lý do không thay đổi `setting_value`, và giá trị này sẽ không
bị thay đổi.

Trong tất cả các trường hợp khác (nếu `setting_value` hoặc `new_setting_value` là `None`),
được biểu thị bằng mẫu `_` ở nhánh thứ hai, chúng ta muốn cho phép
`new_setting_value` trở thành `setting_value`.

Chúng ta cũng có thể dùng dấu gạch dưới ở nhiều vị trí trong cùng một mẫu để bỏ qua
các giá trị cụ thể. Listing 19-19 minh họa cách bỏ qua giá trị thứ hai và thứ tư trong
một tuple có năm phần tử.

<Listing number="19-19" caption="Ignoring multiple parts of a tuple">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-19/src/main.rs:here}}
```

</Listing>

Đoạn mã này sẽ in `Some numbers: 2, 8, 32`, còn các giá trị `4` và `16` sẽ
bị bỏ qua.

<!-- Old headings. Do not remove or links may break. -->

<a id="ignoring-an-unused-variable-by-starting-its-name-with-_"></a>

#### Biến không được dùng bằng cách bắt đầu tên bằng `_`

Nếu tạo một biến nhưng không dùng ở đâu, Rust thường sẽ đưa ra cảnh báo vì biến không được dùng có thể là lỗi. Tuy nhiên, đôi khi việc tạo một biến chưa dùng đến lại hữu ích, chẳng hạn khi bạn đang tạo mẫu thử hoặc mới bắt đầu một dự án. Trong trường hợp này, bạn có thể bảo Rust không cảnh báo về biến chưa dùng bằng cách bắt đầu tên biến bằng dấu gạch dưới. Trong Listing 19-20, chúng ta tạo hai biến không được dùng, nhưng khi biên dịch đoạn mã này, chúng ta chỉ nhận cảnh báo về một biến.

<Listing number="19-20" file-name="src/main.rs" caption="Starting a variable name with an underscore to avoid getting unused variable warnings">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-20/src/main.rs}}
```

</Listing>

Ở đây, chúng ta nhận cảnh báo vì không dùng biến `y`, nhưng không nhận cảnh báo
vì không dùng `_x`.

Lưu ý rằng có một khác biệt nhỏ giữa việc chỉ dùng `_` và dùng tên
bắt đầu bằng dấu gạch dưới. Cú pháp `_x` vẫn liên kết giá trị với
biến, trong khi `_` hoàn toàn không liên kết. Listing 19-21 sẽ cho thấy một trường hợp
mà sự khác biệt này rất quan trọng: đoạn mã sẽ gây ra lỗi.

<Listing number="19-21" caption="An unused variable starting with an underscore still binds the value, which might take ownership of the value.">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-21/src/main.rs:here}}
```

</Listing>

Chúng ta sẽ nhận được lỗi vì giá trị `s` vẫn được chuyển vào `_s`,
khiến chúng ta không thể dùng lại `s`. Tuy nhiên, chỉ dùng dấu gạch dưới
thì không bao giờ liên kết với giá trị. Listing 19-22 sẽ biên dịch mà không có lỗi
vì `s` không bị chuyển vào `_`.

<Listing number="19-22" caption="Using an underscore does not bind the value.">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-22/src/main.rs:here}}
```

</Listing>

Đoạn mã này hoạt động bình thường vì chúng ta không bao giờ liên kết `s` với bất cứ thứ gì; giá trị không bị chuyển đi.

<a id="ignoring-remaining-parts-of-a-value-with-"></a>

#### Các phần còn lại của giá trị với `..`

Với các giá trị có nhiều phần, chúng ta có thể dùng cú pháp `..` để sử dụng
những phần cụ thể và bỏ qua phần còn lại, tránh phải liệt kê dấu gạch dưới cho từng
giá trị cần bỏ qua. Mẫu `..` bỏ qua mọi phần của giá trị mà chúng ta chưa
khớp rõ ràng trong phần còn lại của mẫu. Trong Listing 19-23, chúng ta có một struct
`Point` chứa tọa độ trong không gian ba chiều. Trong biểu thức
`match`, chúng ta chỉ muốn thao tác trên tọa độ `x` và bỏ qua
các giá trị trong trường `y` và `z`.

<Listing number="19-23" caption="Ignoring all fields of a `Point` except for `x` by using `..`">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-23/src/main.rs:here}}
```

</Listing>

Chúng ta liệt kê giá trị `x` rồi chỉ cần thêm mẫu `..`. Cách này nhanh hơn
việc phải liệt kê `y: _` và `z: _`, đặc biệt khi làm việc với
struct có nhiều trường trong những tình huống chỉ một hoặc hai trường
liên quan.

Cú pháp `..` sẽ mở rộng thành số lượng giá trị cần thiết. Listing 19-24
cho thấy cách dùng `..` với tuple.

<Listing number="19-24" file-name="src/main.rs" caption="Matching only the first and last values in a tuple and ignoring all other values">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-24/src/main.rs}}
```

</Listing>

Trong đoạn mã này, giá trị đầu tiên và cuối cùng được khớp lần lượt với `first` và `last`.
`..` sẽ khớp và bỏ qua mọi thứ ở giữa.

Tuy nhiên, việc sử dụng `..` phải rõ ràng. Nếu không rõ giá trị nào được dùng để so khớp và giá trị nào cần bỏ qua, Rust sẽ báo lỗi. Listing 19-25 cho thấy một ví dụ sử dụng `..` không rõ ràng, vì vậy đoạn mã sẽ không biên dịch được.

<Listing number="19-25" file-name="src/main.rs" caption="An attempt to use `..` in an ambiguous way">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-25/src/main.rs}}
```

</Listing>

Khi biên dịch ví dụ này, chúng ta nhận được lỗi sau:

```console
{{#include ../listings/ch19-patterns-and-matching/listing-19-25/output.txt}}
```

Rust không thể xác định cần bỏ qua bao nhiêu giá trị trong tuple trước khi so khớp một giá trị với `second`, rồi sau đó cần bỏ qua thêm bao nhiêu giá trị nữa. Đoạn mã này có thể có nghĩa là chúng ta muốn bỏ qua `2`, gán `second` cho `4`, rồi bỏ qua `8`, `16` và `32`; hoặc chúng ta muốn bỏ qua `2` và `4`, gán `second` cho `8`, rồi bỏ qua `16` và `32`; và cứ thế.
Tên biến `second` không có ý nghĩa đặc biệt nào đối với Rust, vì vậy chúng ta gặp lỗi biên dịch do việc sử dụng `..` ở hai vị trí như thế này gây ra sự mơ hồ.

<!-- Các tiêu đề cũ. Đừng xóa nếu không các liên kết có thể bị hỏng. -->

<a id="extra-conditionals-with-match-guards"></a>

### Thêm điều kiện với match guard

_match guard_ là một điều kiện `if` bổ sung, được chỉ định sau pattern trong một nhánh `match`, và cũng phải khớp thì nhánh đó mới được chọn. Match guard hữu ích khi cần diễn đạt những ý phức tạp hơn khả năng của riêng pattern. Tuy nhiên, hãy lưu ý rằng chúng chỉ dùng được trong biểu thức `match`, không dùng được trong biểu thức `if let` hoặc `while let`.

Điều kiện có thể sử dụng các biến được tạo trong pattern. Listing 19-26 cho thấy một `match` trong đó nhánh đầu tiên có pattern `Some(x)` và cả match guard `if x % 2 == 0` (điều kiện này sẽ là `true` nếu số đó là số chẵn).

<Listing number="19-26" caption="Adding a match guard to a pattern">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-26/src/main.rs:here}}
```

</Listing>

Ví dụ này sẽ in ra `The number 4 is even`. Khi `num` được so sánh với pattern ở nhánh đầu tiên, nó khớp vì `Some(4)` khớp với `Some(x)`. Sau đó, match guard kiểm tra xem phần dư của phép chia `x` cho 2 có bằng 0 hay không. Vì có, nhánh đầu tiên được chọn.

Nếu `num` là `Some(5)` thay vào đó, match guard ở nhánh đầu tiên sẽ là `false` vì phần dư của 5 chia cho 2 là 1, không bằng 0. Khi đó, Rust sẽ chuyển sang nhánh thứ hai. Nhánh này sẽ khớp vì không có match guard nên khớp với mọi biến thể `Some`.

Không có cách nào biểu đạt điều kiện `if x % 2 == 0` trong một pattern, vì vậy match guard cho phép chúng ta diễn đạt logic này. Nhược điểm của khả năng biểu đạt bổ sung này là compiler không kiểm tra tính đầy đủ khi có các biểu thức match guard.

Khi thảo luận về Listing 19-11, chúng ta đã đề cập rằng có thể dùng match guard để giải quyết vấn đề pattern che khuất biến. Hãy nhớ rằng trong biểu thức `match`, chúng ta đã tạo một biến mới bên trong pattern thay vì dùng biến ở bên ngoài `match`. Biến mới đó khiến chúng ta không thể kiểm tra giá trị của biến bên ngoài. Listing 19-27 cho thấy cách dùng match guard để khắc phục vấn đề này.

<Listing number="19-27" file-name="src/main.rs" caption="Using a match guard to test for equality with an outer variable">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-27/src/main.rs}}
```

</Listing>

Giờ đây, đoạn mã này sẽ in ra `Default case, x = Some(5)`. Pattern trong nhánh match thứ hai không tạo biến mới `y` để che khuất biến `y` bên ngoài, nhờ đó chúng ta có thể dùng `y` bên ngoài trong match guard. Thay vì chỉ định pattern là `Some(y)`, vốn sẽ che khuất `y` bên ngoài, chúng ta chỉ định `Some(n)`. Cách này tạo một biến mới `n` không che khuất biến nào, vì bên ngoài `match` không có biến `n` nào.

Match guard `if n == y` không phải là pattern nên không tạo biến mới. `y` này _chính là_ `y` bên ngoài, chứ không phải một `y` mới che khuất nó. Chúng ta có thể tìm một giá trị bằng với giá trị của `y` bên ngoài bằng cách so sánh `n` với `y`.

Bạn cũng có thể dùng toán tử _or_ `|` trong match guard để chỉ định nhiều pattern; điều kiện match guard sẽ áp dụng cho tất cả các pattern. Listing 19-28 cho thấy thứ tự ưu tiên khi kết hợp một pattern sử dụng `|` với match guard. Điểm quan trọng trong ví dụ này là match guard `if y` áp dụng cho `4`, `5` _và_ `6`, dù thoạt nhìn có thể tưởng `if y` chỉ áp dụng cho `6`.

<Listing number="19-28" caption="Combining multiple patterns with a match guard">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-28/src/main.rs:here}}
```

</Listing>

Điều kiện so khớp cho biết nhánh chỉ khớp nếu giá trị của `x` bằng `4`, `5` hoặc `6` _và_ `y` là `true`. Khi chạy đoạn mã này, pattern ở nhánh đầu tiên khớp vì `x` là `4`, nhưng match guard `if y` là `false`, nên nhánh đầu tiên không được chọn. Đoạn mã chuyển sang nhánh thứ hai, nhánh này khớp, và chương trình in ra `no`. Lý do là điều kiện `if` áp dụng cho toàn bộ pattern `4 | 5 | 6`, chứ không chỉ cho giá trị cuối cùng `6`. Nói cách khác, thứ tự ưu tiên của match guard so với pattern hoạt động như sau:

```text
(4 | 5 | 6) if y => ...
```

chứ không phải như sau:

```text
4 | 5 | (6 if y) => ...
```

Sau khi chạy đoạn mã, có thể thấy rõ cách hoạt động của thứ tự ưu tiên: Nếu match guard chỉ áp dụng cho giá trị cuối cùng trong danh sách giá trị được chỉ định bằng toán tử `|`, nhánh đó đã khớp và chương trình đã in ra `yes`.

<!-- Các tiêu đề cũ. Đừng xóa nếu không các liên kết có thể bị hỏng. -->

<a id="-bindings"></a>

### Sử dụng binding `@`

Toán tử _at_ `@` cho phép chúng ta tạo một biến lưu giữ giá trị, đồng thời kiểm tra xem giá trị đó có khớp với một pattern hay không. Trong Listing 19-29, chúng ta muốn kiểm tra xem trường `id` của `Message::Hello` có nằm trong phạm vi `3..=7` hay không. Đồng thời, chúng ta muốn gán giá trị đó cho biến `id` để có thể dùng nó trong đoạn mã tương ứng với nhánh.

<Listing number="19-29" caption="Using `@` to bind to a value in a pattern while also testing it">

```rust
{{#rustdoc_include ../listings/ch19-patterns-and-matching/listing-19-29/src/main.rs:here}}
```

</Listing>

Ví dụ này sẽ in ra `Found an id in range: 5`. Khi chỉ định `id @` trước phạm vi `3..=7`, chúng ta lưu giá trị khớp với phạm vi vào một biến tên là `id`, đồng thời kiểm tra xem giá trị đó có khớp với pattern phạm vi hay không.

Ở nhánh thứ hai, nơi pattern chỉ chỉ định một phạm vi, đoạn mã tương ứng với nhánh không có biến chứa giá trị thực tế của trường `id`. Giá trị của trường `id` có thể là 10, 11 hoặc 12, nhưng đoạn mã đi kèm pattern đó không biết giá trị nào trong số này. Đoạn mã của pattern không thể dùng giá trị từ trường `id` vì chúng ta chưa lưu giá trị `id` vào một biến.

Ở nhánh cuối cùng, nơi chúng ta chỉ định một biến mà không có phạm vi, giá trị có thể được dùng trong đoạn mã của nhánh thông qua biến tên `id`. Đó là vì chúng ta đã dùng cú pháp viết tắt cho trường của struct. Tuy nhiên, trong nhánh này, chúng ta không áp dụng phép kiểm tra nào lên giá trị trong trường `id`, như đã làm với hai nhánh đầu tiên: Pattern này khớp với mọi giá trị.

Dùng `@` cho phép chúng ta kiểm tra một giá trị và lưu giá trị đó vào biến trong cùng một pattern.

## Tóm tắt

Pattern của Rust rất hữu ích để phân biệt các loại dữ liệu khác nhau. Khi được dùng trong biểu thức `match`, Rust đảm bảo các pattern của bạn bao quát mọi giá trị có thể có; nếu không, chương trình sẽ không biên dịch được. Pattern trong câu lệnh `let` và tham số hàm giúp những cấu trúc này hữu ích hơn, cho phép phân rã giá trị thành các phần nhỏ hơn rồi gán những phần đó cho các biến. Chúng ta có thể tạo pattern đơn giản hoặc phức tạp tùy theo nhu cầu.

Tiếp theo, trong chương áp chót của cuốn sách, chúng ta sẽ tìm hiểu một số khía cạnh nâng cao của nhiều tính năng trong Rust.