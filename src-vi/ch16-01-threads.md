## Dùng các luồng để chạy mã đồng thời

Trong hầu hết các hệ điều hành hiện nay, mã của một chương trình khi được thực thi sẽ chạy trong một _tiến trình (process)_, và hệ điều hành sẽ quản lý nhiều tiến trình cùng lúc. Trong một chương trình, bạn cũng có thể có các phần độc lập chạy đồng thời. Những tính năng cho phép chạy các phần độc lập này được gọi là _luồng (thread)_. Ví dụ, một web server có thể có nhiều luồng để phản hồi nhiều yêu cầu cùng lúc.

Chia phép tính trong chương trình thành nhiều luồng để chạy nhiều tác vụ cùng lúc có thể cải thiện hiệu năng, nhưng cũng làm tăng độ phức tạp. Vì các luồng có thể chạy đồng thời nên không có gì đảm bảo trước về thứ tự chạy của các phần mã nằm trên những luồng khác nhau. Điều này có thể dẫn đến các vấn đề như:

- Race condition, trong đó các luồng truy cập dữ liệu hoặc tài nguyên theo thứ tự không nhất quán
- Deadlock, trong đó hai luồng chờ nhau, khiến cả hai không thể tiếp tục
- Các lỗi chỉ xảy ra trong một số tình huống nhất định và khó tái hiện cũng như khắc phục một cách đáng tin cậy

Rust cố gắng giảm thiểu những tác động tiêu cực của việc sử dụng luồng, nhưng lập trình trong môi trường đa luồng vẫn cần được cân nhắc cẩn thận và đòi hỏi cấu trúc mã khác với các chương trình chạy trên một luồng.

Các ngôn ngữ lập trình triển khai luồng theo một số cách khác nhau, và nhiều hệ điều hành cung cấp API để ngôn ngữ lập trình gọi nhằm tạo luồng mới. Thư viện chuẩn Rust sử dụng mô hình triển khai luồng _1:1_, theo đó chương trình dùng một luồng của hệ điều hành cho mỗi luồng của ngôn ngữ. Có những crate triển khai các mô hình luồng khác, với những đánh đổi khác so với mô hình 1:1. (Hệ thống async của Rust, mà chúng ta sẽ tìm hiểu trong chương tiếp theo, cũng cung cấp một cách tiếp cận khác cho tính đồng thời.)

### Tạo luồng mới với `spawn`

Để tạo luồng mới, chúng ta gọi hàm `thread::spawn` và truyền vào đó một closure (chúng ta đã tìm hiểu về closure ở Chương 13) chứa mã muốn chạy trong luồng mới. Ví dụ trong Listing 16-1 in một số văn bản từ luồng chính và một số văn bản khác từ luồng mới.

<Listing number="16-1" file-name="src/main.rs" caption="Creating a new thread to print one thing while the main thread prints something else">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-01/src/main.rs}}
```

</Listing>

Lưu ý rằng khi luồng chính của một chương trình Rust kết thúc, mọi luồng được tạo ra đều sẽ bị dừng, bất kể chúng đã chạy xong hay chưa. Đầu ra của chương trình này có thể hơi khác nhau mỗi lần chạy, nhưng sẽ tương tự như sau:

<!-- Không trích xuất đầu ra vì những thay đổi trong đầu ra này không đáng kể;
các thay đổi có thể là do các luồng chạy khác nhau chứ không phải do những
thay đổi trong trình biên dịch -->

```text
hi number 1 from the main thread!
hi number 1 from the spawned thread!
hi number 2 from the main thread!
hi number 2 from the spawned thread!
hi number 3 from the main thread!
hi number 3 from the spawned thread!
hi number 4 from the main thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
```

Các lệnh gọi đến `thread::sleep` buộc một luồng tạm dừng thực thi trong một khoảng thời gian ngắn, tạo cơ hội cho luồng khác chạy. Các luồng có thể sẽ luân phiên chạy, nhưng điều này không được đảm bảo: Điều đó phụ thuộc vào cách hệ điều hành lập lịch cho các luồng. Trong lần chạy này, luồng chính in trước, dù câu lệnh in từ luồng được tạo ra xuất hiện trước trong mã. Và dù chúng ta yêu cầu luồng được tạo ra in cho đến khi `i` là `9`, nó chỉ chạy đến `5` trước khi luồng chính bị dừng.

Nếu chạy mã này mà chỉ thấy đầu ra từ luồng chính hoặc không thấy các luồng chạy đan xen, hãy thử tăng các con số trong các phạm vi để hệ điều hành có thêm cơ hội chuyển đổi giữa các luồng.

<!-- Các tiêu đề cũ. Đừng xóa nếu không các liên kết có thể bị hỏng. -->

<a id="waiting-for-all-threads-to-finish-using-join-handles"></a>

### Chờ tất cả luồng chạy xong

Mã trong Listing 16-1 không chỉ thường dừng luồng được tạo ra quá sớm do luồng chính kết thúc, mà vì không có gì đảm bảo thứ tự chạy của các luồng, chúng ta cũng không thể chắc chắn rằng luồng được tạo ra sẽ có cơ hội chạy!

Chúng ta có thể khắc phục việc luồng được tạo ra không chạy hoặc kết thúc quá sớm bằng cách lưu giá trị trả về của `thread::spawn` vào một biến. Kiểu trả về của `thread::spawn` là `JoinHandle<T>`. Một `JoinHandle<T>` là một giá trị có quyền sở hữu, khi gọi phương thức `join` trên giá trị đó, chương trình sẽ chờ luồng của nó chạy xong. Listing 16-2 cho biết cách dùng `JoinHandle<T>` của luồng mà chúng ta đã tạo trong Listing 16-1 và cách gọi `join` để đảm bảo luồng được tạo ra chạy xong trước khi `main` thoát.

<Listing number="16-2" file-name="src/main.rs" caption="Saving a `JoinHandle<T>` from `thread::spawn` to guarantee the thread is run to completion">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-02/src/main.rs}}
```

</Listing>

Gọi `join` trên handle sẽ chặn luồng hiện đang chạy cho đến khi luồng được handle đại diện kết thúc. _Chặn (blocking)_ một luồng nghĩa là ngăn luồng đó thực hiện công việc hoặc thoát. Vì chúng ta đặt lệnh gọi `join` sau vòng lặp `for` của luồng chính, chạy Listing 16-2 sẽ cho đầu ra tương tự như sau:

<!-- Không trích xuất đầu ra vì những thay đổi trong đầu ra này không đáng kể;
các thay đổi có thể là do các luồng chạy khác nhau chứ không phải do những
thay đổi trong trình biên dịch -->

```text
hi number 1 from the main thread!
hi number 2 from the main thread!
hi number 1 from the spawned thread!
hi number 3 from the main thread!
hi number 2 from the spawned thread!
hi number 4 from the main thread!
hi number 3 from the spawned thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
hi number 6 from the spawned thread!
hi number 7 from the spawned thread!
hi number 8 from the spawned thread!
hi number 9 from the spawned thread!
```

Hai luồng tiếp tục luân phiên chạy, nhưng luồng chính chờ do lệnh gọi `handle.join()` và không kết thúc cho đến khi luồng được tạo ra chạy xong.

Nhưng hãy xem điều gì xảy ra nếu thay vào đó chúng ta chuyển `handle.join()` lên trước vòng lặp `for` trong `main`, như sau:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/no-listing-01-join-too-early/src/main.rs}}
```

</Listing>

Luồng chính sẽ chờ luồng được tạo ra chạy xong rồi mới chạy vòng lặp `for`, vì vậy đầu ra sẽ không còn đan xen nữa, như sau:

<!-- Không trích xuất đầu ra vì những thay đổi trong đầu ra này không đáng kể;
các thay đổi có thể là do các luồng chạy khác nhau chứ không phải do những
thay đổi trong trình biên dịch -->

```text
hi number 1 from the spawned thread!
hi number 2 from the spawned thread!
hi number 3 from the spawned thread!
hi number 4 from the spawned thread!
hi number 5 from the spawned thread!
hi number 6 from the spawned thread!
hi number 7 from the spawned thread!
hi number 8 from the spawned thread!
hi number 9 from the spawned thread!
hi number 1 from the main thread!
hi number 2 from the main thread!
hi number 3 from the main thread!
hi number 4 from the main thread!
```

Những chi tiết nhỏ, chẳng hạn như vị trí gọi `join`, có thể ảnh hưởng đến việc các luồng của bạn có chạy cùng lúc hay không.

### Dùng closure `move` với luồng

Chúng ta thường dùng từ khóa `move` với các closure được truyền vào `thread::spawn` vì khi đó closure sẽ nhận quyền sở hữu các giá trị mà nó dùng từ môi trường, qua đó chuyển quyền sở hữu những giá trị ấy từ luồng này sang luồng khác. Trong [“Bắt giữ tham chiếu hoặc chuyển quyền sở hữu”][capture]<!-- ignore
--> ở Chương 13, chúng ta đã thảo luận về `move` trong ngữ cảnh của closure. Giờ đây, chúng ta sẽ tập trung hơn vào sự tương tác giữa `move` và `thread::spawn`.

Hãy lưu ý trong Listing 16-1 rằng closure chúng ta truyền vào `thread::spawn` không nhận đối số nào: Chúng ta không dùng dữ liệu nào từ luồng chính trong mã của luồng được tạo ra. Để dùng dữ liệu từ luồng chính trong luồng được tạo ra, closure của luồng đó phải bắt giữ các giá trị cần thiết. Listing 16-3 minh họa một nỗ lực tạo vector trong luồng chính rồi dùng nó trong luồng được tạo ra. Tuy nhiên, cách này chưa hoạt động được, như bạn sẽ thấy ngay sau đây.

<Listing number="16-3" file-name="src/main.rs" caption="Attempting to use a vector created by the main thread in another thread">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-03/src/main.rs}}
```

</Listing>

Closure dùng `v`, vì vậy nó sẽ bắt giữ `v` và đưa giá trị này vào môi trường của closure. Vì `thread::spawn` chạy closure này trong một luồng mới, chúng ta lẽ ra có thể truy cập `v` bên trong luồng mới đó. Nhưng khi biên dịch ví dụ này, chúng ta nhận được lỗi sau:

```console
{{#include ../listings/ch16-fearless-concurrency/listing-16-03/output.txt}}
```

Rust _suy luận_ cách bắt giữ `v`, và vì `println!` chỉ cần một tham chiếu đến `v`, closure cố gắng mượn `v`. Tuy nhiên, có một vấn đề: Rust không thể biết luồng được tạo ra sẽ chạy trong bao lâu, nên không biết liệu tham chiếu đến `v` có luôn còn hợp lệ hay không.

Listing 16-4 đưa ra một tình huống mà khả năng tham chiếu đến `v` không còn hợp lệ cao hơn.

<Listing number="16-4" file-name="src/main.rs" caption="A thread with a closure that attempts to capture a reference to `v` from a main thread that drops `v`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-04/src/main.rs}}
```

</Listing>

Nếu Rust cho phép chúng ta chạy mã này, có khả năng luồng được tạo ra sẽ bị đưa vào nền ngay lập tức mà không chạy chút nào. Bên trong luồng được tạo ra có một tham chiếu đến `v`, nhưng luồng chính lập tức loại bỏ `v` bằng cách dùng hàm `drop` mà chúng ta đã tìm hiểu ở Chương 15. Sau đó, khi luồng được tạo ra bắt đầu thực thi, `v` không còn hợp lệ nữa, nên tham chiếu đến nó cũng không hợp lệ. Không ổn rồi!

Để sửa lỗi trình biên dịch trong Listing 16-3, chúng ta có thể làm theo gợi ý trong thông báo lỗi:

<!-- tái tạo thủ công
sau khi tái tạo tự động, hãy xem listings/ch16-fearless-concurrency/listing-16-03/output.txt và sao chép phần liên quan
-->

```text
help: to force the closure to take ownership of `v` (and any other referenced variables), use the `move` keyword
  |
6 |     let handle = thread::spawn(move || {
  |                                ++++
```

Bằng cách thêm từ khóa `move` trước closure, chúng ta buộc closure nhận quyền sở hữu các giá trị nó đang dùng thay vì để Rust suy luận rằng closure nên mượn các giá trị đó. Thay đổi đối với Listing 16-3 được thể hiện trong Listing 16-5 sẽ biên dịch và chạy như chúng ta mong muốn.

<Listing number="16-5" file-name="src/main.rs" caption="Using the `move` keyword to force a closure to take ownership of the values it uses">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-05/src/main.rs}}
```

</Listing>

Chúng ta có thể muốn thử cách tương tự để sửa mã trong Listing 16-4, nơi luồng chính gọi `drop`, bằng cách dùng closure `move`. Tuy nhiên, cách sửa này không hiệu quả vì Listing 16-4 đang cố thực hiện điều bị cấm vì một lý do khác. Nếu thêm `move` vào closure, chúng ta sẽ chuyển `v` vào môi trường của closure và không thể gọi `drop` trên giá trị đó trong luồng chính nữa. Thay vào đó, chúng ta sẽ nhận được lỗi trình biên dịch sau:

```console
{{#include ../listings/ch16-fearless-concurrency/output-only-01-move-drop/output.txt}}
```

Một lần nữa, các quy tắc về quyền sở hữu của Rust đã giúp chúng ta! Chúng ta gặp lỗi với đoạn mã trong
Listing 16-3 vì Rust thận trọng và chỉ mượn `v` cho
thread, nghĩa là về lý thuyết, thread chính có thể làm mất hiệu lực tham chiếu của thread được tạo.
Khi bảo Rust chuyển quyền sở hữu `v` sang thread được tạo, chúng ta
đảm bảo với Rust rằng thread chính sẽ không dùng `v` nữa.
Nếu thay đổi Listing 16-4 theo cách tương tự, chúng ta sẽ vi phạm các quy tắc về quyền sở hữu
khi cố dùng `v` trong thread chính. Từ khóa `move` ghi đè
mặc định thận trọng của Rust là mượn; nó không cho phép chúng ta vi phạm các
quy tắc về quyền sở hữu.

Giờ đây, sau khi đã tìm hiểu thread là gì và các phương thức do
API thread cung cấp, hãy cùng xem một số tình huống mà chúng ta có thể dùng thread.

[capture]: ch13-01-closures.html#capturing-references-or-moving-ownership