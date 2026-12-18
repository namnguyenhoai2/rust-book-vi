## Dùng `Box<T>` để trỏ đến dữ liệu trên heap

Smart pointer đơn giản nhất là box, có kiểu được viết là
`Box<T>`. _Box_ cho phép bạn lưu trữ dữ liệu trên heap thay vì trên stack.
Thứ còn lại trên stack là con trỏ đến dữ liệu trên heap. Hãy xem lại Chương 4
để ôn lại sự khác biệt giữa stack và heap.

Box không gây ra chi phí hiệu năng nào, ngoài việc lưu trữ dữ liệu trên heap
thay vì trên stack. Tuy nhiên, chúng cũng không có nhiều khả năng bổ sung.
Bạn sẽ thường dùng chúng nhất trong các trường hợp sau:

- Khi bạn có một kiểu mà kích thước không thể xác định tại thời điểm biên dịch và muốn
  sử dụng một giá trị thuộc kiểu đó trong ngữ cảnh yêu cầu kích thước chính xác
- Khi bạn có một lượng dữ liệu lớn và muốn chuyển quyền sở hữu nhưng
  vẫn đảm bảo dữ liệu không bị sao chép khi chuyển
- Khi bạn muốn sở hữu một giá trị và chỉ quan tâm rằng nó là kiểu
  triển khai một trait cụ thể, thay vì thuộc một kiểu cụ thể nào đó

Chúng ta sẽ minh họa trường hợp đầu tiên trong [“Cho phép các kiểu đệ quy bằng
Box”](#enabling-recursive-types-with-boxes)<!-- ignore -->. Trong trường hợp thứ hai,
việc chuyển quyền sở hữu một lượng dữ liệu lớn có thể mất nhiều thời gian
vì dữ liệu bị sao chép qua lại trên stack. Để cải thiện hiệu năng trong trường
hợp này, ta có thể lưu trữ lượng dữ liệu lớn trên heap trong một box. Khi đó,
chỉ lượng dữ liệu nhỏ của con trỏ được sao chép qua lại trên stack, còn dữ liệu
mà nó tham chiếu vẫn nằm nguyên một chỗ trên heap. Trường hợp thứ ba được gọi là
_đối tượng trait_, và [“Dùng đối tượng trait để trừu tượng hóa hành vi
dùng chung”][trait-objects]<!-- ignore --> ở Chương 18 dành riêng cho
chủ đề đó. Vì vậy, những gì bạn học ở đây sẽ được áp dụng lại trong phần đó!

<!-- Old headings. Do not remove or links may break. -->

<a id="using-boxt-to-store-data-on-the-heap"></a>

### Lưu trữ dữ liệu trên heap

Trước khi thảo luận về trường hợp sử dụng `Box<T>` để lưu trữ trên heap, chúng ta sẽ tìm hiểu
cú pháp và cách tương tác với các giá trị được lưu trữ bên trong một `Box<T>`.

Listing 15-1 minh họa cách dùng box để lưu trữ một giá trị `i32` trên heap.

<Listing number="15-1" file-name="src/main.rs" caption="Storing an `i32` value on the heap using a box">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-01/src/main.rs}}
```

</Listing>

Chúng ta định nghĩa biến `b` có giá trị là một `Box` trỏ đến
giá trị `5`, được cấp phát trên heap. Chương trình này sẽ in ra `b = 5`; trong
trường hợp này, chúng ta có thể truy cập dữ liệu trong box tương tự như khi
dữ liệu nằm trên stack. Cũng như mọi giá trị có quyền sở hữu, khi một box ra khỏi
phạm vi, như `b` ở cuối `main`, nó sẽ được giải phóng. Việc
giải phóng diễn ra với cả box (được lưu trên stack) lẫn dữ liệu mà nó
trỏ đến (được lưu trên heap).

Lưu một giá trị đơn lẻ trên heap không hữu ích lắm, vì vậy bạn sẽ không thường
dùng box riêng lẻ theo cách này. Trong phần lớn tình huống, việc để các giá trị
như một `i32` đơn lẻ trên stack, nơi chúng được lưu theo mặc định, sẽ phù hợp hơn.
Hãy cùng xem một trường hợp mà box cho phép chúng ta định nghĩa những kiểu mà
nếu không có box thì ta không thể định nghĩa được.

### Cho phép các kiểu đệ quy bằng Box

Một giá trị thuộc _kiểu đệ quy_ có thể chứa một giá trị khác cùng kiểu như một phần
của chính nó. Kiểu đệ quy gây ra vấn đề vì Rust cần biết tại thời điểm biên dịch
một kiểu chiếm bao nhiêu không gian. Tuy nhiên, các giá trị của kiểu đệ quy có thể
được lồng vô hạn về mặt lý thuyết, nên Rust không thể biết giá trị cần bao nhiêu
không gian. Vì kích thước của box đã biết, ta có thể cho phép các kiểu đệ quy
bằng cách chèn một box vào định nghĩa kiểu đệ quy.

Để làm ví dụ về kiểu đệ quy, hãy cùng tìm hiểu danh sách cons. Đây là một kiểu dữ
liệu thường gặp trong các ngôn ngữ lập trình hàm. Kiểu danh sách cons mà chúng ta
sẽ định nghĩa khá đơn giản, ngoại trừ tính đệ quy; vì vậy, các khái niệm trong
ví dụ này sẽ hữu ích bất cứ khi nào bạn gặp những tình huống phức tạp hơn liên
quan đến kiểu đệ quy.

<!-- Old headings. Do not remove or links may break. -->

<a id="more-information-about-the-cons-list"></a>

#### Tìm hiểu danh sách Cons

_Danh sách cons_ là một cấu trúc dữ liệu bắt nguồn từ ngôn ngữ lập trình Lisp
và các biến thể của nó, gồm các cặp lồng nhau và là phiên bản danh sách liên kết
của Lisp. Tên gọi này bắt nguồn từ hàm `cons` (viết tắt của _hàm
construct_) trong Lisp, dùng để tạo một cặp mới từ hai đối số. Bằng cách
gọi `cons` trên một cặp gồm một giá trị và một cặp khác, ta có thể
tạo danh sách cons gồm các cặp đệ quy.

Ví dụ, đây là biểu diễn bằng mã giả của một danh sách cons chứa danh sách
`1, 2, 3`, với mỗi cặp được đặt trong dấu ngoặc đơn:

```text
(1, (2, (3, Nil)))
```

Mỗi phần tử trong danh sách cons chứa hai thành phần: giá trị của phần tử hiện
tại và giá trị của phần tử tiếp theo. Phần tử cuối cùng trong danh sách chỉ chứa
một giá trị gọi là `Nil`, không có phần tử tiếp theo. Danh sách cons được tạo
bằng cách gọi đệ quy hàm `cons`. Tên gọi chuẩn để chỉ trường hợp cơ sở của quá
trình đệ quy là `Nil`. Lưu ý rằng đây không giống khái niệm “null” hoặc “nil” được
thảo luận ở Chương 6, vốn là một giá trị không hợp lệ hoặc không tồn tại.

Danh sách cons không phải là cấu trúc dữ liệu thường được dùng trong Rust. Hầu hết
thời gian, khi có một danh sách các phần tử trong Rust, `Vec<T>` là lựa chọn tốt hơn.
Các kiểu dữ liệu đệ quy khác, phức tạp hơn _có_ ích trong nhiều tình huống,
nhưng bắt đầu với danh sách cons trong chương này sẽ giúp chúng ta tìm hiểu cách
box cho phép định nghĩa kiểu dữ liệu đệ quy mà không bị phân tâm nhiều.

Listing 15-2 chứa định nghĩa enum cho một danh sách cons. Lưu ý rằng đoạn mã này
chưa thể biên dịch vì kích thước của kiểu `List` chưa được xác định; chúng ta sẽ minh họa điều này.

<Listing number="15-2" file-name="src/main.rs" caption="The first attempt at defining an enum to represent a cons list data structure of `i32` values">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-02/src/main.rs:here}}
```

</Listing>

> Lưu ý: Với mục đích của ví dụ này, chúng ta triển khai danh sách cons chỉ chứa các giá trị
> `i32`. Ta có thể triển khai nó bằng generics, như đã thảo luận ở Chương 10,
> để định nghĩa một kiểu danh sách cons có thể lưu trữ giá trị thuộc bất kỳ kiểu nào.

Dùng kiểu `List` để lưu trữ danh sách `1, 2, 3` sẽ có dạng như đoạn mã trong
Listing 15-3.

<Listing number="15-3" file-name="src/main.rs" caption="Using the `List` enum to store the list `1, 2, 3`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-03/src/main.rs:here}}
```

</Listing>

Giá trị `Cons` đầu tiên chứa `1` và một giá trị `List` khác. Giá trị `List` này lại là
một giá trị `Cons` khác, chứa `2` và một giá trị `List` khác. Giá trị `List` này
lại là một giá trị `Cons` nữa, chứa `3` và một giá trị `List`, cuối cùng là
`Nil`, biến thể không đệ quy báo hiệu kết thúc danh sách.

Nếu thử biên dịch đoạn mã trong Listing 15-3, chúng ta sẽ gặp lỗi như trong
Listing 15-4.

<Listing number="15-4" caption="The error we get when attempting to define a recursive enum">

```console
{{#include ../listings/ch15-smart-pointers/listing-15-03/output.txt}}
```

</Listing>

Lỗi cho biết kiểu này “có kích thước vô hạn”. Nguyên nhân là chúng ta đã định nghĩa
`List` với một biến thể đệ quy: Nó trực tiếp chứa một giá trị khác cùng kiểu.
Do đó, Rust không thể xác định cần bao nhiêu không gian để lưu trữ một giá trị
`List`. Hãy phân tích lý do xảy ra lỗi này. Trước tiên, chúng ta sẽ xem cách
Rust xác định cần bao nhiêu không gian để lưu trữ một giá trị thuộc kiểu không đệ quy.

#### Tính kích thước của một kiểu không đệ quy

Hãy nhớ lại enum `Message` mà chúng ta đã định nghĩa trong Listing 6-2 khi thảo luận về định nghĩa enum ở Chương 6:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-02/src/main.rs:here}}
```

Để xác định cần cấp phát bao nhiêu không gian cho một giá trị `Message`, Rust xem xét
từng biến thể để tìm biến thể cần nhiều không gian nhất. Rust nhận thấy rằng
`Message::Quit` không cần không gian nào, `Message::Move` cần đủ không gian
để lưu trữ hai giá trị `i32`, và cứ tiếp tục như vậy. Vì chỉ một biến thể được
dùng tại một thời điểm, nên lượng không gian lớn nhất mà một giá trị `Message` cần sẽ là
không gian cần để lưu trữ biến thể lớn nhất.

Hãy so sánh với điều xảy ra khi Rust cố xác định cần bao nhiêu không gian cho
một kiểu đệ quy như enum `List` trong Listing 15-2. Trình biên dịch bắt đầu
bằng cách xem xét biến thể `Cons`, biến thể này chứa một giá trị kiểu `i32` và một giá trị
kiểu `List`. Vì vậy, `Cons` cần một lượng không gian bằng kích thước của
một `i32` cộng với kích thước của một `List`. Để tính lượng bộ nhớ mà kiểu
`List` cần, trình biên dịch xem xét các biến thể, bắt đầu với biến thể
`Cons`. Biến thể `Cons` chứa một giá trị kiểu `i32` và một giá trị kiểu
`List`, và quá trình này tiếp diễn vô hạn, như minh họa trong Hình 15-1.

<img alt="An infinite Cons list: a rectangle labeled 'Cons' split into two smaller rectangles. The first smaller rectangle holds the label 'i32', and the second smaller rectangle holds the label 'Cons' and a smaller version of the outer 'Cons' rectangle. The 'Cons' rectangles continue to hold smaller and smaller versions of themselves until the smallest comfortably sized rectangle holds an infinity symbol, indicating that this repetition goes on forever." src="img/trpl15-01.svg" class="center" style="width: 50%;" />

<span class="caption">Hình 15-1: Một `List` vô hạn gồm vô số
biến thể `Cons`</span>

<!-- Old headings. Do not remove or links may break. -->

<a id="using-boxt-to-get-a-recursive-type-with-a-known-size"></a>

#### Tạo kiểu đệ quy có kích thước xác định

Vì Rust không thể xác định cần cấp phát bao nhiêu không gian cho các kiểu được
định nghĩa đệ quy, trình biên dịch đưa ra lỗi kèm theo gợi ý hữu ích sau:

<!-- manual-regeneration
after doing automatic regeneration, look at listings/ch15-smart-pointers/listing-15-03/output.txt and copy the relevant line
-->

```text
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Cons(i32, Box<List>),
  |               ++++    +
```

Trong gợi ý này, _indirection_ có nghĩa là thay vì lưu trữ trực tiếp một giá trị,
chúng ta nên thay đổi cấu trúc dữ liệu để lưu trữ gián tiếp giá trị bằng cách
lưu trữ một con trỏ trỏ đến giá trị đó.

Vì `Box<T>` là một con trỏ, Rust luôn biết `Box<T>`
cần bao nhiêu không gian: Kích thước của một con trỏ không thay đổi tùy theo lượng dữ liệu mà nó
trỏ đến. Điều này có nghĩa là chúng ta có thể đặt một `Box<T>` bên trong biến thể `Cons` thay
vì đặt trực tiếp một giá trị `List` khác. `Box<T>` sẽ trỏ đến giá trị `List`
tiếp theo, nằm trên heap chứ không nằm bên trong biến thể `Cons`.
Về mặt khái niệm, chúng ta vẫn có một danh sách được tạo từ các danh sách chứa những danh sách khác, nhưng
cách triển khai này giờ giống như đặt các mục cạnh nhau hơn là lồng chúng vào nhau.

Chúng ta có thể thay đổi định nghĩa enum `List` trong Listing 15-2 và cách sử dụng
`List` trong Listing 15-3 thành đoạn mã trong Listing 15-5, đoạn mã này sẽ biên dịch được.

<Listing number="15-5" file-name="src/main.rs" caption="The definition of `List` that uses `Box<T>` in order to have a known size">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-05/src/main.rs}}
```

</Listing>

Biến thể `Cons` cần kích thước của một `i32` cộng với không gian để lưu trữ
dữ liệu con trỏ của box. Biến thể `Nil` không lưu trữ giá trị nào, nên cần ít không gian trên
stack hơn biến thể `Cons`. Giờ đây, chúng ta biết rằng mọi giá trị `List` sẽ chiếm
kích thước của một `i32` cộng với kích thước dữ liệu con trỏ của một box. Bằng cách sử dụng box,
chúng ta đã phá vỡ chuỗi đệ quy vô hạn, nhờ đó trình biên dịch có thể xác định kích thước cần thiết để lưu trữ
một giá trị `List`. Hình 15-2 cho thấy biến thể `Cons`
trông như thế nào.

<img alt="A rectangle labeled 'Cons' split into two smaller rectangles. The first smaller rectangle holds the label 'i32', and the second smaller rectangle holds the label 'Box' with one inner rectangle that contains the label 'usize', representing the finite size of the box's pointer." src="img/trpl15-02.svg" class="center" />

<span class="caption">Hình 15-2: Một `List` có kích thước hữu hạn,
vì `Cons` chứa một `Box`</span>

Box chỉ cung cấp khả năng tham chiếu gián tiếp và cấp phát trên heap; chúng không có
các khả năng đặc biệt khác như những khả năng chúng ta sẽ tìm hiểu ở các kiểu con trỏ thông minh
khác. Chúng cũng không gây ra chi phí hiệu năng như các khả năng đặc biệt đó, vì vậy có thể hữu ích
trong những trường hợp như danh sách cons, khi tham chiếu gián tiếp là tính năng duy nhất chúng ta cần. Chúng ta sẽ tìm hiểu thêm
các trường hợp sử dụng box trong Chương 18.

Kiểu `Box<T>` là một con trỏ thông minh vì nó triển khai trait `Deref`,
cho phép xem các giá trị `Box<T>` như các tham chiếu. Khi một giá trị `Box<T>`
ra khỏi phạm vi, dữ liệu trên heap mà box trỏ đến cũng được dọn dẹp nhờ phần triển khai trait
`Drop`. Hai trait này sẽ càng quan trọng hơn đối với chức năng của các kiểu con trỏ thông minh
khác mà chúng ta sẽ thảo luận trong phần còn lại của chương này. Hãy cùng tìm hiểu kỹ hơn về hai trait này.

[trait-objects]: ch18-02-trait-objects.html#using-trait-objects-to-abstract-over-shared-behavior