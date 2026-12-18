## Triển khai mẫu thiết kế hướng đối tượng

_Mẫu trạng thái_ là một mẫu thiết kế hướng đối tượng. Điểm cốt lõi của mẫu này là chúng ta định nghĩa một tập hợp các trạng thái mà một giá trị có thể có bên trong. Các trạng thái được biểu diễn bằng một tập hợp _đối tượng trạng thái_, và hành vi của giá trị thay đổi tùy theo trạng thái của nó. Chúng ta sẽ cùng xem một ví dụ về struct bài đăng blog có một trường để lưu trạng thái, là một đối tượng trạng thái thuộc tập hợp “bản nháp”, “đang xét duyệt” hoặc “đã xuất bản”.

Các đối tượng trạng thái có chung chức năng: Tất nhiên, trong Rust, chúng ta dùng struct và trait thay vì đối tượng và kế thừa. Mỗi đối tượng trạng thái chịu trách nhiệm về hành vi của chính nó và quyết định khi nào nó nên chuyển sang trạng thái khác. Giá trị lưu trữ một đối tượng trạng thái không biết gì về các hành vi khác nhau của các trạng thái hay thời điểm chuyển đổi giữa chúng.

Ưu điểm của việc sử dụng mẫu trạng thái là khi các yêu cầu nghiệp vụ của chương trình thay đổi, chúng ta sẽ không cần sửa mã của giá trị đang lưu trạng thái hay mã sử dụng giá trị đó. Chúng ta chỉ cần cập nhật mã bên trong một trong các đối tượng trạng thái để thay đổi quy tắc của nó hoặc có thể bổ sung thêm đối tượng trạng thái.

Trước tiên, chúng ta sẽ triển khai mẫu trạng thái theo cách hướng đối tượng truyền thống hơn. Sau đó, chúng ta sẽ dùng một cách tiếp cận tự nhiên hơn đôi chút trong Rust. Hãy cùng tìm hiểu cách triển khai dần quy trình làm việc cho bài đăng blog bằng mẫu trạng thái.

Chức năng cuối cùng sẽ như sau:

1. Bài đăng blog bắt đầu dưới dạng bản nháp trống.
1. Khi hoàn tất bản nháp, yêu cầu xét duyệt bài đăng.
1. Khi bài đăng được phê duyệt, bài đăng sẽ được xuất bản.
1. Chỉ bài đăng blog đã xuất bản mới trả về nội dung để in, nhờ đó các bài đăng chưa được phê duyệt không thể vô tình bị xuất bản.

Mọi thay đổi khác được thử thực hiện trên bài đăng đều không có tác dụng. Ví dụ: nếu chúng ta thử phê duyệt bài đăng blog dạng bản nháp trước khi yêu cầu xét duyệt, bài đăng vẫn phải là bản nháp chưa được xuất bản.

<!-- Old headings. Do not remove or links may break. -->

<a id="a-traditional-object-oriented-attempt"></a>

### Thử cách viết hướng đối tượng truyền thống

Có vô số cách tổ chức mã để giải quyết cùng một vấn đề, mỗi cách có những đánh đổi khác nhau. Phần triển khai trong mục này theo phong cách hướng đối tượng truyền thống hơn; cách này có thể viết được trong Rust nhưng không tận dụng một số thế mạnh của Rust. Sau đây, chúng ta sẽ trình bày một giải pháp khác vẫn sử dụng mẫu thiết kế hướng đối tượng, nhưng được tổ chức theo cách có thể ít quen thuộc hơn với những lập trình viên có kinh nghiệm hướng đối tượng. Chúng ta sẽ so sánh hai giải pháp để thấy được những đánh đổi khi thiết kế mã Rust khác với mã trong các ngôn ngữ khác.

Liệt kê 18-11 minh họa quy trình làm việc này dưới dạng mã: Đây là ví dụ về cách sử dụng API mà chúng ta sẽ triển khai trong một library crate có tên là `blog`. Mã này chưa thể biên dịch vì chúng ta chưa triển khai crate `blog`.

<Listing number="18-11" file-name="src/main.rs" caption="Code that demonstrates the desired behavior we want our `blog` crate to have">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch18-oop/listing-18-11/src/main.rs:all}}
```

</Listing>

Chúng ta muốn cho phép người dùng tạo một bài đăng blog mới dưới dạng bản nháp bằng `Post::new`. Chúng ta muốn cho phép thêm văn bản vào bài đăng blog. Nếu thử lấy nội dung bài đăng ngay lập tức, trước khi bài được phê duyệt, chúng ta sẽ không nhận được văn bản nào vì bài đăng vẫn là bản nháp. Chúng ta đã thêm `assert_eq!` vào mã để minh họa. Một unit test phù hợp là xác nhận rằng bài đăng blog dạng bản nháp trả về chuỗi rỗng từ phương thức `content`, nhưng chúng ta sẽ không viết test cho ví dụ này.

Tiếp theo, chúng ta muốn cho phép yêu cầu xét duyệt bài đăng, và muốn `content` trả về chuỗi rỗng trong khi chờ xét duyệt. Khi bài đăng được phê duyệt, bài sẽ được xuất bản, nghĩa là văn bản của bài đăng sẽ được trả về khi gọi `content`.

Lưu ý rằng kiểu duy nhất chúng ta tương tác với trong crate là kiểu `Post`. Kiểu này sẽ sử dụng mẫu trạng thái và lưu một giá trị thuộc một trong ba đối tượng trạng thái, đại diện cho các trạng thái khác nhau mà bài đăng có thể ở — bản nháp, đang xét duyệt hoặc đã xuất bản. Việc chuyển từ trạng thái này sang trạng thái khác sẽ được quản lý bên trong kiểu `Post`. Các trạng thái thay đổi để phản hồi những phương thức mà người dùng library gọi trên instance `Post`, nhưng người dùng không cần trực tiếp quản lý việc thay đổi trạng thái. Ngoài ra, người dùng không thể mắc lỗi về trạng thái, chẳng hạn như xuất bản bài đăng trước khi bài được xét duyệt.

<!-- Old headings. Do not remove or links may break. -->

<a id="defining-post-and-creating-a-new-instance-in-the-draft-state"></a>

#### Định nghĩa `Post` và tạo instance mới

Hãy bắt đầu triển khai library! Chúng ta biết mình cần một struct `Post` công khai để lưu nội dung, vì vậy ta sẽ bắt đầu bằng định nghĩa struct và hàm `new` công khai đi kèm để tạo instance của `Post`, như trong Liệt kê 18-12. Ta cũng sẽ tạo một trait `State` riêng tư để định nghĩa hành vi mà mọi đối tượng trạng thái của một `Post` cần có.

Tiếp theo, `Post` sẽ lưu một trait object của `Box<dyn State>` bên trong một `Option<T>` trong trường riêng tư có tên `state` để lưu đối tượng trạng thái. Bạn sẽ sớm thấy vì sao cần có `Option<T>`.

<Listing number="18-12" file-name="src/lib.rs" caption="Definition of a `Post` struct and a `new` function that creates a new `Post` instance, a `State` trait, and a `Draft` struct">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-12/src/lib.rs}}
```

</Listing>

Trait `State` định nghĩa hành vi dùng chung giữa các trạng thái bài đăng khác nhau. Các đối tượng trạng thái là `Draft`, `PendingReview` và `Published`, và tất cả đều sẽ triển khai trait `State`. Hiện tại, trait này chưa có phương thức nào; trước tiên, chúng ta chỉ định nghĩa trạng thái `Draft` vì đó là trạng thái mà chúng ta muốn bài đăng bắt đầu.

Khi tạo một `Post` mới, chúng ta đặt trường `state` của nó thành một giá trị `Some` lưu một `Box`. `Box` này trỏ đến một instance mới của struct `Draft`. Điều này đảm bảo rằng mỗi khi tạo một instance `Post` mới, nó sẽ bắt đầu ở trạng thái bản nháp. Vì trường `state` của `Post` là riêng tư nên không có cách nào tạo một `Post` ở trạng thái khác! Trong hàm `Post::new`, chúng ta đặt trường `content` thành một `String` mới, rỗng.

#### Lưu văn bản nội dung bài đăng

Trong Liệt kê 18-11, chúng ta thấy rằng cần có khả năng gọi phương thức tên là `add_text` và truyền cho phương thức một `&str`, sau đó giá trị này được thêm làm nội dung văn bản của bài đăng blog. Chúng ta triển khai việc này dưới dạng một phương thức, thay vì để lộ trường `content` dưới dạng `pub`, để sau này có thể triển khai một phương thức kiểm soát cách đọc dữ liệu trong trường `content`. Phương thức `add_text` khá đơn giản, vậy hãy thêm phần triển khai trong Liệt kê 18-13 vào khối `impl
Post`.

<Listing number="18-13" file-name="src/lib.rs" caption="Implementing the `add_text` method to add text to a post’s `content`">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-13/src/lib.rs:here}}
```

</Listing>

Phương thức `add_text` nhận một tham chiếu có thể thay đổi đến `self` vì chúng ta đang thay đổi instance `Post` mà ta gọi `add_text` trên đó. Sau đó, chúng ta gọi `push_str` trên `String` trong `content` và truyền đối số `text` để thêm vào `content` đã lưu. Hành vi này không phụ thuộc vào trạng thái của bài đăng, vì vậy nó không thuộc về mẫu trạng thái. Phương thức `add_text` hoàn toàn không tương tác với trường `state`, nhưng đây vẫn là một phần trong hành vi mà chúng ta muốn hỗ trợ.

<!-- Old headings. Do not remove or links may break. -->

<a id="ensuring-the-content-of-a-draft-post-is-empty"></a>

#### Đảm bảo nội dung của bài đăng dạng bản nháp là rỗng

Ngay cả sau khi gọi `add_text` và thêm nội dung vào bài đăng, chúng ta vẫn muốn phương thức `content` trả về một lát chuỗi rỗng vì bài đăng vẫn ở trạng thái bản nháp, như thể hiện trong lần `assert_eq!` đầu tiên ở Liệt kê 18-11. Trước mắt, hãy triển khai phương thức `content` theo cách đơn giản nhất để đáp ứng yêu cầu này: luôn trả về một lát chuỗi rỗng. Chúng ta sẽ thay đổi phần này sau khi triển khai khả năng chuyển trạng thái bài đăng để bài có thể được xuất bản. Cho đến nay, bài đăng chỉ có thể ở trạng thái bản nháp, nên nội dung bài đăng phải luôn rỗng. Liệt kê 18-14 cho thấy phần triển khai tạm thời này.

<Listing number="18-14" file-name="src/lib.rs" caption="Adding a placeholder implementation for the `content` method on `Post` that always returns an empty string slice">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-14/src/lib.rs:here}}
```

</Listing>

Với phương thức `content` vừa thêm, mọi thứ trong Liệt kê 18-11 cho đến lần `assert_eq!` đầu tiên đều hoạt động như mong muốn.

<!-- Old headings. Do not remove or links may break. -->

<a id="requesting-a-review-of-the-post-changes-its-state"></a>
<a id="requesting-a-review-changes-the-posts-state"></a>

#### Yêu cầu xét duyệt, qua đó thay đổi trạng thái bài đăng

Tiếp theo, chúng ta cần bổ sung chức năng yêu cầu xét duyệt bài đăng, qua đó thay đổi trạng thái từ `Draft` sang `PendingReview`. Liệt kê 18-15 cho thấy đoạn mã này.

<Listing number="18-15" file-name="src/lib.rs" caption="Implementing `request_review` methods on `Post` and the `State` trait">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-15/src/lib.rs:here}}
```

</Listing>

Chúng ta thêm cho `Post` một phương thức công khai tên là `request_review`, phương thức này nhận một tham chiếu có thể thay đổi đến `self`. Sau đó, chúng ta gọi một phương thức `request_review` nội bộ trên trạng thái hiện tại của `Post`. Phương thức `request_review` thứ hai này tiêu thụ trạng thái hiện tại và trả về một trạng thái mới.

Chúng ta thêm phương thức `request_review` vào trait `State`; giờ đây, mọi kiểu triển khai trait này đều cần triển khai phương thức `request_review`.
Lưu ý rằng thay vì dùng `self`, `&self` hoặc `&mut self` làm tham số đầu tiên của phương thức, chúng ta dùng `self: Box<Self>`. Cú pháp này có nghĩa là phương thức chỉ hợp lệ khi được gọi trên một `Box` chứa kiểu đó. Cú pháp này chuyển quyền sở hữu `Box<Self>`, làm mất hiệu lực trạng thái cũ để giá trị trạng thái của `Post` có thể chuyển thành trạng thái mới.

Để tiêu thụ trạng thái cũ, phương thức `request_review` cần nhận quyền sở hữu giá trị trạng thái. Đây là lúc `Option` trong trường `state` của `Post` phát huy tác dụng: Chúng ta gọi phương thức `take` để lấy giá trị `Some` ra khỏi trường `state` và thay vào đó đặt một `None`, vì Rust không cho phép chúng ta để trống các trường trong struct. Nhờ vậy, chúng ta có thể chuyển giá trị `state` ra khỏi `Post` thay vì mượn nó. Sau đó, chúng ta sẽ đặt giá trị `state` của bài đăng thành kết quả của thao tác này.

Chúng ta cần tạm thời đặt `state` thành `None` thay vì gán trực tiếp bằng đoạn mã như `self.state = self.state.request_review();` để lấy quyền sở hữu giá trị `state`. Điều này đảm bảo `Post` không thể sử dụng giá trị `state` cũ sau khi chúng ta đã chuyển nó thành trạng thái mới.

Phương thức `request_review` trên `Draft` trả về một instance mới được đóng hộp của struct `PendingReview` mới, đại diện cho trạng thái khi bài đăng đang chờ được duyệt. Struct `PendingReview` cũng triển khai phương thức `request_review` nhưng không thực hiện chuyển đổi nào. Thay vào đó, nó trả về chính nó, vì khi chúng ta yêu cầu duyệt một bài đăng đã ở trạng thái `PendingReview`, bài đăng đó phải tiếp tục ở trạng thái `PendingReview`.

Giờ đây, chúng ta có thể bắt đầu thấy những ưu điểm của mẫu trạng thái: Phương thức `request_review` trên `Post` luôn giống nhau, bất kể giá trị `state` của nó là gì. Mỗi trạng thái chịu trách nhiệm cho các quy tắc riêng.

Chúng ta sẽ giữ nguyên phương thức `content` trên `Post`, trả về một lát cắt chuỗi rỗng. Giờ đây, chúng ta có thể có một `Post` ở trạng thái `PendingReview` cũng như ở trạng thái `Draft`, nhưng muốn có cùng hành vi ở trạng thái `PendingReview`.
Danh sách 18-11 giờ hoạt động đến lần gọi `assert_eq!` thứ hai!

<!-- Old headings. Do not remove or links may break. -->

<a id="adding-the-approve-method-that-changes-the-behavior-of-content"></a>
<a id="adding-approve-to-change-the-behavior-of-content"></a>

#### Thêm `approve` để Thay đổi Hành vi của `content`

Phương thức `approve` sẽ tương tự phương thức `request_review`: Nó sẽ đặt `state` thành giá trị mà trạng thái hiện tại cho biết nó nên có khi được duyệt, như minh họa trong Danh sách 18-16.

<Listing number="18-16" file-name="src/lib.rs" caption="Implementing the `approve` method on `Post` and the `State` trait">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-16/src/lib.rs:here}}
```

</Listing>

Chúng ta thêm phương thức `approve` vào trait `State` và thêm một struct mới triển khai `State`, trạng thái `Published`.

Tương tự cách `request_review` trên `PendingReview` hoạt động, nếu chúng ta gọi phương thức `approve` trên một `Draft`, thì thao tác này sẽ không có tác dụng vì `approve` sẽ trả về `self`. Khi gọi `approve` trên `PendingReview`, phương thức trả về một instance mới được đóng hộp của struct `Published`. Struct `Published` triển khai trait `State`, và với cả phương thức `request_review` lẫn phương thức `approve`, nó đều trả về chính nó vì trong những trường hợp đó, bài đăng phải tiếp tục ở trạng thái `Published`.

Giờ chúng ta cần cập nhật phương thức `content` trên `Post`. Chúng ta muốn giá trị được trả về từ `content` phụ thuộc vào trạng thái hiện tại của `Post`, vì vậy chúng ta sẽ để `Post` ủy quyền cho phương thức `content` được định nghĩa trên `state` của nó, như minh họa trong Danh sách 18-17.

<Listing number="18-17" file-name="src/lib.rs" caption="Updating the `content` method on `Post` to delegate to a `content` method on `State`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch18-oop/listing-18-17/src/lib.rs:here}}
```

</Listing>

Vì mục tiêu là đặt toàn bộ các quy tắc này bên trong những struct triển khai `State`, chúng ta gọi phương thức `content` trên giá trị trong `state` và truyền instance bài đăng (tức là `self`) làm đối số. Sau đó, chúng ta trả về giá trị nhận được khi dùng phương thức `content` trên giá trị `state`.

Chúng ta gọi phương thức `as_ref` trên `Option` vì muốn lấy một tham chiếu đến giá trị bên trong `Option` thay vì quyền sở hữu giá trị đó. Vì `state` là một `Option<Box<dyn State>>`, nên khi gọi `as_ref`, một `Option<&Box<dyn
State>>` is returned. If we didn’t call `as_ref`, chúng ta sẽ gặp lỗi vì không thể chuyển `state` ra khỏi `&self` đang được mượn của tham số hàm.

Sau đó, chúng ta gọi phương thức `unwrap`, vốn chắc chắn sẽ không bao giờ panic vì biết rằng các phương thức trên `Post` đảm bảo `state` luôn chứa một giá trị `Some` sau khi các phương thức đó hoàn tất. Đây là một trong những trường hợp chúng ta đã đề cập trong phần [“Khi Bạn Biết Nhiều Hơn Trình Biên Dịch”][more-info-than-rustc]<!-- ignore --> ở Chương 9, khi chúng ta biết giá trị `None` không thể xảy ra, dù trình biên dịch không thể hiểu được điều đó.

Tại thời điểm này, khi gọi `content` trên `&Box<dyn State>`, deref coercion sẽ có hiệu lực với `&` và `Box`, nhờ đó phương thức `content` cuối cùng sẽ được gọi trên kiểu triển khai trait `State`. Điều đó có nghĩa là chúng ta cần thêm `content` vào định nghĩa trait `State`, và đây là nơi chúng ta sẽ đặt logic xác định nội dung cần trả về tùy theo trạng thái hiện tại, như minh họa trong Danh sách 18-18.

<Listing number="18-18" file-name="src/lib.rs" caption="Adding the `content` method to the `State` trait">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-18/src/lib.rs:here}}
```

</Listing>

Chúng ta thêm phần triển khai mặc định cho phương thức `content`, phương thức này trả về một lát cắt chuỗi rỗng. Điều đó có nghĩa là chúng ta không cần triển khai `content` trên các struct `Draft` và `PendingReview`. Struct `Published` sẽ ghi đè phương thức `content` và trả về giá trị trong `post.content`. Dù tiện lợi, việc để phương thức `content` trên `State` quyết định nội dung của `Post` đang làm mờ ranh giới giữa trách nhiệm của `State` và trách nhiệm của `Post`.

Lưu ý rằng phương thức này cần có chú thích lifetime, như chúng ta đã thảo luận ở Chương 10. Chúng ta nhận một tham chiếu đến `post` làm đối số và trả về tham chiếu đến một phần của `post` đó, nên lifetime của tham chiếu được trả về có liên quan đến lifetime của đối số `post`.

Vậy là xong—toàn bộ Danh sách 18-11 giờ hoạt động! Chúng ta đã triển khai mẫu trạng thái với các quy tắc trong quy trình làm việc của bài đăng blog. Logic liên quan đến các quy tắc nằm trong các đối tượng trạng thái thay vì rải rác khắp `Post`.

> ### Tại sao không dùng enum?
>
> Có thể bạn đang thắc mắc tại sao chúng ta không dùng enum với các trạng thái bài đăng có thể có làm các variant. Đây chắc chắn là một giải pháp khả thi; hãy thử và so sánh kết quả cuối cùng để xem bạn thích cách nào hơn! Một nhược điểm của việc dùng enum là mọi nơi kiểm tra giá trị của enum đều cần một biểu thức `match` hoặc tương tự để xử lý mọi variant có thể có. Cách này có thể lặp lại nhiều hơn so với giải pháp dùng trait object.

<!-- Old headings. Do not remove or links may break. -->

<a id="trade-offs-of-the-state-pattern"></a>

#### Đánh giá Mẫu Trạng thái

Chúng ta đã cho thấy Rust có thể triển khai mẫu trạng thái hướng đối tượng để đóng gói các kiểu hành vi khác nhau mà bài đăng nên có ở từng trạng thái. Các phương thức trên `Post` không cần biết gì về những hành vi khác nhau đó. Nhờ cách tổ chức mã, chúng ta chỉ cần xem một nơi để biết các cách khác nhau mà một bài đăng đã xuất bản có thể hoạt động: phần triển khai trait `State` trên struct `Published`.

Nếu tạo một cách triển khai thay thế không dùng mẫu trạng thái, có thể chúng ta sẽ dùng các biểu thức `match` trong các phương thức trên `Post`, hoặc thậm chí trong mã `main` kiểm tra trạng thái của bài đăng và thay đổi hành vi tại những nơi đó. Khi ấy, chúng ta sẽ phải xem nhiều nơi để hiểu mọi hệ quả của việc bài đăng ở trạng thái đã xuất bản.

Với mẫu trạng thái, các phương thức `Post` và những nơi chúng ta dùng `Post` không cần các biểu thức `match`, và để thêm một trạng thái mới, chúng ta chỉ cần thêm một struct mới rồi triển khai các phương thức của trait trên struct đó tại một nơi.

Cách triển khai dùng mẫu trạng thái dễ mở rộng để bổ sung thêm chức năng. Để thấy việc bảo trì mã dùng mẫu trạng thái đơn giản thế nào, hãy thử một vài gợi ý sau:

- Thêm một phương thức `reject` để chuyển trạng thái của bài viết từ `PendingReview` trở lại
  `Draft`.
- Yêu cầu gọi `approve` hai lần trước khi có thể chuyển trạng thái thành `Published`.
- Chỉ cho phép người dùng thêm nội dung văn bản khi bài viết ở trạng thái `Draft`.
  Gợi ý: hãy để đối tượng trạng thái chịu trách nhiệm xác định những gì có thể thay đổi trong
  nội dung, nhưng không chịu trách nhiệm sửa đổi `Post`.

Một nhược điểm của mẫu state là vì các trạng thái triển khai những chuyển đổi giữa
chúng, một số trạng thái sẽ phụ thuộc lẫn nhau. Nếu thêm một trạng thái khác giữa
`PendingReview` và `Published`, chẳng hạn như `Scheduled`,
chúng ta sẽ phải đổi mã trong `PendingReview` để chuyển sang
`Scheduled` thay vào đó. Sẽ đỡ tốn công hơn nếu `PendingReview` không cần
thay đổi khi thêm trạng thái mới, nhưng như vậy có nghĩa là phải chuyển sang
một mẫu thiết kế khác.

Một nhược điểm khác là chúng ta đã lặp lại một số logic. Để loại bỏ một phần
mã lặp, ta có thể thử tạo các phần triển khai mặc định cho những phương thức
`request_review` và `approve` trên trait `State`, trả về `self`.
Tuy nhiên, cách này sẽ không hiệu quả: Khi dùng `State` làm đối tượng trait, trait
không biết chính xác kiểu `self` cụ thể sẽ là gì, nên kiểu trả về không được
xác định tại thời điểm biên dịch. (Đây là một trong những quy tắc tương thích dyn đã đề cập
trước đó.)

Một phần mã lặp khác là các phần triển khai tương tự của phương thức `request_review`
và `approve` trên `Post`. Cả hai phương thức đều dùng `Option::take` với trường
`state` của `Post`, và nếu `state` là `Some`, chúng ủy quyền cho
phần triển khai cùng phương thức của giá trị được bọc, rồi đặt giá trị mới của trường
`state` thành kết quả. Nếu có nhiều phương thức trên `Post` tuân theo
mẫu này, ta có thể cân nhắc định nghĩa một macro để loại bỏ phần lặp lại (xem
phần [“Macros”][macros]<!-- ignore --> trong Chương 20).

Khi triển khai mẫu state đúng như cách định nghĩa cho các ngôn ngữ hướng đối tượng,
chúng ta chưa tận dụng hết những ưu điểm của Rust. Hãy cùng xem một số thay đổi
có thể thực hiện với crate `blog` để biến trạng thái và chuyển đổi không hợp lệ
thành lỗi tại thời điểm biên dịch.

### Biểu diễn trạng thái và hành vi bằng kiểu

Chúng tôi sẽ chỉ cho bạn cách suy nghĩ lại về mẫu state để có được một tập hợp
đánh đổi khác. Thay vì đóng gói hoàn toàn các trạng thái và chuyển đổi để mã bên
ngoài không biết về chúng, chúng ta sẽ biểu diễn các trạng thái bằng những kiểu
khác nhau. Nhờ đó, hệ thống kiểm tra kiểu của Rust sẽ ngăn việc dùng bài viết
bản nháp ở những nơi chỉ cho phép bài viết đã xuất bản bằng cách phát ra lỗi
trình biên dịch.

Hãy xem xét phần đầu tiên của `main` trong Listing 18-11:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch18-oop/listing-18-11/src/main.rs:here}}
```

</Listing>

Chúng ta vẫn cho phép tạo bài viết mới ở trạng thái bản nháp bằng `Post::new`
và thêm văn bản vào nội dung bài viết. Nhưng thay vì có phương thức `content`
trên bài viết bản nháp trả về chuỗi rỗng, ta sẽ không định nghĩa phương thức
`content` cho bài viết bản nháp. Như vậy, nếu thử lấy nội dung của bài viết bản nháp,
ta sẽ gặp lỗi trình biên dịch cho biết phương thức này không tồn tại. Nhờ đó, ta
không thể vô tình hiển thị nội dung bài viết bản nháp trong môi trường production,
vì mã đó thậm chí sẽ không biên dịch được. Listing 18-19 cho thấy định nghĩa của
struct `Post` và struct `DraftPost`, cùng các phương thức trên mỗi struct.

<Listing number="18-19" file-name="src/lib.rs" caption="A `Post` with a `content` method and a `DraftPost` without a `content` method">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-19/src/lib.rs}}
```

</Listing>

Cả hai struct `Post` và `DraftPost` đều có trường `content` riêng tư để
lưu văn bản bài viết trên blog. Các struct không còn trường `state` nữa vì
chúng ta chuyển việc biểu diễn trạng thái sang kiểu của các struct. Struct
`Post` biểu diễn bài viết đã xuất bản và có phương thức `content` trả về
`content`.

Chúng ta vẫn có hàm `Post::new`, nhưng thay vì trả về một instance của
`Post`, hàm trả về một instance của `DraftPost`. Vì `content` là riêng tư và
không có hàm nào trả về `Post`, hiện tại không thể tạo một instance của
`Post`.

Struct `DraftPost` có phương thức `add_text`, nên ta có thể thêm văn bản vào
`content` như trước, nhưng lưu ý rằng `DraftPost` không có phương thức `content`
được định nghĩa! Vì vậy, chương trình đảm bảo mọi bài viết đều bắt đầu ở trạng thái
bản nháp, và nội dung của bài viết bản nháp không thể được hiển thị. Mọi nỗ lực
vượt qua những ràng buộc này đều sẽ dẫn đến lỗi trình biên dịch.

<!-- Old headings. Do not remove or links may break. -->

<a id="implementing-transitions-as-transformations-into-different-types"></a>

Vậy làm thế nào để có bài viết đã xuất bản? Chúng ta muốn thực thi quy tắc rằng
bài viết bản nháp phải được xem xét và phê duyệt trước khi có thể xuất bản. Bài
viết ở trạng thái chờ xem xét cũng không được hiển thị nội dung. Hãy triển khai
những ràng buộc này bằng cách thêm một struct khác, `PendingReviewPost`, định nghĩa
phương thức `request_review` trên `DraftPost` để trả về một `PendingReviewPost` và
định nghĩa phương thức `approve` trên `PendingReviewPost` để trả về một `Post`, như
trong Listing 18-20.

<Listing number="18-20" file-name="src/lib.rs" caption="A `PendingReviewPost` that gets created by calling `request_review` on `DraftPost` and an `approve` method that turns a `PendingReviewPost` into a published `Post`">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-20/src/lib.rs:here}}
```

</Listing>

Các phương thức `request_review` và `approve` nhận quyền sở hữu `self`, do đó
tiêu thụ các instance `DraftPost` và `PendingReviewPost`, rồi lần lượt chuyển đổi chúng
thành một `PendingReviewPost` và một `Post` đã xuất bản. Bằng cách này,
sau khi gọi `request_review` trên các instance `DraftPost`, ta sẽ không còn instance nào
bị bỏ lại, và cứ thế. Struct `PendingReviewPost` không có phương thức `content`
được định nghĩa, nên việc thử đọc nội dung của nó sẽ gây ra lỗi trình biên dịch,
giống như với `DraftPost`. Vì cách duy nhất để có một instance `Post` đã xuất bản
có phương thức `content` được định nghĩa là gọi phương thức `approve` trên
`PendingReviewPost`, còn cách duy nhất để có một `PendingReviewPost` là gọi phương thức
`request_review` trên `DraftPost`, nên giờ đây chúng ta đã biểu diễn quy trình làm việc
của bài viết trên blog trong hệ thống kiểu.

Nhưng chúng ta cũng cần thực hiện một vài thay đổi nhỏ đối với `main`. Các phương thức
`request_review` và `approve` trả về instance mới thay vì sửa đổi struct mà chúng
được gọi trên đó, nên ta cần thêm các phép gán shadowing cho `let post =` để lưu
những instance được trả về. Ta cũng không thể giữ các assertion cho rằng nội dung
của bài viết bản nháp và bài viết đang chờ xem xét là chuỗi rỗng, mà cũng không cần
chúng nữa: Mã cố gắng sử dụng nội dung của bài viết ở những trạng thái đó giờ đây
sẽ không thể biên dịch. Mã đã cập nhật trong `main` được trình bày trong Listing 18-21.

<Listing number="18-21" file-name="src/main.rs" caption="Modifications to `main` to use the new implementation of the blog post workflow">

```rust,ignore
{{#rustdoc_include ../listings/ch18-oop/listing-18-21/src/main.rs}}
```

</Listing>

Những thay đổi cần thực hiện với `main` để gán lại `post` có nghĩa là
phần triển khai này không còn tuân theo hoàn toàn mẫu state hướng đối tượng nữa:
Các phép chuyển đổi giữa các trạng thái không còn được đóng gói hoàn toàn bên trong
phần triển khai `Post`. Tuy nhiên, bù lại, hệ thống kiểu và việc kiểm tra kiểu
diễn ra tại thời điểm biên dịch khiến trạng thái không hợp lệ trở nên bất khả thi!
Điều này đảm bảo một số lỗi, chẳng hạn như hiển thị nội dung của bài viết chưa
được xuất bản, sẽ được phát hiện trước khi đưa vào production.

Hãy thử các nhiệm vụ được gợi ý ở đầu phần này trên crate `blog` sau
Listing 18-21 để xem bạn nghĩ gì về thiết kế của phiên bản mã này. Lưu ý rằng
một số nhiệm vụ có thể đã được hoàn thành trong thiết kế này.

Chúng ta đã thấy rằng dù Rust có thể triển khai các mẫu thiết kế hướng đối tượng,
Rust cũng hỗ trợ những mẫu khác, chẳng hạn như biểu diễn trạng thái trong hệ thống
kiểu. Các mẫu này có những điểm đánh đổi khác nhau. Dù bạn có thể rất quen thuộc
với các mẫu hướng đối tượng, việc suy nghĩ lại về vấn đề để tận dụng các tính năng
của Rust có thể mang lại lợi ích, chẳng hạn như ngăn ngừa một số lỗi tại thời điểm
biên dịch. Các mẫu hướng đối tượng không phải lúc nào cũng là giải pháp tốt nhất
trong Rust do những tính năng như quyền sở hữu mà các ngôn ngữ hướng đối tượng
không có.

## Tóm tắt

Dù sau khi đọc chương này bạn có cho rằng Rust là một ngôn ngữ hướng đối tượng
hay không, giờ đây bạn đã biết có thể dùng các đối tượng trait để sử dụng một số
tính năng hướng đối tượng trong Rust. Dynamic dispatch có thể giúp mã linh hoạt
hơn, đổi lại là giảm đôi chút hiệu năng runtime. Bạn có thể tận dụng sự linh hoạt
này để triển khai các mẫu hướng đối tượng giúp mã dễ bảo trì hơn. Rust cũng có
những tính năng khác, chẳng hạn như quyền sở hữu, mà các ngôn ngữ hướng đối tượng
không có. Mẫu hướng đối tượng không phải lúc nào cũng là cách tốt nhất để tận dụng
các thế mạnh của Rust, nhưng đó vẫn là một lựa chọn.

Tiếp theo, chúng ta sẽ tìm hiểu về pattern, một tính năng khác của Rust mang lại
nhiều khả năng linh hoạt. Chúng ta đã xem qua chúng trong sách, nhưng vẫn chưa
khám phá hết khả năng của chúng. Bắt đầu thôi!

[more-info-than-rustc]: ch09-03-to-panic-or-not-to-panic.html#cases-in-which-you-have-more-information-than-the-compiler
[macros]: ch20-05-macros.html#macros