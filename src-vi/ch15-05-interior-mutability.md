## `RefCell<T>` và mẫu tính khả biến nội tại (interior mutability)

_Tính khả biến nội tại_ là một mẫu thiết kế trong Rust cho phép bạn sửa đổi dữ liệu ngay cả khi có các tham chiếu bất biến đến dữ liệu đó; thông thường, quy tắc mượn (borrowing) không cho phép thao tác này. Để sửa đổi dữ liệu, mẫu này dùng mã `unsafe` bên trong một cấu trúc dữ liệu nhằm nới lỏng các quy tắc thông thường của Rust về sửa đổi và mượn. Mã không an toàn (unsafe code) cho trình biên dịch biết rằng chúng ta đang tự kiểm tra các quy tắc thay vì dựa vào trình biên dịch; chúng ta sẽ tìm hiểu thêm về mã không an toàn trong Chương 20.

Chúng ta chỉ có thể dùng các kiểu áp dụng mẫu tính khả biến nội tại khi có thể đảm bảo các quy tắc mượn được tuân thủ tại runtime, dù trình biên dịch không thể đảm bảo điều đó. Khi ấy, mã `unsafe` liên quan được bọc trong một API an toàn, còn kiểu bên ngoài vẫn bất biến.

Hãy tìm hiểu khái niệm này bằng cách xem xét kiểu `RefCell<T>` sau đây, kiểu này áp dụng mẫu tính khả biến nội tại.

<!-- Old headings. Do not remove or links may break. -->

<a id="enforcing-borrowing-rules-at-runtime-with-refcellt"></a>

### Thực thi quy tắc mượn tại runtime

Không giống như `Rc<T>`, kiểu `RefCell<T>` biểu thị quyền sở hữu duy nhất đối với dữ liệu mà nó chứa. Vậy điều gì khiến `RefCell<T>` khác với một kiểu như `Box<T>`? Hãy nhớ lại các quy tắc mượn bạn đã học trong Chương 4:

- Tại một thời điểm bất kỳ, bạn có thể có _hoặc_ một tham chiếu khả biến, hoặc bất kỳ số lượng tham chiếu bất biến nào (nhưng không thể có cả hai).
- Các tham chiếu phải luôn hợp lệ.

Với tham chiếu và `Box<T>`, các bất biến của quy tắc mượn được thực thi tại thời điểm biên dịch. Với `RefCell<T>`, các bất biến này được thực thi _tại runtime_. Với tham chiếu, nếu vi phạm các quy tắc này, bạn sẽ gặp lỗi trình biên dịch. Với `RefCell<T>`, nếu vi phạm các quy tắc này, chương trình sẽ panic rồi thoát.

Ưu điểm của việc kiểm tra quy tắc mượn tại thời điểm biên dịch là lỗi được phát hiện sớm hơn trong quá trình phát triển, đồng thời không ảnh hưởng đến hiệu năng runtime vì mọi phân tích đều được hoàn tất từ trước. Vì những lý do đó, kiểm tra quy tắc mượn tại thời điểm biên dịch là lựa chọn tốt nhất trong phần lớn trường hợp, và đó là lý do đây là mặc định của Rust.

Ngược lại, ưu điểm của việc kiểm tra quy tắc mượn tại runtime là một số tình huống an toàn về bộ nhớ có thể được cho phép, dù chúng sẽ bị các bước kiểm tra tại thời điểm biên dịch từ chối. Phân tích tĩnh, chẳng hạn như phân tích của trình biên dịch Rust, vốn có tính thận trọng. Một số thuộc tính của mã không thể được phát hiện bằng cách phân tích mã: ví dụ nổi tiếng nhất là Bài toán dừng (Halting Problem), nằm ngoài phạm vi của cuốn sách này nhưng là một chủ đề thú vị để tìm hiểu.

Vì có một số phép phân tích không thể thực hiện được, nếu trình biên dịch Rust không thể chắc chắn mã tuân thủ các quy tắc quyền sở hữu, nó có thể từ chối một chương trình đúng; theo cách này, trình biên dịch hành xử thận trọng. Nếu Rust chấp nhận một chương trình sai, người dùng sẽ không thể tin tưởng vào các đảm bảo mà Rust đưa ra. Tuy nhiên, nếu Rust từ chối một chương trình đúng, lập trình viên sẽ gặp bất tiện, nhưng không có hậu quả thảm khốc nào xảy ra. Kiểu `RefCell<T>` hữu ích khi bạn chắc chắn mã của mình tuân thủ các quy tắc mượn nhưng trình biên dịch không thể hiểu và đảm bảo điều đó.

Tương tự như `Rc<T>`, `RefCell<T>` chỉ dùng được trong các tình huống đơn luồng và sẽ gây ra lỗi biên dịch nếu bạn cố dùng nó trong ngữ cảnh đa luồng. Chúng ta sẽ tìm hiểu cách có được chức năng của `RefCell<T>` trong chương trình đa luồng ở Chương 16.

Sau đây là phần tóm tắt lý do chọn `Box<T>`, `Rc<T>` hoặc `RefCell<T>`:

- `Rc<T>` cho phép nhiều chủ sở hữu cùng sở hữu một dữ liệu; `Box<T>` và `RefCell<T>` chỉ có một chủ sở hữu.
- `Box<T>` cho phép các lượt mượn bất biến hoặc khả biến được kiểm tra tại thời điểm biên dịch; `Rc<T>` chỉ cho phép các lượt mượn bất biến được kiểm tra tại thời điểm biên dịch; `RefCell<T>` cho phép các lượt mượn bất biến hoặc khả biến được kiểm tra tại runtime.
- Vì `RefCell<T>` cho phép các lượt mượn khả biến được kiểm tra tại runtime, bạn có thể sửa đổi giá trị bên trong `RefCell<T>` ngay cả khi `RefCell<T>` là bất biến.

Việc sửa đổi giá trị bên trong một giá trị bất biến chính là mẫu tính khả biến nội tại. Hãy xem một tình huống mà tính khả biến nội tại hữu ích và tìm hiểu cách nó có thể hoạt động.

<!-- Old headings. Do not remove or links may break. -->

<a id="interior-mutability-a-mutable-borrow-to-an-immutable-value"></a>

### Sử dụng tính khả biến nội tại

Một hệ quả của quy tắc mượn là khi bạn có một giá trị bất biến, bạn không thể mượn nó theo cách khả biến. Ví dụ, đoạn mã sau sẽ không biên dịch:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/no-listing-01-cant-borrow-immutable-as-mutable/src/main.rs}}
```

Nếu thử biên dịch đoạn mã này, bạn sẽ gặp lỗi sau:

```console
{{#include ../listings/ch15-smart-pointers/no-listing-01-cant-borrow-immutable-as-mutable/output.txt}}
```

Tuy nhiên, có những tình huống mà một giá trị tự sửa đổi trong các phương thức của nó nhưng vẫn biểu hiện như bất biến đối với mã khác sẽ rất hữu ích. Mã bên ngoài các phương thức của giá trị đó sẽ không thể sửa đổi giá trị. Dùng `RefCell<T>` là một cách để có được tính khả biến nội tại, nhưng `RefCell<T>` không hoàn toàn lách được quy tắc mượn: borrow checker trong trình biên dịch cho phép tính khả biến nội tại này, còn các quy tắc mượn được kiểm tra tại runtime. Nếu vi phạm các quy tắc, bạn sẽ gặp lỗi `panic!` thay vì lỗi trình biên dịch.

Hãy cùng tìm hiểu một ví dụ thực tế mà chúng ta có thể dùng `RefCell<T>` để sửa đổi một giá trị bất biến và xem vì sao điều đó hữu ích.

<!-- Old headings. Do not remove or links may break. -->

<a id="a-use-case-for-interior-mutability-mock-objects"></a>

#### Kiểm thử bằng đối tượng giả lập

Đôi khi, khi kiểm thử, lập trình viên sẽ dùng một kiểu thay cho một kiểu khác để quan sát một hành vi cụ thể và xác nhận rằng hành vi đó được triển khai chính xác. Kiểu thay thế này được gọi là _test double_. Hãy hình dung nó giống như diễn viên đóng thế trong phim: một người thay diễn viên thực hiện một cảnh đặc biệt nguy hiểm. Test double thay thế các kiểu khác khi chúng ta chạy kiểm thử. _Mock object_ là một kiểu test double cụ thể, ghi lại những gì xảy ra trong quá trình kiểm thử để bạn có thể xác nhận rằng các hành động mong muốn đã diễn ra.

Rust không có object theo cùng nghĩa như các ngôn ngữ khác, và thư viện chuẩn của Rust cũng không tích hợp chức năng mock object như một số ngôn ngữ khác. Tuy nhiên, bạn hoàn toàn có thể tạo một struct đảm nhiệm các mục đích tương tự như mock object.

Đây là tình huống chúng ta sẽ kiểm thử: Ta sẽ tạo một thư viện theo dõi một giá trị so với giá trị tối đa và gửi thông báo dựa trên mức độ gần với giá trị tối đa của giá trị hiện tại. Chẳng hạn, thư viện này có thể được dùng để theo dõi hạn mức số lần gọi API mà người dùng được phép thực hiện.

Thư viện của chúng ta chỉ cung cấp chức năng theo dõi một giá trị gần với giá trị tối đa đến mức nào và vào những thời điểm nào thì nên gửi thông báo nào. Các ứng dụng dùng thư viện sẽ cần cung cấp cơ chế gửi thông báo: ứng dụng có thể hiển thị trực tiếp thông báo cho người dùng, gửi email, gửi tin nhắn văn bản hoặc làm việc gì khác. Thư viện không cần biết chi tiết đó. Thư viện chỉ cần một thành phần triển khai một trait mà chúng ta sẽ cung cấp, tên là `Messenger`. Listing 15-20 trình bày mã thư viện.

<Listing number="15-20" file-name="src/lib.rs" caption="A library to keep track of how close a value is to a maximum value and warn when the value is at certain levels">

```rust,noplayground
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-20/src/lib.rs}}
```

</Listing>

Một phần quan trọng của đoạn mã này là trait `Messenger` có một phương thức tên là `send`, nhận một tham chiếu bất biến đến `self` cùng nội dung thông báo. Trait này là giao diện mà mock object cần triển khai để có thể được dùng giống như một object thực. Phần quan trọng còn lại là chúng ta muốn kiểm thử hành vi của phương thức `set_value` trên `LimitTracker`. Chúng ta có thể thay đổi giá trị truyền vào cho tham số `value`, nhưng `set_value` không trả về gì để chúng ta có thể đưa ra các xác nhận. Chúng ta muốn có thể khẳng định rằng nếu tạo một `LimitTracker` với một thành phần triển khai trait `Messenger` và một giá trị cụ thể cho `max`, thì messenger sẽ được yêu cầu gửi các thông báo thích hợp khi chúng ta truyền những con số khác nhau cho `value`.

Chúng ta cần một mock object mà khi gọi `send`, thay vì gửi email hoặc tin nhắn văn bản, chỉ ghi lại những thông báo mà nó được yêu cầu gửi. Ta có thể tạo một instance mới của mock object, tạo một `LimitTracker` dùng mock object đó, gọi phương thức `set_value` trên `LimitTracker`, rồi kiểm tra xem mock object có chứa các thông báo như mong đợi hay không. Listing 15-21 trình bày một nỗ lực triển khai mock object để làm việc đó, nhưng borrow checker không cho phép.

<Listing number="15-21" file-name="src/lib.rs" caption="An attempt to implement a `MockMessenger` that isn’t allowed by the borrow checker">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-21/src/lib.rs:here}}
```

</Listing>

Mã kiểm thử này định nghĩa một struct `MockMessenger` có trường `sent_messages` với kiểu `Vec` gồm các giá trị `String`, dùng để theo dõi những thông báo mà nó được yêu cầu gửi. Chúng ta cũng định nghĩa hàm liên kết `new` để tiện tạo các giá trị `MockMessenger` mới, ban đầu có danh sách thông báo rỗng. Sau đó, chúng ta triển khai trait `Messenger` cho `MockMessenger` để có thể truyền một `MockMessenger` cho một `LimitTracker`. Trong phần định nghĩa phương thức `send`, chúng ta nhận thông báo được truyền vào làm tham số và lưu nó vào danh sách `MockMessenger` của `sent_messages`.

Trong bài kiểm thử, chúng ta kiểm tra điều gì xảy ra khi `LimitTracker` được yêu cầu đặt
`value` thành một giá trị lớn hơn 75 phần trăm giá trị của `max`. Trước tiên, chúng ta
tạo một `MockMessenger` mới, ban đầu có danh sách thông báo trống.
Sau đó, chúng ta tạo một `LimitTracker` mới và cung cấp cho nó tham chiếu đến
`MockMessenger` mới cùng giá trị `max` là `100`. Chúng ta gọi phương thức `set_value` trên
`LimitTracker` với giá trị `80`, lớn hơn 75 phần trăm của 100.
Sau đó, chúng ta xác nhận rằng danh sách thông báo mà `MockMessenger` đang theo dõi
hiện có một thông báo.

Tuy nhiên, như minh họa ở đây, bài kiểm thử này có một vấn đề:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-21/output.txt}}
```

Chúng ta không thể sửa đổi `MockMessenger` để theo dõi các thông báo, vì phương thức
`send` nhận tham chiếu bất biến đến `self`. Chúng ta cũng không thể làm theo
gợi ý trong thông báo lỗi là dùng `&mut self` trong cả phương thức `impl` lẫn
định nghĩa trait. Chúng ta không muốn thay đổi trait `Messenger` chỉ để
phục vụ việc kiểm thử. Thay vào đó, chúng ta cần tìm cách để mã kiểm thử hoạt động
đúng với thiết kế hiện tại.

Đây là trường hợp mà tính khả biến nội tại có thể giúp ích! Chúng ta sẽ lưu
`sent_messages` bên trong một `RefCell<T>`, sau đó phương thức `send` có thể
sửa đổi `sent_messages` để lưu các thông báo đã nhận. Listing 15-22 minh họa
cách thực hiện.

<Listing number="15-22" file-name="src/lib.rs" caption="Using `RefCell<T>` to mutate an inner value while the outer value is considered immutable">

```rust,noplayground
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-22/src/lib.rs:here}}
```

</Listing>

Trường `sent_messages` hiện có kiểu `RefCell<Vec<String>>` thay vì
`Vec<String>`. Trong hàm `new`, chúng ta tạo một thực thể `RefCell<Vec<String>>`
mới bao quanh vector rỗng.

Khi triển khai phương thức `send`, tham số đầu tiên vẫn là
mượn bất biến của `self`, phù hợp với định nghĩa trait. Chúng ta gọi
`borrow_mut` trên `RefCell<Vec<String>>` trong `self.sent_messages` để lấy
tham chiếu khả biến đến giá trị bên trong `RefCell<Vec<String>>`, tức là
vector. Sau đó, chúng ta có thể gọi `push` trên tham chiếu khả biến đến vector để theo dõi
các thông báo được gửi trong quá trình kiểm thử.

Thay đổi cuối cùng cần thực hiện nằm ở phần xác nhận: Để biết vector bên trong có bao nhiêu phần tử,
chúng ta gọi `borrow` trên `RefCell<Vec<String>>` để lấy
tham chiếu bất biến đến vector.

Giờ bạn đã biết cách sử dụng `RefCell<T>`, hãy cùng tìm hiểu cách nó hoạt động!

<!-- Old headings. Do not remove or links may break. -->

<a id="keeping-track-of-borrows-at-runtime-with-refcellt"></a>

#### Theo dõi các lần mượn tại thời gian chạy

Khi tạo tham chiếu bất biến và khả biến, chúng ta lần lượt dùng cú pháp
`&` và `&mut`. Với `RefCell<T>`, chúng ta dùng các phương thức
`borrow` và `borrow_mut`, vốn thuộc API an toàn của `RefCell<T>`. Phương thức
`borrow` trả về kiểu smart pointer `Ref<T>`, còn `borrow_mut`
trả về kiểu smart pointer `RefMut<T>`. Cả hai kiểu đều triển khai `Deref`, nên chúng ta
có thể sử dụng chúng như các tham chiếu thông thường.

`RefCell<T>` theo dõi số lượng smart pointer `Ref<T>` và `RefMut<T>` đang hoạt động. Mỗi lần gọi `borrow`, `RefCell<T>`
tăng bộ đếm số lần mượn bất biến đang hoạt động. Khi một giá trị `Ref<T>`
ra khỏi phạm vi, số lần mượn bất biến giảm đi 1. Tương tự như các quy tắc mượn tại thời điểm biên dịch,
`RefCell<T>` cho phép chúng ta có nhiều lần mượn bất biến hoặc một lần mượn khả biến tại bất kỳ thời điểm nào.

Nếu cố vi phạm các quy tắc này, thay vì nhận lỗi từ trình biên dịch như khi dùng tham chiếu,
chương trình triển khai `RefCell<T>` sẽ panic tại
thời gian chạy. Listing 15-23 cho thấy một phiên bản sửa đổi của phần triển khai `send` trong
Listing 15-22. Chúng ta cố ý tạo hai lần mượn khả biến cùng hoạt động
trong một phạm vi để minh họa rằng `RefCell<T>` ngăn điều này xảy ra
tại thời gian chạy.

<Listing number="15-23" file-name="src/lib.rs" caption="Creating two mutable references in the same scope to see that `RefCell<T>` will panic">

```rust,ignore,panics
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-23/src/lib.rs:here}}
```

</Listing>

Chúng ta tạo biến `one_borrow` cho smart pointer `RefMut<T>` được trả về
từ `borrow_mut`. Sau đó, chúng ta tạo một lần mượn khả biến khác theo cách tương tự trong
biến `two_borrow`. Như vậy, trong cùng một phạm vi có hai tham chiếu khả biến,
điều này không được phép. Khi chạy các bài kiểm thử cho thư viện, mã trong Listing
15-23 sẽ biên dịch mà không có lỗi, nhưng bài kiểm thử sẽ thất bại:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-23/output.txt}}
```

Lưu ý rằng mã đã panic với thông báo `already borrowed:
BorrowMutError`. This is how `RefCell<T>` xử lý các vi phạm quy tắc mượn tại thời gian chạy.

Việc chọn phát hiện lỗi mượn tại thời gian chạy thay vì thời điểm biên dịch, như
chúng ta đã làm ở đây, có nghĩa là bạn có thể phát hiện lỗi trong mã muộn hơn
trong quá trình phát triển, thậm chí có thể đến khi mã đã được deploy lên
production. Ngoài ra, mã của bạn sẽ phải chịu một khoản giảm hiệu năng nhỏ khi chạy do
phải theo dõi các lần mượn tại thời gian chạy thay vì thời điểm biên dịch.
Tuy nhiên, dùng `RefCell<T>` giúp bạn viết một mock object có thể
tự sửa đổi để theo dõi các thông báo mà nó đã nhận, ngay cả khi đang sử dụng nó
trong ngữ cảnh chỉ cho phép các giá trị bất biến. Bạn có thể dùng `RefCell<T>`
bất chấp những đánh đổi của nó để có được nhiều chức năng hơn so với những gì các tham chiếu thông thường
cung cấp.

<!-- Old headings. Do not remove or links may break. -->

<a id="having-multiple-owners-of-mutable-data-by-combining-rc-t-and-ref-cell-t"></a>
<a id="allowing-multiple-owners-of-mutable-data-with-rct-and-refcellt"></a>

### Cho phép nhiều chủ sở hữu cùng sở hữu dữ liệu khả biến

Một cách sử dụng phổ biến của `RefCell<T>` là kết hợp với `Rc<T>`. Hãy nhớ rằng
`Rc<T>` cho phép nhiều chủ sở hữu cùng sở hữu một phần dữ liệu, nhưng chỉ cấp quyền truy cập bất biến
vào dữ liệu đó. Nếu có một `Rc<T>` chứa một `RefCell<T>`, bạn có thể
nhận được một giá trị vừa có nhiều chủ sở hữu _vừa_ có thể được sửa đổi!

Ví dụ, hãy nhớ lại ví dụ về danh sách cons trong Listing 15-18, nơi chúng ta dùng
`Rc<T>` để cho phép nhiều danh sách cùng chia sẻ quyền sở hữu một danh sách khác. Vì
`Rc<T>` chỉ chứa các giá trị bất biến, chúng ta không thể thay đổi bất kỳ giá trị nào trong
danh sách sau khi tạo chúng. Hãy thêm `RefCell<T>` để có thể
thay đổi các giá trị trong danh sách. Listing 15-24 cho thấy rằng bằng cách dùng
`RefCell<T>` trong định nghĩa `Cons`, chúng ta có thể sửa đổi giá trị được lưu trong tất cả
các danh sách.

<Listing number="15-24" file-name="src/main.rs" caption="Using `Rc<RefCell<i32>>` to create a `List` that we can mutate">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-24/src/main.rs}}
```

</Listing>

Chúng ta tạo một giá trị là thực thể của `Rc<RefCell<i32>>` và lưu nó trong một
biến tên là `value` để có thể truy cập trực tiếp về sau. Tiếp đó, chúng ta tạo
một `List` trong `a` với một biến thể `Cons` chứa `value`. Chúng ta cần clone
`value` để cả `a` lẫn `value` đều sở hữu giá trị `5` bên trong,
thay vì chuyển quyền sở hữu từ `value` sang `a` hoặc để `a` mượn
từ `value`.

Chúng ta bọc danh sách `a` trong một `Rc<T>` để khi tạo các danh sách `b` và `c`,
cả hai đều có thể tham chiếu đến `a`, giống như trong Listing 15-18.

Sau khi tạo các danh sách trong `a`, `b` và `c`, chúng ta muốn cộng thêm 10 vào
giá trị trong `value`. Chúng ta làm vậy bằng cách gọi `borrow_mut` trên `value`, thao tác này dùng tính năng tự động giải tham chiếu mà chúng ta đã thảo luận trong [“Đâu là
toán tử `->`?”][wheres-the---operator]<!-- ignore --> ở Chương 5 để giải tham chiếu
`Rc<T>` đến giá trị `RefCell<T>` bên trong. Phương thức `borrow_mut` trả về một
smart pointer `RefMut<T>`, và chúng ta dùng toán tử giải tham chiếu trên nó để thay đổi
giá trị bên trong.

Khi in `a`, `b` và `c`, chúng ta thấy tất cả đều có giá trị đã được sửa đổi là
`15` thay vì `5`:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-24/output.txt}}
```

Kỹ thuật này khá hay! Khi dùng `RefCell<T>`, ta có một giá trị `List` trông như bất biến.
Nhưng ta có thể dùng các phương thức trên `RefCell<T>` để truy cập
tính khả biến nội tại của nó, nhờ đó sửa đổi dữ liệu khi cần.
Các bước kiểm tra quy tắc mượn tại thời gian chạy giúp bảo vệ chúng ta khỏi tình trạng data race, và
đôi khi việc đánh đổi một chút tốc độ để có được sự linh hoạt này trong cấu trúc dữ liệu cũng đáng giá. Lưu ý rằng
`RefCell<T>` không hoạt động với mã đa luồng!
`Mutex<T>` là phiên bản an toàn cho luồng của `RefCell<T>`, và chúng ta sẽ thảo luận
về `Mutex<T>` ở Chương 16.

[wheres-the---operator]: ch05-03-method-syntax.html#wheres-the---operator