<!-- Old headings. Do not remove or links may break. -->

<a id="concurrency-with-async"></a>

## Áp dụng tính đồng thời với async

Trong phần này, chúng ta sẽ áp dụng async cho một số thách thức về tính đồng thời tương tự như những gì đã giải quyết bằng thread trong Chương 16. Vì chúng ta đã trao đổi về nhiều ý tưởng cốt lõi ở đó, nên trong phần này, ta sẽ tập trung vào những điểm khác nhau giữa thread và future.

Trong nhiều trường hợp, các API dùng để xử lý tính đồng thời bằng async rất giống với các API dùng cho thread. Trong những trường hợp khác, chúng lại khá khác biệt. Ngay cả khi các API giữa thread và async _trông_ giống nhau, hành vi của chúng thường khác nhau—và hiệu năng của chúng gần như luôn có đặc điểm khác biệt.

<!-- Old headings. Do not remove or links may break. -->

<a id="counting"></a>

### Tạo một task mới bằng `spawn_task`

Thao tác đầu tiên chúng ta thực hiện trong phần [“Tạo một thread mới bằng
`spawn`”][thread-spawn]<!-- ignore --> ở Chương 16 là đếm tăng dần trên
hai thread riêng biệt. Hãy làm tương tự bằng async. Crate `trpl` cung cấp
một hàm `spawn_task` trông rất giống API `thread::spawn`, cùng với
hàm `sleep` là phiên bản async của API `thread::sleep`. Chúng ta có thể
kết hợp hai hàm này để triển khai ví dụ đếm, như trình bày trong Listing 17-6.

<Listing number="17-6" caption="Creating a new task to print one thing while the main task prints something else" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-06/src/main.rs:all}}
```

</Listing>

Để bắt đầu, chúng ta thiết lập hàm `main` bằng `trpl::block_on` để
hàm cấp cao nhất có thể là async.

> Lưu ý: Từ đây trở đi trong chương, mọi ví dụ đều có cùng đoạn mã bao bọc
> này với `trpl::block_on` trong `main`, vì vậy chúng ta thường sẽ lược bỏ nó,
> giống như khi dùng `main`. Hãy nhớ thêm đoạn mã này vào code của bạn!

Sau đó, chúng ta viết hai vòng lặp bên trong khối đó, mỗi vòng chứa một lời gọi
`trpl::sleep`, chờ nửa giây (500 mili giây) trước khi gửi thông điệp tiếp theo.
Chúng ta đặt một vòng lặp trong phần thân của `trpl::spawn_task` và vòng còn lại trong một
vòng lặp `for` cấp cao nhất. Chúng ta cũng thêm một `await` sau các lời gọi
`sleep`.

Code này hoạt động tương tự như cách triển khai dựa trên thread—bao gồm cả việc
bạn có thể thấy các thông điệp xuất hiện theo thứ tự khác nhau trong terminal
của mình khi chạy chương trình:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
hi number 1 from the second task!
hi number 1 from the first task!
hi number 2 from the first task!
hi number 2 from the second task!
hi number 3 from the first task!
hi number 3 from the second task!
hi number 4 from the first task!
hi number 4 from the second task!
hi number 5 from the first task!
```

Phiên bản này dừng ngay khi vòng lặp `for` trong phần thân của khối async
chính kết thúc, vì task được tạo bởi `spawn_task` sẽ bị dừng khi hàm
`main` kết thúc. Nếu muốn task chạy đến khi hoàn tất, bạn cần dùng join handle
để chờ task đầu tiên hoàn thành. Với thread, chúng ta đã dùng phương thức
`join` để “chặn” cho đến khi thread chạy xong. Trong Listing 17-7, chúng ta có thể
dùng `await` để làm tương tự, vì bản thân task handle là một future. Kiểu
`Output` của nó là `Result`, nên chúng ta cũng gọi unwrap sau khi await nó.

<Listing number="17-7" caption="Using `await` with a join handle to run a task to completion" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-07/src/main.rs:handle}}
```

</Listing>

Phiên bản cập nhật này chạy cho đến khi _cả hai_ vòng lặp kết thúc:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
hi number 1 from the second task!
hi number 1 from the first task!
hi number 2 from the first task!
hi number 2 from the second task!
hi number 3 from the first task!
hi number 3 from the second task!
hi number 4 from the first task!
hi number 4 from the second task!
hi number 5 from the first task!
hi number 6 from the first task!
hi number 7 from the first task!
hi number 8 from the first task!
hi number 9 from the first task!
```

Cho đến đây, có vẻ async và thread cho kết quả tương tự, chỉ khác cú pháp:
dùng `await` thay vì gọi `join` trên join handle,
và await các lời gọi `sleep`.

Khác biệt lớn hơn là chúng ta không cần tạo thêm một thread của hệ điều hành
để làm việc này. Thực tế, ở đây chúng ta thậm chí không cần tạo task. Vì các
khối async được biên dịch thành future ẩn danh, chúng ta có thể đặt từng vòng
lặp vào một khối async và để runtime chạy cả hai đến khi hoàn tất bằng hàm
`trpl::join`.

Trong phần [“Chờ tất cả thread hoàn tất”][join-handles]<!-- ignore -->
ở Chương 16, chúng ta đã trình bày cách dùng phương thức `join` trên kiểu
`JoinHandle` được trả về khi gọi `std::thread::spawn`. Hàm `trpl::join`
có cách hoạt động tương tự, nhưng dành cho future. Khi truyền vào hai future,
hàm này tạo ra một future mới duy nhất có đầu ra là một tuple chứa đầu ra của
từng future bạn đã truyền vào sau khi _cả hai_ hoàn tất. Vì vậy, trong Listing
17-8, chúng ta dùng `trpl::join` để chờ cả `fut1` và `fut2` hoàn tất.
Chúng ta _không_ await `fut1` và `fut2`, mà await future mới do `trpl::join`
tạo ra. Chúng ta bỏ qua đầu ra vì đó chỉ là một tuple chứa hai giá trị unit.

<Listing number="17-8" caption="Using `trpl::join` to await two anonymous futures" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-08/src/main.rs:join}}
```

</Listing>

Khi chạy chương trình, chúng ta thấy cả hai future đều chạy đến khi hoàn tất:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
hi number 1 from the first task!
hi number 1 from the second task!
hi number 2 from the first task!
hi number 2 from the second task!
hi number 3 from the first task!
hi number 3 from the second task!
hi number 4 from the first task!
hi number 4 from the second task!
hi number 5 from the first task!
hi number 6 from the first task!
hi number 7 from the first task!
hi number 8 from the first task!
hi number 9 from the first task!
```

Giờ đây, bạn sẽ thấy cùng một thứ tự mỗi lần chạy, khác hẳn những gì chúng ta
thấy với thread và với `trpl::spawn_task` trong Listing 17-7. Đó là vì hàm
`trpl::join` có tính _công bằng_, nghĩa là hàm kiểm tra từng future với tần suất
như nhau, luân phiên giữa chúng và không bao giờ để một future chạy trước nếu
future còn lại đã sẵn sàng. Với thread, hệ điều hành quyết định sẽ kiểm tra
thread nào và cho phép thread đó chạy trong bao lâu. Với Rust async, runtime
quyết định sẽ kiểm tra task nào. (Trên thực tế, chi tiết phức tạp hơn vì một
async runtime có thể sử dụng thread của hệ điều hành bên dưới để quản lý tính
đồng thời, nên việc bảo đảm tính công bằng có thể đòi hỏi runtime làm nhiều
việc hơn—nhưng vẫn khả thi!) Runtime không bắt buộc phải bảo đảm tính công
bằng cho bất kỳ thao tác cụ thể nào, và thường cung cấp các API khác nhau để
bạn chọn có muốn tính công bằng hay không.

Hãy thử một vài biến thể sau khi await các future và xem kết quả:

- Bỏ khối async khỏi một hoặc cả hai vòng lặp.
- Await từng khối async ngay sau khi định nghĩa.
- Chỉ bọc vòng lặp đầu tiên trong khối async, rồi await future được tạo ra sau
  phần thân của vòng lặp thứ hai.

Để thử thách thêm, hãy xem bạn có thể đoán đầu ra trong từng trường hợp _trước_
khi chạy code hay không!

<!-- Old headings. Do not remove or links may break. -->

<a id="message-passing"></a>
<a id="counting-up-on-two-tasks-using-message-passing"></a>

### Gửi dữ liệu giữa hai task bằng cơ chế truyền thông điệp

Việc chia sẻ dữ liệu giữa các future cũng sẽ khá quen thuộc: chúng ta sẽ lại
dùng cơ chế truyền thông điệp, nhưng lần này dùng các kiểu và hàm phiên bản
async. Chúng ta sẽ đi theo hướng hơi khác so với phần [“Truyền dữ liệu giữa các
thread bằng cơ chế truyền thông điệp”][message-passing-threads]<!-- ignore --> ở
Chương 16, để minh họa một số khác biệt cốt lõi giữa tính đồng thời dựa trên
thread và dựa trên future. Trong Listing 17-9, chúng ta sẽ bắt đầu chỉ với một
khối async—_không_ tạo task riêng như khi tạo một thread riêng.

<Listing number="17-9" caption="Creating an async channel and assigning the two halves to `tx` and `rx`" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-09/src/main.rs:channel}}
```

</Listing>

Ở đây, chúng ta dùng `trpl::channel`, phiên bản async của API channel nhiều producer,
một consumer mà chúng ta đã dùng với thread trong Chương 16. Phiên bản async
của API này chỉ khác đôi chút so với phiên bản dựa trên thread: nó dùng một
receiver có thể thay đổi thay vì bất biến `rx`, và phương thức `recv` của nó
tạo ra một future mà chúng ta cần await, thay vì trả về giá trị trực tiếp.
Giờ đây, chúng ta có thể gửi thông điệp từ sender đến receiver. Lưu ý rằng
chúng ta không cần tạo thread hay thậm chí task riêng; chỉ cần await lời gọi
`rx.recv`.

Phương thức đồng bộ `Receiver::recv` trong `std::mpsc::channel` sẽ chặn cho đến khi
nhận được thông điệp. Phương thức `trpl::Receiver::recv` thì không, vì nó là
async. Thay vì chặn, phương thức này trả quyền điều khiển lại cho runtime cho
đến khi nhận được thông điệp hoặc phía gửi của channel đóng lại. Ngược lại,
chúng ta không await lời gọi `send` vì nó không chặn. Lời gọi này không cần
chặn vì channel mà chúng ta gửi dữ liệu vào là không giới hạn dung lượng.

> Lưu ý: Vì toàn bộ code async này chạy trong một khối async bên trong lời gọi
> `trpl::block_on`, mọi thứ bên trong khối đều có thể tránh việc chặn. Tuy nhiên, code
> _bên ngoài_ khối sẽ bị chặn cho đến khi hàm `block_on` trả về. Đó chính là
> mục đích của hàm `trpl::block_on`: hàm này cho phép bạn _chọn_ vị trí chặn một
> tập hợp code async, qua đó xác định nơi chuyển đổi giữa code đồng bộ và
> async.

Hãy lưu ý hai điều về ví dụ này. Thứ nhất, thông điệp sẽ đến ngay lập tức.
Thứ hai, mặc dù chúng ta dùng future ở đây, nhưng chưa có tính đồng thời.
Mọi thứ trong listing đều diễn ra tuần tự, giống như khi không dùng future.

Hãy xử lý vấn đề đầu tiên bằng cách gửi một loạt thông điệp và tạm dừng giữa
các lần gửi, như trình bày trong Listing 17-10.

<!-- We cannot test this one because it never stops! -->

<Listing number="17-10" caption="Sending and receiving multiple messages over the async channel and sleeping with an `await` between each message" file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch17-async-await/listing-17-10/src/main.rs:many-messages}}
```

</Listing>

Ngoài việc gửi thông điệp, chúng ta cần nhận chúng. Trong trường hợp này, vì
biết sẽ có bao nhiêu thông điệp được gửi đến, chúng ta có thể thực hiện thủ
công bằng cách gọi `rx.recv().await` bốn lần. Tuy nhiên, trong thực tế, chúng ta
thường sẽ chờ một số lượng thông điệp _chưa biết trước_, nên cần tiếp tục chờ
cho đến khi xác định không còn thông điệp nào nữa.

Trong Listing 16-10, chúng ta đã dùng vòng lặp `for` để xử lý tất cả các mục nhận được từ một channel đồng bộ. Tuy nhiên, Rust hiện chưa có cách dùng vòng lặp `for` với một chuỗi mục được tạo bất đồng bộ, nên chúng ta cần dùng một kiểu vòng lặp mới: vòng lặp điều kiện `while let`. Đây là phiên bản vòng lặp của cấu trúc `if let` mà chúng ta đã tìm hiểu trong mục [“Luồng điều khiển ngắn gọn với `if
let` and `let...else`”][if-let]<!-- ignore --> ở Chương 6. Vòng lặp sẽ tiếp tục chạy miễn là mẫu mà nó chỉ định vẫn khớp với giá trị.

Lệnh gọi `rx.recv` tạo ra một future mà chúng ta sẽ await. Runtime sẽ tạm dừng future cho đến khi nó sẵn sàng. Khi có thông điệp đến, future sẽ phân giải thành `Some(message)` mỗi lần có một thông điệp đến. Khi channel đóng, bất kể đã có thông điệp nào đến hay chưa, future sẽ phân giải thành `None` để báo rằng không còn giá trị nào nữa và do đó chúng ta nên ngừng polling—that is, ngừng await.

Vòng lặp `while let` kết hợp tất cả những điều này. Nếu kết quả của lệnh gọi `rx.recv().await` là `Some(message)`, chúng ta có thể truy cập thông điệp và dùng nó trong thân vòng lặp, giống như khi dùng `if let`. Nếu kết quả là `None`, vòng lặp sẽ kết thúc. Mỗi lần vòng lặp chạy xong, chương trình lại đến điểm await, nên runtime lại tạm dừng nó cho đến khi có thông điệp khác đến.

Giờ đây, mã đã gửi và nhận thành công tất cả các thông điệp. Tuy nhiên, vẫn còn một vài vấn đề. Trước hết, các thông điệp không đến cách nhau nửa giây. Chúng đến cùng lúc, 2 giây (2.000 mili giây) sau khi chương trình bắt đầu. Ngoài ra, chương trình này cũng không bao giờ thoát! Thay vào đó, nó chờ mãi để nhận thông điệp mới. Bạn sẽ cần tắt chương trình bằng <kbd>ctrl</kbd>-<kbd>C</kbd>.

#### Mã trong một khối Async được thực thi tuần tự

Trước tiên, hãy tìm hiểu lý do các thông điệp đến cùng lúc sau toàn bộ khoảng thời gian chờ, thay vì đến cách nhau một khoảng thời gian. Trong một khối async nhất định, thứ tự xuất hiện của các từ khóa `await` trong mã cũng chính là thứ tự chúng được thực thi khi chương trình chạy.

Trong Listing 17-10 chỉ có một khối async, nên mọi thứ bên trong đều chạy tuần tự. Vẫn chưa có tính đồng thời. Tất cả các lệnh gọi `tx.send` đều diễn ra, xen kẽ với tất cả các lệnh gọi `trpl::sleep` và các điểm await tương ứng. Chỉ sau đó vòng lặp `while let` mới có thể đi qua các điểm `await` trên những lệnh gọi `recv`.

Để có được hành vi mong muốn, tức là khoảng chờ diễn ra giữa mỗi thông điệp, chúng ta cần đặt các thao tác `tx` và `rx` vào các khối async riêng, như trong Listing 17-11. Khi đó, runtime có thể thực thi từng khối riêng biệt bằng `trpl::join`, giống như trong Listing 17-8. Một lần nữa, chúng ta await kết quả của lệnh gọi `trpl::join`, chứ không phải từng future riêng lẻ. Nếu await từng future riêng lẻ theo thứ tự, chúng ta sẽ lại quay về luồng thực thi tuần tự—chính xác là điều chúng ta _không_ muốn.

<!-- We cannot test this one because it never stops! -->

<Listing number="17-11" caption="Separating `send` and `recv` into their own `async` blocks and awaiting the futures for those blocks" file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch17-async-await/listing-17-11/src/main.rs:futures}}
```

</Listing>

Với mã đã cập nhật trong Listing 17-11, các thông điệp được in ra cách nhau 500 mili giây, thay vì dồn dập sau 2 giây.

#### Chuyển quyền sở hữu vào một khối Async

Tuy nhiên, chương trình vẫn không bao giờ thoát, do cách vòng lặp `while let` tương tác với `trpl::join`:

- Future được trả về từ `trpl::join` chỉ hoàn tất khi _cả hai_ future được truyền cho nó đều hoàn tất.
- Future `tx_fut` hoàn tất khi nó kết thúc thời gian chờ sau khi gửi thông điệp cuối cùng trong `vals`.
- Future `rx_fut` sẽ không hoàn tất cho đến khi vòng lặp `while let` kết thúc.
- Vòng lặp `while let` sẽ không kết thúc cho đến khi await `rx.recv` trả về `None`.
- Await `rx.recv` chỉ trả về `None` khi đầu bên kia của channel đóng.
- Channel chỉ đóng nếu chúng ta gọi `rx.close` hoặc khi phía gửi, `tx`, bị drop.
- Chúng ta không gọi `rx.close` ở đâu cả, và `tx` sẽ không bị drop cho đến khi khối async ngoài cùng được truyền cho `trpl::block_on` kết thúc.
- Khối này không thể kết thúc vì nó đang bị chặn chờ `trpl::join` hoàn tất, đưa chúng ta quay lại đầu danh sách này.

Hiện tại, khối async gửi thông điệp chỉ _mượn_ `tx` vì việc gửi thông điệp không đòi hỏi quyền sở hữu, nhưng nếu có thể _chuyển_ `tx` vào khối async đó, nó sẽ bị drop khi khối kết thúc. Trong mục [“Thu thập tham chiếu hay chuyển quyền sở hữu”][capture-or-move]<!-- ignore -->
ở Chương 13, bạn đã học cách dùng từ khóa `move` với closure; và như đã thảo luận trong mục [“Dùng closure `move` với thread”][move-threads]<!-- ignore --> ở Chương 16, khi làm việc với thread, chúng ta thường cần chuyển dữ liệu vào closure. Các nguyên tắc cơ bản tương tự cũng áp dụng cho khối async, nên từ khóa `move` hoạt động với khối async giống như với closure.

Trong Listing 17-12, chúng ta đổi khối dùng để gửi thông điệp từ `async` thành `async move`.

<Listing number="17-12" caption="A revision of the code from Listing 17-11 that correctly shuts down when complete" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-12/src/main.rs:with-move}}
```

</Listing>

Khi chạy phiên bản mã _này_, chương trình sẽ tắt một cách ổn thỏa sau khi thông điệp cuối cùng được gửi và nhận. Tiếp theo, hãy xem cần thay đổi gì để gửi dữ liệu từ nhiều hơn một future.

#### Kết hợp nhiều future bằng macro `join!`

Channel async này cũng là channel có nhiều bên gửi, nên chúng ta có thể gọi `clone` trên `tx` nếu muốn gửi thông điệp từ nhiều future, như trong Listing 17-13.

<Listing number="17-13" caption="Using multiple producers with async blocks" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-13/src/main.rs:here}}
```

</Listing>

Trước tiên, chúng ta clone `tx`, tạo `tx1` bên ngoài khối async đầu tiên. Chúng ta chuyển `tx1` vào khối đó giống như đã làm trước đây với `tx`. Sau đó, chúng ta chuyển `tx` ban đầu vào một khối async _mới_, nơi chúng ta gửi thêm thông điệp với khoảng chờ lâu hơn một chút. Khối async mới này được đặt sau khối async nhận thông điệp, nhưng đặt trước nó cũng được. Điều quan trọng là thứ tự await các future, chứ không phải thứ tự tạo ra chúng.

Cả hai khối async gửi thông điệp đều cần là khối `async move` để cả `tx` và `tx1` đều bị drop khi các khối đó kết thúc. Nếu không, chúng ta sẽ lại rơi vào vòng lặp vô hạn như ban đầu.

Cuối cùng, chúng ta chuyển từ `trpl::join` sang `trpl::join!` để xử lý future bổ sung: macro `join!` await một số lượng future tùy ý khi chúng ta biết số lượng đó vào thời điểm biên dịch. Cuối chương này, chúng ta sẽ thảo luận về cách await một tập hợp có số lượng future chưa biết.

Giờ đây, chúng ta thấy tất cả thông điệp từ cả hai future gửi. Vì các future gửi có khoảng chờ hơi khác nhau sau mỗi lần gửi, các thông điệp cũng được nhận ở những khoảng thời gian khác nhau:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
received 'hi'
received 'more'
received 'from'
received 'the'
received 'messages'
received 'future'
received 'for'
received 'you'
```

Chúng ta đã tìm hiểu cách dùng truyền thông điệp để gửi dữ liệu giữa các future, cách mã trong khối async chạy tuần tự, cách chuyển quyền sở hữu vào khối async và cách kết hợp nhiều future. Tiếp theo, hãy tìm hiểu cách thức và lý do thông báo cho runtime rằng nó có thể chuyển sang task khác.

[thread-spawn]: ch16-01-threads.html#creating-a-new-thread-with-spawn
[join-handles]: ch16-01-threads.html#waiting-for-all-threads-to-finish
[message-passing-threads]: ch16-02-message-passing.html
[if-let]: ch06-03-if-let.html
[capture-or-move]: ch13-01-closures.html#capturing-references-or-moving-ownership
[move-threads]: ch16-01-threads.html#using-move-closures-with-threads