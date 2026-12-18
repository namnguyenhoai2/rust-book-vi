## Tắt máy và dọn dẹp một cách êm ái

Mã trong Listing 21-20 xử lý các yêu cầu bất đồng bộ bằng cách sử dụng thread pool, đúng như dự định. Chúng ta nhận được một số cảnh báo về các trường `workers`, `id` và `thread` mà chúng ta không sử dụng trực tiếp; những cảnh báo này nhắc chúng ta rằng mình chưa dọn dẹp gì cả. Khi dùng phương pháp kém tinh tế hơn là <kbd>ctrl</kbd>-<kbd>C</kbd> để dừng main thread, tất cả các thread khác cũng dừng ngay lập tức, kể cả khi chúng đang xử lý một yêu cầu.

Tiếp theo, chúng ta sẽ triển khai trait `Drop` để gọi `join` trên từng thread trong pool, nhờ đó chúng có thể hoàn tất các yêu cầu đang xử lý trước khi đóng. Sau đó, chúng ta sẽ triển khai một cách để báo cho các thread biết chúng nên ngừng nhận yêu cầu mới và tắt. Để xem mã này hoạt động, chúng ta sẽ chỉnh sửa server để chỉ nhận hai yêu cầu rồi mới tắt thread pool một cách êm ái.

Có một điều cần lưu ý khi thực hiện: Không phần nào trong số này ảnh hưởng đến các phần mã xử lý việc thực thi các closure, vì vậy mọi thứ ở đây cũng sẽ tương tự nếu chúng ta dùng thread pool cho một async runtime.

### Triển khai trait `Drop` cho `ThreadPool`

Hãy bắt đầu bằng cách triển khai `Drop` cho thread pool. Khi pool bị drop, tất cả các thread cần được join để đảm bảo chúng hoàn thành công việc. Listing 21-22 cho thấy nỗ lực đầu tiên để triển khai `Drop`; đoạn mã này vẫn chưa hoạt động hoàn toàn.

<Listing number="21-22" file-name="src/lib.rs" caption="Joining each thread when the thread pool goes out of scope">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch21-web-server/listing-21-22/src/lib.rs:here}}
```

</Listing>

Trước tiên, chúng ta lặp qua từng `workers` của thread pool. Chúng ta dùng `&mut` vì `self` là một tham chiếu có thể thay đổi, đồng thời chúng ta cũng cần có khả năng thay đổi `worker`. Với mỗi `worker`, chúng ta in một thông báo cho biết instance `Worker` cụ thể này đang tắt, rồi gọi `join` trên thread của instance `Worker` đó. Nếu lời gọi `join` thất bại, chúng ta dùng `unwrap` để khiến Rust panic và tắt máy một cách đột ngột.

Đây là lỗi chúng ta nhận được khi biên dịch đoạn mã này:

```console
{{#include ../listings/ch21-web-server/listing-21-22/output.txt}}
```

Lỗi cho biết chúng ta không thể gọi `join` vì chỉ có một mutable borrow của từng `worker`, trong khi `join` nhận quyền sở hữu đối số. Để giải quyết vấn đề này, chúng ta cần chuyển thread ra khỏi instance `Worker` đang sở hữu `thread`, để `join` có thể tiêu thụ thread đó. Một cách là áp dụng cách làm tương tự như trong Listing 18-15. Nếu `Worker` chứa một `Option<thread::JoinHandle<()>>`, chúng ta có thể gọi phương thức `take` trên `Option` để chuyển giá trị ra khỏi biến thể `Some` và thay nó bằng biến thể `None`. Nói cách khác, một `Worker` đang chạy sẽ có biến thể `Some` trong `thread`, và khi muốn dọn dẹp một `Worker`, chúng ta sẽ thay `Some` bằng `None` để `Worker` không còn thread nào để chạy.

Tuy nhiên, việc này _chỉ_ xảy ra khi drop `Worker`. Đổi lại, chúng ta sẽ phải xử lý một `Option<thread::JoinHandle<()>>` ở bất cứ nơi nào truy cập `worker.thread`.
Rust theo phong cách idiomatic sử dụng `Option` khá nhiều, nhưng khi thấy mình phải bọc một giá trị mà bạn biết chắc luôn hiện diện trong `Option` chỉ để xử lý tình huống như thế này, bạn nên tìm các cách tiếp cận khác để mã sạch hơn và ít có khả năng xảy ra lỗi hơn.

Trong trường hợp này, có một lựa chọn tốt hơn: phương thức `Vec::drain`. Phương thức này nhận một tham số range để chỉ định các phần tử cần xóa khỏi vector, rồi trả về một iterator chứa các phần tử đó. Truyền cú pháp range `..` sẽ xóa *mọi* giá trị khỏi vector.

Vì vậy, chúng ta cần cập nhật phần triển khai `ThreadPool` `drop` như sau:

<Listing file-name="src/lib.rs">

```rust
{{#rustdoc_include ../listings/ch21-web-server/no-listing-04-update-drop-definition/src/lib.rs:here}}
```

</Listing>

Việc này khắc phục lỗi biên dịch và không cần thay đổi gì khác trong mã. Lưu ý rằng vì drop có thể được gọi khi đang panic, unwrap cũng có thể panic và gây ra double panic, khiến chương trình gặp sự cố ngay lập tức và dừng mọi hoạt động dọn dẹp đang diễn ra. Điều này chấp nhận được trong một chương trình ví dụ, nhưng không được khuyến nghị trong mã production.

### Báo cho các thread ngừng chờ job

Sau tất cả những thay đổi đã thực hiện, mã của chúng ta biên dịch mà không có cảnh báo nào.
Tuy nhiên, đáng tiếc là mã vẫn chưa hoạt động như mong muốn. Mấu chốt nằm ở logic trong các closure do thread của các instance `Worker` chạy: Hiện tại, chúng ta gọi `join`, nhưng việc đó sẽ không tắt các thread, vì chúng `loop` mãi mãi để tìm job. Nếu thử drop `ThreadPool` với cách triển khai `drop` hiện tại, main thread sẽ bị chặn mãi mãi khi chờ thread đầu tiên hoàn tất.

Để khắc phục vấn đề này, chúng ta cần thay đổi cách triển khai `ThreadPool` `drop`, rồi thay đổi vòng lặp `Worker`.

Trước tiên, chúng ta sẽ thay đổi cách triển khai `ThreadPool` `drop` để drop `sender` một cách tường minh trước khi đợi các thread hoàn tất. Listing 21-23 cho thấy những thay đổi đối với `ThreadPool` để drop `sender` một cách tường minh. Không giống như với thread, ở đây chúng ta _cần_ dùng một `Option` để có thể chuyển `sender` ra khỏi `ThreadPool` bằng `Option::take`.

<Listing number="21-23" file-name="src/lib.rs" caption="Explicitly dropping `sender` before joining the `Worker` threads">

```rust,noplayground,not_desired_behavior
{{#rustdoc_include ../listings/ch21-web-server/listing-21-23/src/lib.rs:here}}
```

</Listing>

Drop `sender` sẽ đóng channel, báo hiệu rằng sẽ không còn thông điệp nào được gửi đi. Khi đó, tất cả các lời gọi `recv` mà các instance `Worker` thực hiện trong vòng lặp vô hạn sẽ trả về lỗi. Trong Listing 21-24, chúng ta thay đổi vòng lặp `Worker` để thoát một cách êm ái trong trường hợp đó. Nhờ vậy, các thread sẽ hoàn tất khi phần triển khai `ThreadPool` `drop` gọi `join` trên chúng.

<Listing number="21-24" file-name="src/lib.rs" caption="Explicitly breaking out of the loop when `recv` returns an error">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-24/src/lib.rs:here}}
```

</Listing>

Để xem mã này hoạt động, hãy chỉnh sửa `main` để chỉ nhận hai yêu cầu rồi mới tắt server một cách êm ái, như minh họa trong Listing 21-25.

<Listing number="21-25" file-name="src/main.rs" caption="Shutting down the server after serving two requests by exiting the loop">

```rust,ignore
{{#rustdoc_include ../listings/ch21-web-server/listing-21-25/src/main.rs:here}}
```

</Listing>

Bạn sẽ không muốn một web server thực tế tắt sau khi chỉ xử lý hai yêu cầu. Đoạn mã này chỉ minh họa rằng việc tắt máy và dọn dẹp một cách êm ái đang hoạt động đúng như dự định.

Phương thức `take` được định nghĩa trong trait `Iterator` và giới hạn số vòng lặp ở tối đa hai phần tử đầu tiên. `ThreadPool` sẽ ra khỏi phạm vi ở cuối `main`, và phần triển khai `drop` sẽ chạy.

Khởi động server bằng `cargo run` rồi gửi ba yêu cầu. Yêu cầu thứ ba sẽ báo lỗi, và trong terminal, bạn sẽ thấy kết quả tương tự như sau:

<!-- manual-regeneration
cd listings/ch21-web-server/listing-21-25
cargo run
curl http://127.0.0.1:7878
curl http://127.0.0.1:7878
curl http://127.0.0.1:7878
third request will error because server will have shut down
copy output below
Can't automate because the output depends on making requests
-->

```console
$ cargo run
   Compiling hello v0.1.0 (file:///projects/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.41s
     Running `target/debug/hello`
Worker 0 got a job; executing.
Shutting down.
Shutting down worker 0
Worker 3 got a job; executing.
Worker 1 disconnected; shutting down.
Worker 2 disconnected; shutting down.
Worker 3 disconnected; shutting down.
Worker 0 disconnected; shutting down.
Shutting down worker 1
Shutting down worker 2
Shutting down worker 3
```

Thứ tự các ID `Worker` và thông báo được in ra có thể khác. Qua các thông báo, chúng ta có thể thấy cách mã này hoạt động: Các instance `Worker` 0 và 3 nhận hai yêu cầu đầu tiên. Server ngừng chấp nhận kết nối sau kết nối thứ hai, và phần triển khai `Drop` trên `ThreadPool` bắt đầu thực thi trước khi `Worker 3` bắt đầu công việc. Drop `sender` ngắt kết nối tất cả các instance `Worker` và báo cho chúng biết cần tắt. Mỗi instance `Worker` in một thông báo khi ngắt kết nối, rồi thread pool gọi `join` để đợi từng thread `Worker` hoàn tất.

Hãy lưu ý một điểm thú vị trong lần chạy cụ thể này: `ThreadPool` đã drop `sender`, và trước khi bất kỳ `Worker` nào nhận được lỗi, chúng ta đã thử join `Worker 0`. `Worker 0` vẫn chưa nhận được lỗi từ `recv`, nên main thread bị chặn trong khi đợi `Worker 0` hoàn tất. Trong lúc đó, `Worker 3` nhận được một job, rồi tất cả các thread đều nhận được lỗi. Khi `Worker 0` hoàn tất, main thread đợi các instance `Worker` còn lại hoàn tất. Lúc đó, tất cả chúng đã thoát khỏi vòng lặp và dừng lại.

Chúc mừng! Chúng ta đã hoàn thành dự án; giờ đây chúng ta có một web server cơ bản sử dụng thread pool để xử lý các yêu cầu bất đồng bộ. Chúng ta có thể tắt server một cách êm ái, đồng thời dọn dẹp tất cả các thread trong pool.

Sau đây là toàn bộ mã để tham khảo:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch21-web-server/no-listing-07-final-code/src/main.rs}}
```

</Listing>

<Listing file-name="src/lib.rs">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/no-listing-07-final-code/src/lib.rs}}
```

</Listing>

Chúng ta có thể làm nhiều hơn nữa! Nếu muốn tiếp tục cải tiến dự án này, dưới đây là một số ý tưởng:

- Bổ sung thêm tài liệu cho `ThreadPool` và các phương thức công khai của nó.
- Bổ sung các bài kiểm thử chức năng của thư viện.
- Thay đổi các lệnh gọi đến `unwrap` để xử lý lỗi một cách vững chắc hơn.
- Dùng `ThreadPool` để thực hiện một tác vụ khác ngoài việc phục vụ các yêu cầu web.
- Tìm một crate thread pool trên [crates.io](https://crates.io/) rồi dùng crate đó để triển khai một
  web server tương tự. Sau đó, so sánh API và độ vững chắc của nó với thread pool mà chúng ta đã triển khai.

## Tóm tắt

Làm tốt lắm! Bạn đã đi đến cuối cuốn sách! Chúng tôi muốn cảm ơn bạn đã
cùng tham gia chuyến hành trình khám phá Rust này. Giờ đây, bạn đã sẵn sàng
triển khai các dự án Rust của riêng mình và hỗ trợ các dự án của người khác. Hãy nhớ rằng
có một cộng đồng Rustacean thân thiện luôn sẵn lòng giúp đỡ bạn vượt qua mọi thử thách
trên hành trình khám phá Rust.