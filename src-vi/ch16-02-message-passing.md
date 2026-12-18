<!-- Old headings. Do not remove or links may break. -->

<a id="using-message-passing-to-transfer-data-between-threads"></a>

## Truyền dữ liệu giữa các thread bằng cách truyền thông điệp

Một cách tiếp cận ngày càng phổ biến để bảo đảm tính đồng thời an toàn là truyền thông điệp (message passing), trong đó các thread hoặc actor giao tiếp với nhau bằng cách gửi thông điệp chứa dữ liệu. Ý tưởng này được tóm gọn trong câu khẩu hiệu từ [tài liệu ngôn ngữ Go](https://golang.org/doc/effective_go.html#concurrency): “Đừng giao tiếp bằng cách chia sẻ bộ nhớ; thay vào đó, hãy chia sẻ bộ nhớ bằng cách giao tiếp.”

Để thực hiện tính đồng thời bằng cách gửi thông điệp, thư viện chuẩn của Rust cung cấp một triển khai channel (kênh). _Channel_ là một khái niệm lập trình tổng quát, cho phép gửi dữ liệu từ thread này sang thread khác.

Bạn có thể hình dung channel trong lập trình giống như một dòng chảy theo một chiều, chẳng hạn như suối hoặc sông. Nếu bạn thả một vật như vịt cao su xuống sông, nó sẽ trôi xuôi dòng đến cuối con sông.

Channel có hai đầu: đầu gửi và đầu nhận. Đầu gửi là nơi ở thượng nguồn mà bạn thả vịt cao su xuống sông, còn đầu nhận là nơi vịt cao su trôi đến ở hạ nguồn. Một phần trong code của bạn gọi các phương thức trên đầu gửi cùng với dữ liệu cần gửi, còn phần khác kiểm tra đầu nhận để xem có thông điệp nào đến hay không. Channel được xem là _đóng_ nếu một trong hai đầu gửi hoặc đầu nhận bị drop.

Ở đây, chúng ta sẽ từng bước xây dựng một chương trình có một thread tạo các giá trị rồi gửi chúng qua channel, và một thread khác nhận các giá trị đó rồi in ra. Chúng ta sẽ gửi các giá trị đơn giản giữa các thread bằng channel để minh họa tính năng này. Khi đã quen với kỹ thuật này, bạn có thể dùng channel cho bất kỳ thread nào cần giao tiếp với nhau, chẳng hạn như trong hệ thống chat hoặc hệ thống có nhiều thread thực hiện từng phần của một phép tính rồi gửi các phần đó đến một thread để tổng hợp kết quả.

Trước tiên, trong Listing 16-6, chúng ta sẽ tạo một channel nhưng chưa làm gì với nó. Lưu ý rằng đoạn code này chưa thể biên dịch vì Rust không biết chúng ta muốn gửi kiểu giá trị nào qua channel.

<Listing number="16-6" file-name="src/main.rs" caption="Creating a channel and assigning the two halves to `tx` and `rx`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-06/src/main.rs}}
```

</Listing>

Chúng ta tạo một channel mới bằng hàm `mpsc::channel`; `mpsc` là viết tắt của _multiple producer, single consumer_ (nhiều bên gửi, một bên nhận). Tóm lại, cách thư viện chuẩn của Rust triển khai channel cho phép một channel có nhiều đầu _gửi_ tạo ra giá trị, nhưng chỉ có một đầu _nhận_ tiêu thụ các giá trị đó. Hãy tưởng tượng nhiều dòng suối đổ vào một con sông lớn: Mọi thứ được gửi xuống bất kỳ dòng suối nào cũng sẽ chảy vào con sông ở cuối. Hiện tại, chúng ta sẽ bắt đầu với một bên gửi duy nhất, nhưng sau khi ví dụ này chạy được, chúng ta sẽ bổ sung nhiều bên gửi.

Hàm `mpsc::channel` trả về một tuple. Phần tử đầu tiên là đầu gửi—bộ truyền—còn phần tử thứ hai là đầu nhận—bộ nhận. Các chữ viết tắt `tx` và `rx` thường được dùng trong nhiều lĩnh vực để chỉ _transmitter_ và _receiver_, nên chúng ta đặt tên biến như vậy để thể hiện mỗi đầu. Chúng ta dùng câu lệnh `let` với một pattern để phân rã tuple; chúng ta sẽ thảo luận về cách dùng pattern trong câu lệnh `let` và việc phân rã trong Chương 19. Tạm thời, bạn chỉ cần biết rằng dùng câu lệnh `let` theo cách này là một cách thuận tiện để lấy các phần tử của tuple do `mpsc::channel` trả về.

Hãy chuyển đầu gửi vào một thread được tạo mới và để thread đó gửi một chuỗi, nhờ vậy thread mới tạo sẽ giao tiếp với thread chính, như minh họa trong Listing 16-7. Việc này giống như thả vịt cao su xuống sông ở thượng nguồn hoặc gửi tin nhắn chat từ thread này sang thread khác.

<Listing number="16-7" file-name="src/main.rs" caption='Moving `tx` to a spawned thread and sending `"hi"`'>

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-07/src/main.rs}}
```

</Listing>

Một lần nữa, chúng ta dùng `thread::spawn` để tạo thread mới, rồi dùng `move` để chuyển `tx` vào closure, nhờ đó thread mới tạo sở hữu `tx`. Thread mới tạo cần sở hữu đầu gửi thì mới có thể gửi thông điệp qua channel.

Đầu gửi có phương thức `send` nhận giá trị mà chúng ta muốn gửi. Phương thức `send` trả về kiểu `Result<T, E>`, vì vậy nếu đầu nhận đã bị drop và không còn nơi nào để gửi giá trị, thao tác gửi sẽ trả về lỗi. Trong ví dụ này, chúng ta gọi `unwrap` để panic nếu xảy ra lỗi. Nhưng trong ứng dụng thực tế, chúng ta sẽ xử lý lỗi đúng cách: quay lại Chương 9 để ôn lại các cách xử lý lỗi phù hợp.

Trong Listing 16-8, chúng ta sẽ lấy giá trị từ đầu nhận trong thread chính. Việc này giống như vớt vịt cao su lên khỏi mặt nước ở cuối dòng sông hoặc nhận một tin nhắn chat.

<Listing number="16-8" file-name="src/main.rs" caption='Receiving the value `"hi"` in the main thread and printing it'>

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-08/src/main.rs}}
```

</Listing>

Đầu nhận có hai phương thức hữu ích: `recv` và `try_recv`. Chúng ta dùng `recv`, viết tắt của _receive_ (nhận), phương thức này sẽ chặn quá trình thực thi của thread chính và chờ cho đến khi một giá trị được gửi qua channel. Khi có giá trị được gửi, `recv` sẽ trả về giá trị đó trong một `Result<T, E>`. Khi đầu gửi đóng, `recv` sẽ trả về lỗi để báo hiệu rằng sẽ không còn giá trị nào được gửi đến nữa.

Phương thức `try_recv` không chặn, mà sẽ trả về ngay một `Result<T, E>`: giá trị `Ok` chứa thông điệp nếu có thông điệp, và giá trị `Err` nếu lúc đó không có thông điệp nào. Dùng `try_recv` sẽ hữu ích nếu thread này còn việc khác cần làm trong khi chờ thông điệp: Chúng ta có thể viết một vòng lặp gọi `try_recv` định kỳ, xử lý thông điệp nếu có, còn nếu không thì làm việc khác một lúc rồi kiểm tra lại.

Trong ví dụ này, chúng ta dùng `recv` cho đơn giản; thread chính không có việc gì khác ngoài chờ thông điệp, nên việc chặn thread chính là phù hợp.

Khi chạy code trong Listing 16-8, chúng ta sẽ thấy giá trị được in ra từ thread chính:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
Got: hi
```

Hoàn hảo!

<!-- Old headings. Do not remove or links may break. -->

<a id="channels-and-ownership-transference"></a>

### Chuyển quyền sở hữu qua channel

Các quy tắc về quyền sở hữu đóng vai trò thiết yếu trong việc gửi thông điệp vì chúng giúp bạn viết code đồng thời an toàn. Việc luôn nghĩ đến quyền sở hữu trong các chương trình Rust giúp ngăn ngừa lỗi khi lập trình đồng thời. Hãy thử nghiệm để xem channel và quyền sở hữu phối hợp với nhau như thế nào nhằm ngăn chặn sự cố: Chúng ta sẽ thử dùng một giá trị `val` trong thread mới tạo _sau khi_ đã gửi giá trị đó qua channel. Hãy thử biên dịch code trong Listing 16-9 để xem vì sao cách viết này không được phép.

<Listing number="16-9" file-name="src/main.rs" caption="Attempting to use `val` after we’ve sent it down the channel">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-09/src/main.rs}}
```

</Listing>

Ở đây, chúng ta thử in `val` sau khi đã gửi nó qua channel bằng `tx.send`. Cho phép việc này sẽ là một ý tưởng tồi: Sau khi giá trị được gửi sang thread khác, thread đó có thể sửa đổi hoặc drop giá trị trước khi chúng ta thử dùng lại. Những sửa đổi của thread kia có thể gây lỗi hoặc dẫn đến kết quả ngoài dự kiến do dữ liệu không nhất quán hoặc không còn tồn tại. Tuy nhiên, Rust sẽ báo lỗi nếu chúng ta thử biên dịch code trong Listing 16-9:

```console
{{#include ../listings/ch16-fearless-concurrency/listing-16-09/output.txt}}
```

Lỗi lập trình đồng thời của chúng ta đã gây ra lỗi tại thời điểm biên dịch. Hàm `send` nhận quyền sở hữu tham số của nó, và khi giá trị được move đi, đầu nhận sẽ sở hữu giá trị đó. Điều này ngăn chúng ta vô tình dùng lại giá trị sau khi gửi; hệ thống quyền sở hữu sẽ kiểm tra để bảo đảm mọi thứ đều ổn.

<!-- Old headings. Do not remove or links may break. -->

<a id="sending-multiple-values-and-seeing-the-receiver-waiting"></a>

### Gửi nhiều giá trị

Code trong Listing 16-8 đã biên dịch và chạy, nhưng chưa cho chúng ta thấy rõ hai thread riêng biệt đang giao tiếp với nhau qua channel.

Trong Listing 16-10, chúng ta đã sửa đổi code để chứng minh rằng code trong Listing 16-8 đang chạy đồng thời: Thread mới tạo sẽ gửi nhiều thông điệp và tạm dừng một giây giữa mỗi thông điệp.

<Listing number="16-10" file-name="src/main.rs" caption="Sending multiple messages and pausing between each one">

```rust,noplayground
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-10/src/main.rs}}
```

</Listing>

Lần này, thread mới tạo có một vector chứa các chuỗi mà chúng ta muốn gửi đến thread chính. Chúng ta lặp qua từng chuỗi, gửi từng chuỗi một, rồi tạm dừng giữa mỗi lần gửi bằng cách gọi hàm `thread::sleep` với giá trị `Duration` là một giây.

Trong thread chính, chúng ta không còn gọi tường minh hàm `recv` nữa: Thay vào đó, chúng ta xem `rx` như một iterator. Với mỗi giá trị nhận được, chúng ta in giá trị đó ra. Khi channel đóng, vòng lặp sẽ kết thúc.

Khi chạy code trong Listing 16-10, bạn sẽ thấy kết quả sau, với khoảng dừng một giây giữa mỗi dòng:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
Got: hi
Got: from
Got: the
Got: thread
```

Vì trong vòng lặp `for` ở thread chính không có code nào tạm dừng hoặc trì hoãn, nên chúng ta có thể thấy rằng thread chính đang chờ nhận các giá trị từ thread mới tạo.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-multiple-producers-by-cloning-the-transmitter"></a>

### Tạo nhiều bên gửi

Trước đó, chúng ta đã đề cập rằng `mpsc` là từ viết tắt của _nhiều bên gửi, một bên nhận_. Hãy áp dụng `mpsc` và mở rộng đoạn mã trong Listing 16-10 để tạo nhiều luồng, tất cả đều gửi giá trị đến cùng một bộ nhận. Ta có thể làm như vậy bằng cách clone bộ gửi, như minh họa trong Listing 16-11.

<Listing number="16-11" file-name="src/main.rs" caption="Sending multiple messages from multiple producers">

```rust,noplayground
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-11/src/main.rs:here}}
```

</Listing>

Lần này, trước khi tạo luồng đầu tiên, chúng ta gọi `clone` trên bộ gửi. Thao tác này sẽ tạo cho ta một bộ gửi mới để truyền cho luồng đầu tiên. Ta truyền bộ gửi ban đầu cho luồng thứ hai. Như vậy, ta có hai luồng, mỗi luồng gửi các thông điệp khác nhau đến cùng một bộ nhận.

Khi chạy mã, kết quả của bạn sẽ trông giống như sau:

<!-- Không trích xuất kết quả vì những thay đổi trong kết quả này không đáng kể;
những thay đổi có thể là do các luồng chạy khác nhau chứ không phải do
trình biên dịch thay đổi -->

```text
Got: hi
Got: more
Got: from
Got: messages
Got: for
Got: the
Got: thread
Got: you
```

Tùy vào hệ thống, bạn có thể thấy các giá trị theo thứ tự khác. Chính điều này khiến xử lý đồng thời vừa thú vị vừa khó khăn. Nếu thử nghiệm với `thread::sleep`, gán cho nó nhiều giá trị khác nhau trong các luồng, mỗi lần chạy sẽ có tính bất định cao hơn và tạo ra kết quả khác nhau.

Giờ đây, sau khi đã tìm hiểu cách các channel hoạt động, hãy cùng xem một phương pháp xử lý đồng thời khác.