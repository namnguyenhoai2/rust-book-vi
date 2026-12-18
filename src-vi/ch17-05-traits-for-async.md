<!-- Old headings. Do not remove or links may break. -->

<a id="digging-into-the-traits-for-async"></a>

## Tìm hiểu kỹ hơn về các trait dành cho async

Trong suốt chương này, chúng ta đã sử dụng các trait `Future`, `Stream` và `StreamExt`
theo nhiều cách khác nhau. Tuy vậy, đến giờ chúng ta vẫn chưa tìm hiểu quá sâu về
cách chúng hoạt động hay phối hợp với nhau, và điều đó thường không sao đối với
công việc Rust hằng ngày của bạn. Nhưng đôi khi, bạn sẽ gặp những tình huống cần
hiểu thêm một số chi tiết về các trait này, cùng với kiểu `Pin` và
trait `Unpin`. Trong phần này, chúng ta sẽ tìm hiểu vừa đủ để giúp bạn xử lý
những tình huống đó, còn phần tìm hiểu _thực sự_ chuyên sâu thì dành cho tài liệu
khác.

<!-- Old headings. Do not remove or links may break. -->

<a id="future"></a>

### Trait `Future`

Trước tiên, hãy tìm hiểu kỹ hơn về cách trait `Future` hoạt động. Rust định nghĩa trait
này như sau:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

Định nghĩa trait này bao gồm một số kiểu mới và cả những cú pháp chúng ta chưa
từng thấy, vậy nên hãy cùng tìm hiểu từng phần một.

Đầu tiên, kiểu liên kết `Output` của `Future` cho biết future sẽ phân giải thành
giá trị nào. Kiểu này tương tự như kiểu liên kết `Item` của trait
`Iterator`. Thứ hai, `Future` có phương thức `poll`, nhận một tham chiếu đặc biệt
`Pin` làm tham số `self` cùng với một tham chiếu mutable đến kiểu
`Context`, rồi trả về một `Poll<Self::Output>`. Chúng ta sẽ nói thêm về `Pin` và
`Context` sau ít phút nữa. Còn bây giờ, hãy tập trung vào kiểu mà phương thức
trả về: kiểu `Poll`:

```rust
pub enum Poll<T> {
    Ready(T),
    Pending,
}
```

Kiểu `Poll` này tương tự như một `Option`. Nó có một biến thể chứa giá trị,
`Ready(T)`, và một biến thể không chứa giá trị, `Pending`. Tuy nhiên, `Poll` có ý nghĩa
khá khác với `Option`! Biến thể `Pending` cho biết future vẫn còn việc cần làm,
nên caller sẽ cần kiểm tra lại sau. Biến thể `Ready` cho biết `Future` đã hoàn
thành công việc và giá trị `T` đã sẵn sàng.

> Lưu ý: Hiếm khi cần gọi trực tiếp `poll`, nhưng nếu cần, hãy nhớ rằng với hầu hết
> các future, caller không nên gọi lại `poll` sau khi future trả về
> `Ready`. Nhiều future sẽ panic nếu bị poll lại sau khi đã sẵn sàng. Tài liệu
> của các future có thể được poll lại an toàn sẽ nêu rõ điều đó. Điều này tương tự với cách
> `Iterator::next` hoạt động.

Khi thấy đoạn code sử dụng `await`, Rust sẽ âm thầm biên dịch nó thành code
gọi `poll`. Nếu xem lại Listing 17-4, nơi chúng ta in tiêu đề trang của một URL
sau khi tiêu đề được phân giải, bạn sẽ thấy Rust biên dịch đoạn đó thành code
đại khái (dù không hoàn toàn chính xác) như sau:

```rust,ignore
match page_title(url).poll() {
    Ready(page_title) => match page_title {
        Some(title) => println!("The title for {url} was {title}"),
        None => println!("{url} had no title"),
    }
    Pending => {
        // But what goes here?
    }
}
```

Ta nên làm gì khi future vẫn còn `Pending`? Ta cần một cách để thử lại, rồi lại thử
nữa, cho đến khi future cuối cùng sẵn sàng. Nói cách khác, ta cần một vòng lặp:

```rust,ignore
let mut page_title_fut = page_title(url);
loop {
    match page_title_fut.poll() {
        Ready(value) => match page_title {
            Some(title) => println!("The title for {url} was {title}"),
            None => println!("{url} had no title"),
        }
        Pending => {
            // continue
        }
    }
}
```

Tuy nhiên, nếu Rust biên dịch chính xác thành đoạn code đó, mỗi `await` sẽ chặn
(blocking)—hoàn toàn trái ngược với mục tiêu của chúng ta! Thay vào đó, Rust đảm bảo
vòng lặp có thể chuyển quyền điều khiển cho một thứ có khả năng tạm dừng xử lý
future này để xử lý các future khác, rồi kiểm tra lại future này sau. Như chúng ta
đã thấy, thứ đó là async runtime; việc lập lịch và điều phối này là một trong
những nhiệm vụ chính của runtime.

Trong phần [“Gửi dữ liệu giữa hai task bằng cách truyền
message”][message-passing]<!-- ignore -->, chúng ta đã mô tả việc chờ
`rx.recv`. Lệnh gọi `recv` trả về một future, và việc await future sẽ poll nó.
Chúng ta đã lưu ý rằng runtime sẽ tạm dừng future cho đến khi future sẵn sàng, với
`Some(message)` hoặc `None` khi channel đóng. Giờ đây, khi hiểu sâu hơn về
trait `Future`, đặc biệt là `Future::poll`, chúng ta có thể thấy cách thức hoạt động
của việc này. Runtime biết future chưa sẵn sàng khi nó trả về
`Poll::Pending`. Ngược lại, runtime biết future _đã_ sẵn sàng và tiếp tục xử lý nó khi
`poll` trả về `Poll::Ready(Some(message))` hoặc
`Poll::Ready(None)`.

Chi tiết chính xác về cách runtime thực hiện việc đó nằm ngoài phạm vi của cuốn sách
này, nhưng điều cốt yếu là hiểu cơ chế cơ bản của future: runtime _poll_ từng
future mà nó chịu trách nhiệm, rồi đưa future về trạng thái ngủ khi nó chưa sẵn
sàng.

<!-- Old headings. Do not remove or links may break. -->

<a id="pinning-and-the-pin-and-unpin-traits"></a>
<a id="the-pin-and-unpin-traits"></a>

### Kiểu `Pin` và trait `Unpin`

Trong Listing 17-13, chúng ta đã dùng macro `trpl::join!` để await ba
future. Tuy nhiên, thường thì ta sẽ có một collection, chẳng hạn như vector, chứa
một số lượng future chỉ được xác định khi runtime đang chạy. Hãy sửa Listing
17-13 thành đoạn code trong Listing 17-23, đưa ba future vào một vector rồi gọi
hàm `trpl::join_all` thay thế; đoạn code này hiện chưa biên dịch được.

<Listing number="17-23" caption="Awaiting futures in a collection"  file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-23/src/main.rs:here}}
```

</Listing>

Chúng ta đặt mỗi future bên trong một `Box` để biến chúng thành _trait object_,
giống như đã làm trong phần “Trả về lỗi từ `run`” ở Chương 12. (Chúng ta sẽ
tìm hiểu chi tiết về trait object ở Chương 18.) Trait object cho phép ta xem mỗi
future ẩn danh do các kiểu này tạo ra là cùng một kiểu, vì tất cả đều triển khai
trait `Future`.

Điều này có thể khiến bạn ngạc nhiên. Xét cho cùng, không async block nào trả về giá
trị, nên mỗi block tạo ra một `Future<Output = ()>`. Tuy nhiên, hãy nhớ rằng `Future` là
một trait, và trình biên dịch tạo ra một enum riêng cho từng async block, kể cả khi
chúng có cùng kiểu đầu ra. Cũng như bạn không thể đặt hai struct tự định nghĩa
khác nhau vào cùng một `Vec`, bạn cũng không thể trộn các enum do trình biên dịch
tạo ra với nhau.

Sau đó, chúng ta truyền collection future cho hàm `trpl::join_all` rồi await kết quả.
Tuy nhiên, đoạn code này không biên dịch được; dưới đây là phần liên quan trong
thông báo lỗi.

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-23
cargo build
Chỉ sao chép block `error` cuối cùng từ các lỗi
-->

```text
error[E0277]: `dyn Future<Output = ()>` cannot be unpinned
  --> src/main.rs:48:33
   |
48 |         trpl::join_all(futures).await;
   |                                 ^^^^^ the trait `Unpin` is not implemented for `dyn Future<Output = ()>`
   |
   = note: consider using the `pin!` macro
           consider using `Box::pin` if you need to access the pinned value outside of the current scope
   = note: required for `Box<dyn Future<Output = ()>>` to implement `Future`
note: required by a bound in `futures_util::future::join_all::JoinAll`
  --> file:///home/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/futures-util-0.3.30/src/future/join_all.rs:29:8
   |
27 | pub struct JoinAll<F>
   |            ------- required by a bound in this struct
28 | where
29 |     F: Future,
   |        ^^^^^^ required by this bound in `JoinAll`
```

Ghi chú trong thông báo lỗi này cho biết chúng ta nên dùng macro `pin!` để
_pin_ các giá trị, tức là đặt chúng bên trong kiểu `Pin`, kiểu này đảm bảo
các giá trị sẽ không bị di chuyển trong bộ nhớ. Thông báo lỗi cho biết cần pin vì
`dyn Future<Output = ()>` phải triển khai trait `Unpin`, nhưng hiện tại nó chưa triển khai
trait đó.

Hàm `trpl::join_all` trả về một struct có tên `JoinAll`. Struct này có tham số kiểu
`F`, với ràng buộc là phải triển khai trait `Future`.
Await trực tiếp một future bằng `await` sẽ ngầm pin future đó. Vì vậy,
chúng ta không cần dùng `pin!` ở mọi nơi muốn await future.

Tuy nhiên, ở đây chúng ta không await trực tiếp một future. Thay vào đó, chúng ta
tạo một future mới, JoinAll, bằng cách truyền một collection future cho hàm
`join_all`. Chữ ký của `join_all` yêu cầu kiểu của tất cả các phần tử trong
collection phải triển khai trait `Future`, và `Box<T>` chỉ triển khai
`Future` nếu `T` mà nó bao bọc là một future triển khai trait
`Unpin`.

Có rất nhiều điều cần tiếp thu! Để hiểu rõ hơn, hãy tìm hiểu thêm một chút về cách
trait `Future` thực sự hoạt động, đặc biệt là vấn đề pinning. Hãy xem lại định
nghĩa của trait `Future`:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Future {
    type Output;

    // Phương thức bắt buộc
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

Tham số `cx` và kiểu `Context` của nó là chìa khóa giúp runtime thực sự
biết khi nào cần kiểm tra một future bất kỳ mà vẫn giữ được tính lazy. Một lần nữa,
chi tiết về cách thức hoạt động nằm ngoài phạm vi của chương này; nhìn chung, bạn
chỉ cần nghĩ đến điều đó khi viết một phần triển khai `Future` tùy chỉnh. Thay vào
đó, chúng ta sẽ tập trung vào kiểu của `self`, vì đây là lần đầu tiên chúng ta
thấy một phương thức có chú thích kiểu cho `self`. Chú thích kiểu cho
`self` hoạt động giống như chú thích kiểu cho các tham số hàm khác, nhưng có hai
điểm khác biệt chính:

- Nó cho Rust biết `self` phải có kiểu nào để có thể gọi phương thức.
- Nó không thể là kiểu bất kỳ. Kiểu này bị giới hạn ở kiểu mà phương thức được
  triển khai cho, một tham chiếu hoặc smart pointer tới kiểu đó, hoặc một
  `Pin` bao bọc tham chiếu tới kiểu đó.

Chúng ta sẽ tìm hiểu thêm về cú pháp này ở [Chương 18][ch-18]<!-- ignore -->. Còn bây giờ,
chỉ cần biết rằng nếu muốn poll một future để kiểm tra xem nó đã
`Pending` hay `Ready(Output)`, ta cần một tham chiếu mutable được bọc trong
`Pin` tới kiểu đó.

`Pin` là wrapper cho các kiểu giống con trỏ như `&`, `&mut`, `Box` và `Rc`.
(Về mặt kỹ thuật, `Pin` hoạt động với các kiểu triển khai trait `Deref` hoặc `DerefMut`,
nhưng trên thực tế, điều này tương đương với việc chỉ hoạt động với tham chiếu và
con trỏ thông minh.) `Pin` bản thân nó không phải là con trỏ và không có hành vi
riêng như `Rc` và `Arc` với cơ chế đếm tham chiếu; nó chỉ đơn thuần là công cụ
mà compiler có thể dùng để áp đặt các ràng buộc về cách sử dụng con trỏ.

Nhớ lại rằng `await` được triển khai bằng cách gọi `poll` sẽ giúp giải thích
thông báo lỗi ta đã thấy trước đó, nhưng phần giải thích đó liên quan đến `Unpin`, chứ không phải
`Pin`. Vậy chính xác thì `Pin` liên quan thế nào đến `Unpin`, và vì sao `Future` cần
`self` nằm trong kiểu `Pin` để gọi `poll`?

Hãy nhớ lại phần đầu chương này: một chuỗi điểm await trong một future
được biên dịch thành một máy trạng thái, và compiler đảm bảo máy trạng thái đó
tuân theo mọi quy tắc thông thường của Rust về tính an toàn, bao gồm quy tắc về mượn
và quyền sở hữu. Để làm được điều đó, Rust xem xét dữ liệu nào cần thiết giữa một
điểm await với điểm await tiếp theo hoặc phần cuối của khối async. Sau đó, nó
tạo một biến thể tương ứng trong máy trạng thái đã biên dịch. Mỗi biến thể
được cấp quyền truy cập cần thiết vào dữ liệu sẽ được dùng trong phần đó của mã
nguồn, bằng cách nhận quyền sở hữu dữ liệu hoặc lấy tham chiếu có thể thay đổi
hay tham chiếu bất biến đến dữ liệu.

Cho đến đây thì mọi thứ đều ổn: nếu ta mắc lỗi về quyền sở hữu hoặc tham chiếu trong
một khối async, borrow checker sẽ báo cho ta biết. Nhưng khi muốn di chuyển
future tương ứng với khối đó—chẳng hạn như đưa nó vào một `Vec` để
truyền cho `join_all`—mọi thứ trở nên phức tạp hơn.

Khi di chuyển một future—dù là đẩy nó vào một cấu trúc dữ liệu để dùng làm
iterator với `join_all`, hay trả về nó từ một hàm—thực chất là ta đang di chuyển
máy trạng thái mà Rust tạo ra cho mình. Không giống như hầu hết các kiểu khác trong
Rust, các future mà Rust tạo ra cho khối async có thể chứa tham chiếu đến
chính chúng trong các trường của bất kỳ biến thể nào, như minh họa đơn giản trong Hình 17-4.

<figure>

<img alt="A single-column, three-row table representing a future, fut1, which has data values 0 and 1 in the first two rows and an arrow pointing from the third row back to the second row, representing an internal reference within the future." src="img/trpl17-04.svg" class="center" />

<figcaption>Hình 17-4: Một kiểu dữ liệu tự tham chiếu</figcaption>

</figure>

Tuy nhiên, theo mặc định, mọi đối tượng có tham chiếu đến chính nó đều không an toàn khi di chuyển,
vì tham chiếu luôn trỏ đến địa chỉ bộ nhớ thực tế của đối tượng mà chúng tham chiếu
(xem Hình 17-5). Nếu bạn di chuyển chính cấu trúc dữ liệu đó, các tham chiếu
nội bộ sẽ vẫn trỏ đến vị trí cũ. Nhưng vị trí bộ nhớ đó giờ không còn hợp lệ nữa.
Trước hết, giá trị ở đó sẽ không được cập nhật khi bạn thay đổi cấu trúc dữ liệu.
Quan trọng hơn, máy tính giờ được tự do sử dụng lại vùng nhớ đó cho mục đích khác!
Sau này, bạn có thể đọc phải dữ liệu hoàn toàn không liên quan.

<figure>

<img alt="Two tables, depicting two futures, fut1 and fut2, each of which has one column and three rows, representing the result of having moved a future out of fut1 into fut2. The first, fut1, is grayed out, with a question mark in each index, representing unknown memory. The second, fut2, has 0 and 1 in the first and second rows and an arrow pointing from its third row back to the second row of fut1, representing a pointer that is referencing the old location in memory of the future before it was moved." src="img/trpl17-05.svg" class="center" />

<figcaption>Hình 17-5: Hậu quả không an toàn khi di chuyển một kiểu dữ liệu tự tham chiếu</figcaption>

</figure>

Về lý thuyết, Rust compiler có thể cố cập nhật mọi tham chiếu đến một đối tượng
mỗi khi đối tượng đó được di chuyển, nhưng việc này có thể gây ra nhiều chi phí hiệu năng,
đặc biệt nếu cần cập nhật cả một mạng lưới tham chiếu. Thay vào đó, nếu có thể
đảm bảo cấu trúc dữ liệu đang xét _không di chuyển trong bộ nhớ_, ta sẽ không cần
cập nhật bất kỳ tham chiếu nào. Đây chính xác là mục đích của borrow checker trong Rust:
trong mã an toàn, nó ngăn bạn di chuyển bất kỳ mục nào đang được tham chiếu.

`Pin` dựa trên cơ chế đó để cung cấp cho ta chính xác bảo đảm cần thiết. Khi ta _pin_
một giá trị bằng cách bọc con trỏ trỏ đến giá trị đó trong `Pin`, giá trị ấy sẽ không thể di chuyển. Vì vậy,
nếu bạn có `Pin<Box<SomeType>>`, thì thực chất bạn đang pin giá trị `SomeType`, _chứ không phải_
con trỏ `Box`. Hình 17-6 minh họa quá trình này.

<figure>

<img alt="Three boxes laid out side by side. The first is labeled “Pin”, the second “b1”, and the third “pinned”. Within “pinned” is a table labeled “fut”, with a single column; it represents a future with cells for each part of the data structure. Its first cell has the value “0”, its second cell has an arrow coming out of it and pointing to the fourth and final cell, which has the value “1” in it, and the third cell has dashed lines and an ellipsis to indicate there may be other parts to the data structure. All together, the “fut” table represents a future which is self-referential. An arrow leaves the box labeled “Pin”, goes through the box labeled “b1” and terminates inside the “pinned” box at the “fut” table." src="img/trpl17-06.svg" class="center" />

<figcaption>Hình 17-6: Pin một `Box` trỏ đến kiểu future tự tham chiếu</figcaption>

</figure>

Thực ra, con trỏ `Box` vẫn có thể di chuyển tự do. Hãy nhớ: điều ta cần
là đảm bảo dữ liệu được tham chiếu cuối cùng vẫn ở nguyên vị trí. Nếu con trỏ
di chuyển, _nhưng dữ liệu mà nó trỏ đến_ vẫn ở nguyên vị trí như trong Hình 17-7,
thì sẽ không có vấn đề tiềm ẩn nào. (Hãy thử một bài tập độc lập: xem tài liệu
của các kiểu cũng như module `std::pin`, rồi tìm hiểu cách thực hiện
việc này với một `Pin` bọc một `Box`.) Điều cốt yếu là bản thân kiểu tự tham chiếu
không thể di chuyển, vì nó vẫn đang được pin.

<figure>

<img alt="Four boxes laid out in three rough columns, identical to the previous diagram with a change to the second column. Now there are two boxes in the second column, labeled “b1” and “b2”, “b1” is grayed out, and the arrow from “Pin” goes through “b2” instead of “b1”, indicating that the pointer has moved from “b1” to “b2”, but the data in “pinned” has not moved." src="img/trpl17-07.svg" class="center" />

<figcaption>Hình 17-7: Di chuyển một `Box` trỏ đến kiểu future tự tham chiếu</figcaption>

</figure>

Tuy nhiên, hầu hết các kiểu đều hoàn toàn an toàn khi di chuyển, ngay cả khi chúng nằm sau một con trỏ
`Pin`. Ta chỉ cần quan tâm đến việc pin khi các mục có tham chiếu nội bộ. Các giá trị nguyên thủy như số và giá trị Boolean đều an toàn,
vì rõ ràng chúng không có tham chiếu nội bộ nào.
Hầu hết các kiểu bạn thường dùng trong Rust cũng vậy. Chẳng hạn, bạn có thể di chuyển
một `Vec` mà không cần lo lắng. Dựa trên những gì đã tìm hiểu đến đây, nếu
có một `Pin<Vec<String>>`, bạn sẽ phải thực hiện mọi thao tác thông qua các API an toàn nhưng
hạn chế do `Pin` cung cấp, dù `Vec<String>` luôn an toàn
khi di chuyển nếu không có tham chiếu nào khác đến nó. Ta cần một cách để báo cho
compiler biết rằng có thể di chuyển các mục trong những trường hợp như vậy—và đó là lúc
`Unpin` phát huy tác dụng.

`Unpin` là một marker trait, tương tự như các trait `Send` và `Sync` mà ta đã tìm hiểu ở
Chương 16, nên bản thân nó không có chức năng nào. Marker trait chỉ tồn tại
để báo cho compiler biết rằng có thể dùng kiểu triển khai một trait nhất định trong
một ngữ cảnh cụ thể một cách an toàn. `Unpin` thông báo cho compiler rằng một kiểu nhất định _không_
cần đảm bảo giá trị đang xét có thể được di chuyển an toàn hay không.

<!--
  `<code>` nội dòng trong khối tiếp theo nhằm cho phép `<em>` nội dòng bên trong,
  theo phong cách của NoStarch, đồng thời nhấn mạnh trong phần văn bản ở đây
  rằng đó là một thứ khác biệt với kiểu thông thường.
-->

Cũng như với `Send` và `Sync`, compiler tự động triển khai `Unpin`
cho mọi kiểu mà nó có thể chứng minh là an toàn. Một trường hợp đặc biệt, cũng tương tự như
`Send` và `Sync`, là khi `Unpin` _không_ được triển khai cho một kiểu. Ký hiệu
cho trường hợp này là <code>impl !Unpin for <em>SomeType</em></code>, trong đó
<code><em>SomeType</em></code> là tên của một kiểu _cần_ duy trì
các bảo đảm đó để an toàn bất cứ khi nào con trỏ đến kiểu ấy được dùng trong một `Pin`.

Nói cách khác, có hai điều cần ghi nhớ về mối quan hệ giữa
`Pin` và `Unpin`. Thứ nhất, `Unpin` là trường hợp “thông thường”, còn `!Unpin` là
trường hợp đặc biệt. Thứ hai, việc một kiểu triển khai `Unpin` hay `!Unpin` _chỉ_
quan trọng khi bạn dùng con trỏ đã pin đến kiểu đó, chẳng hạn như <code>Pin<&mut
<em>SomeType</em>></code>.

Để hiểu rõ hơn, hãy nghĩ đến một `String`: nó có độ dài và các ký tự Unicode
tạo nên nó. Ta có thể bọc một `String` trong `Pin`, như minh họa trong Hình
17-8. Tuy nhiên, `String` tự động triển khai `Unpin`, giống như hầu hết các kiểu khác
trong Rust.

<figure>

<img alt="A box labeled “Pin” on the left with an arrow going from it to a box labeled “String” on the right. The “String” box contains the data 5usize, representing the length of the string, and the letters “h”, “e”, “l”, “l”, and “o” representing the characters of the string “hello” stored in this String instance. A dotted rectangle surrounds the “String” box and its label, but not the “Pin” box." src="img/trpl17-08.svg" class="center" />

<figcaption>Hình 17-8: Pin một `String`; đường nét đứt cho biết `String` triển khai trait `Unpin` nên không được pin</figcaption>

</figure>

Do đó, ta có thể thực hiện những việc sẽ bị xem là bất hợp lệ nếu `String` triển khai
`!Unpin` thay vào đó, chẳng hạn như thay một chuỗi bằng chuỗi khác ngay tại cùng một
vị trí trong bộ nhớ như trong Hình 17-9. Việc này không vi phạm hợp đồng của `Pin`,
vì `String` không có tham chiếu nội bộ nào khiến việc di chuyển nó trở nên không an toàn.
Đó chính là lý do nó triển khai `Unpin` thay vì `!Unpin`.

<figure>

<img alt="The same “hello” string data from the previous example, now labeled “s1” and grayed out. The “Pin” box from the previous example now points to a different String instance, one that is labeled “s2”, is valid, has a length of 7usize, and contains the characters of the string “goodbye”. s2 is surrounded by a dotted rectangle because it, too, implements the Unpin trait." src="img/trpl17-09.svg" class="center" />

<figcaption>Hình 17-9: Thay `String` bằng một `String` hoàn toàn khác trong bộ nhớ</figcaption>

</figure>

Giờ đây, chúng ta đã biết đủ để hiểu các lỗi được báo cáo cho lệnh gọi `join_all` đó
ở Listing 17-23. Ban đầu, chúng ta thử chuyển các future do
các khối async tạo ra vào một `Vec<Box<dyn Future<Output = ()>>>`, nhưng như đã thấy,
các future đó có thể chứa tham chiếu nội bộ, nên chúng không tự động
triển khai `Unpin`. Sau khi pin chúng, ta có thể truyền kiểu `Pin` thu được vào
`Vec`, với sự đảm bảo rằng dữ liệu bên dưới trong các future sẽ _không_ bị
di chuyển. Listing 17-24 cho biết cách sửa mã bằng cách gọi macro `pin!`
tại nơi định nghĩa từng future trong số ba future, đồng thời điều chỉnh kiểu trait object.

<Listing number="17-24" caption="Pinning the futures to enable moving them into the vector">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-24/src/main.rs:here}}
```

</Listing>

Ví dụ này giờ đã biên dịch và chạy được; khi chương trình đang chạy, ta có thể thêm hoặc xóa future khỏi
vector rồi join tất cả chúng.

`Pin` và `Unpin` chủ yếu quan trọng khi xây dựng các thư viện cấp thấp hoặc
khi tự xây dựng runtime, chứ không thường dùng trong công việc Rust hằng ngày.
Tuy nhiên, khi gặp các trait này trong thông báo lỗi, giờ bạn sẽ hiểu rõ hơn
cách sửa mã của mình!

> Lưu ý: Sự kết hợp giữa `Pin` và `Unpin` giúp ta có thể
> triển khai an toàn cả một nhóm kiểu phức tạp trong Rust vốn khó xử lý
> vì chúng tự tham chiếu (self-referential). Các kiểu cần đến `Pin` thường xuất hiện
> nhất trong Rust async hiện nay, nhưng đôi khi bạn cũng có thể gặp chúng
> trong những ngữ cảnh khác.
>
> Cách `Pin` và `Unpin` hoạt động cụ thể, cũng như các quy tắc mà chúng phải
> tuân thủ, được trình bày rất đầy đủ trong tài liệu API của `std::pin`, vì vậy
> nếu muốn tìm hiểu thêm, đó là một nơi tuyệt vời để bắt đầu.
>
> Nếu muốn hiểu chi tiết hơn nữa về cách mọi thứ hoạt động bên trong,
> hãy xem Chương [2][under-the-hood]<!-- ignore --> và
> [4][pinning]<!-- ignore --> trong
> [_Asynchronous Programming in Rust_][async-book].

### Trait `Stream`

Giờ đây, khi đã hiểu sâu hơn về các trait `Future`, `Pin` và `Unpin`, chúng ta
có thể chuyển sang tìm hiểu trait `Stream`. Như đã học ở phần trước của
chương này, stream tương tự như iterator bất đồng bộ. Tuy nhiên, không như `Iterator` và
`Future`, tính đến thời điểm viết sách, `Stream` chưa được định nghĩa trong thư viện chuẩn,
nhưng có một định nghĩa rất phổ biến từ crate `futures`
được sử dụng rộng rãi trong hệ sinh thái.

Hãy cùng xem lại định nghĩa của các trait `Iterator` và `Future` trước khi
tìm hiểu cách trait `Stream` có thể kết hợp chúng. Từ `Iterator`, ta
có khái niệm về một chuỗi: phương thức `next` cung cấp một
`Option<Self::Item>`. Từ `Future`, ta có khái niệm về trạng thái sẵn sàng theo thời gian:
phương thức `poll` cung cấp một `Poll<Self::Output>`. Để biểu diễn một chuỗi
các mục lần lượt trở nên sẵn sàng theo thời gian, ta định nghĩa trait `Stream` kết hợp các
đặc điểm đó:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

trait Stream {
    type Item;

    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>
    ) -> Poll<Option<Self::Item>>;
}
```

Trait `Stream` định nghĩa một kiểu liên kết có tên là `Item` để chỉ kiểu của các
mục do stream tạo ra. Điều này tương tự `Iterator`, nơi có thể có từ
không đến nhiều mục; và khác với `Future`, nơi luôn có một
`Output` duy nhất, kể cả khi đó là kiểu đơn vị `()`.

`Stream` cũng định nghĩa một phương thức để lấy các mục đó. Ta gọi phương thức này là `poll_next` để
nói rõ rằng nó thăm dò theo cách giống như `Future::poll` và tạo ra một
chuỗi các mục theo cách giống như `Iterator::next`. Kiểu trả về của phương thức
kết hợp `Poll` với `Option`. Kiểu bên ngoài là `Poll`, vì cần
kiểm tra xem nó đã sẵn sàng hay chưa, giống như với future. Kiểu bên trong là `Option`,
vì cần báo hiệu liệu còn tin nhắn nào nữa hay không, giống như với iterator.

Một định nghĩa rất tương tự có thể sẽ trở thành một phần của thư viện chuẩn Rust.
Trong thời gian chờ đợi, nó là một phần trong bộ công cụ của hầu hết các runtime,
nên bạn có thể yên tâm sử dụng; nhìn chung, mọi điều chúng ta tìm hiểu tiếp theo cũng sẽ áp dụng được!

Tuy nhiên, trong các ví dụ ở phần [“Streams: Futures in Sequence”][streams]<!--
ignore -->, chúng ta không dùng `poll_next` _hay_ `Stream`, mà
thay vào đó dùng `next` và `StreamExt`. Dĩ nhiên, ta _có thể_ làm việc trực tiếp với
API `poll_next` bằng cách tự viết các máy trạng thái `Stream`,
giống như ta _có thể_ làm việc trực tiếp với future thông qua phương thức `poll`. Tuy nhiên, dùng
`await` tiện hơn nhiều, và trait `StreamExt` cung cấp phương thức `next`
để ta làm đúng như vậy:

```rust
{{#rustdoc_include ../listings/ch17-async-await/no-listing-stream-ext/src/lib.rs:here}}
```

<!--
TODO: cập nhật phần này nếu/khi tokio và các thư viện tương tự cập nhật MSRV và chuyển sang dùng async function
trong trait, vì việc chưa hỗ trợ điều đó là lý do chúng hiện chưa có tính năng này.
-->

> Lưu ý: Định nghĩa thực tế mà chúng ta dùng ở phần trước của chương này trông hơi
> khác với định nghĩa này, vì nó hỗ trợ các phiên bản Rust chưa hỗ trợ dùng async function trong trait.
> Do đó, định nghĩa đó trông như sau:
>
> ```rust,ignore
> fn next(&mut self) -> Next<'_, Self> where Self: Unpin;
> ```
>
> Kiểu `Next` là một `struct` triển khai `Future` và cho phép ta đặt tên
> cho lifetime của tham chiếu đến `self` bằng `Next<'_, Self>`, để `await`
> có thể làm việc với phương thức này.

Trait `StreamExt` cũng là nơi chứa tất cả các phương thức hữu ích có thể
dùng với stream. `StreamExt` được tự động triển khai cho mọi kiểu
triển khai `Stream`, nhưng các trait này được định nghĩa riêng để cộng đồng có thể
tiếp tục cải tiến các API tiện ích mà không ảnh hưởng đến trait nền tảng.

Trong phiên bản `StreamExt` được dùng trong crate `trpl`, trait này không chỉ
định nghĩa phương thức `next` mà còn cung cấp một cách triển khai mặc định cho `next`
để xử lý chính xác các chi tiết khi gọi `Stream::poll_next`. Điều này có nghĩa là
ngay cả khi cần tự viết một kiểu dữ liệu dạng stream, bạn _chỉ_ cần
triển khai `Stream`; sau đó, bất kỳ ai dùng kiểu dữ liệu của bạn đều có thể dùng
`StreamExt` và các phương thức của nó ngay lập tức.

Đó là tất cả những gì chúng ta sẽ tìm hiểu về các chi tiết cấp thấp của những trait này. Để
kết thúc, hãy cùng xem future (bao gồm cả stream), task và thread kết hợp với nhau như thế nào!

[message-passing]: ch17-02-concurrency-with-async.md#sending-data-between-two-tasks-using-message-passing
[ch-18]: ch18-00-oop.html
[async-book]: https://rust-lang.github.io/async-book/
[under-the-hood]: https://rust-lang.github.io/async-book/02_execution/01_chapter.html
[pinning]: https://rust-lang.github.io/async-book/04_pinning/01_chapter.html
[first-async]: ch17-01-futures-and-syntax.html#our-first-async-program
[any-number-futures]: ch17-03-more-futures.html#working-with-any-number-of-futures
[streams]: ch17-04-streams.html