<!-- Các heading cũ. Đừng xóa, nếu không các liên kết có thể bị hỏng. -->

<a id="yielding"></a>

### Nhường quyền điều khiển cho runtime

Hãy nhớ lại phần [“Chương trình async đầu tiên của chúng ta”][async-program]<!-- ignore -->: tại mỗi điểm await, Rust cho runtime cơ hội tạm dừng task và chuyển sang task khác nếu future đang được await chưa sẵn sàng. Điều ngược lại cũng đúng: Rust _chỉ_ tạm dừng các khối async và trả quyền điều khiển cho runtime tại điểm await. Mọi thứ diễn ra giữa các điểm await đều là đồng bộ.

Điều đó có nghĩa là nếu bạn thực hiện nhiều công việc trong một khối async mà không có điểm await, future đó sẽ ngăn mọi future khác tiếp tục xử lý. Đôi khi bạn có thể nghe người ta gọi hiện tượng này là một future _bỏ đói_ các future khác. Trong một số trường hợp, điều này không quá nghiêm trọng. Tuy nhiên, nếu bạn đang thực hiện một kiểu thiết lập tốn kém hoặc công việc chạy trong thời gian dài, hay nếu bạn có một future sẽ liên tục thực hiện một tác vụ cụ thể vô thời hạn, bạn cần cân nhắc khi nào và ở đâu nên trả quyền điều khiển cho runtime.

Hãy mô phỏng một thao tác chạy lâu để minh họa vấn đề bỏ đói, rồi tìm hiểu cách giải quyết. Listing 17-14 giới thiệu một hàm `slow`.

<Listing number="17-14" caption="Using `thread::sleep` to simulate slow operations" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-14/src/main.rs:slow}}
```

</Listing>

Đoạn mã này dùng `std::thread::sleep` thay vì `trpl::sleep` để lời gọi
`slow` chặn thread hiện tại trong một số mili giây. Ta có thể
dùng `slow` để mô phỏng các thao tác trong thực tế vừa chạy lâu vừa
chặn.

Trong Listing 17-15, ta dùng `slow` để mô phỏng việc thực hiện loại công việc bị giới hạn bởi CPU này trong
một cặp future.

<Listing number="17-15" caption="Calling the `slow` function to simulate slow operations" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-15/src/main.rs:slow-futures}}
```

</Listing>

Mỗi future chỉ trả quyền điều khiển cho runtime _sau khi_ thực hiện một loạt thao tác chậm. Nếu chạy đoạn mã này, bạn sẽ thấy kết quả sau:

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-15/
cargo run
copy just the output
-->

```text
'a' started.
'a' ran for 30ms
'a' ran for 10ms
'a' ran for 20ms
'b' started.
'b' ran for 75ms
'b' ran for 10ms
'b' ran for 15ms
'b' ran for 350ms
'a' finished.
```

Cũng như Listing 17-5, nơi ta dùng `trpl::select` để đua các future lấy dữ liệu từ hai
URL, `select` vẫn hoàn tất ngay khi `a` hoàn tất. Tuy nhiên, không có sự đan xen
giữa các lời gọi đến `slow` trong hai future. Future `a` thực hiện toàn bộ
công việc cho đến khi lời gọi `trpl::sleep` được await, sau đó future `b` thực hiện
toàn bộ công việc cho đến khi lời gọi `trpl::sleep` của chính nó được await, và cuối cùng
future `a` hoàn tất. Để cả hai future có thể tiếp tục xử lý giữa các tác vụ chậm,
ta cần có các điểm await để trả quyền điều khiển cho runtime. Tức là ta cần thứ gì đó có thể await!

Ta đã có thể thấy kiểu bàn giao quyền điều khiển này trong Listing 17-15: nếu
xóa `trpl::sleep` ở cuối future `a`, future đó sẽ hoàn tất
mà future `b` _không chạy chút nào_. Hãy thử dùng hàm `trpl::sleep`
làm điểm khởi đầu để cho phép các thao tác luân phiên tiếp tục xử lý,
như minh họa trong Listing 17-16.

<Listing number="17-16" caption="Using `trpl::sleep` to let operations switch off making progress" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-16/src/main.rs:here}}
```

</Listing>

Ta đã thêm các lời gọi `trpl::sleep` với điểm await nằm giữa mỗi lời gọi đến `slow`.
Giờ đây, công việc của hai future được đan xen:

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-16
cargo run
copy just the output
-->

```text
'a' started.
'a' ran for 30ms
'b' started.
'b' ran for 75ms
'a' ran for 10ms
'b' ran for 10ms
'a' ran for 20ms
'b' ran for 15ms
'a' finished.
```

Future `a` vẫn chạy một lúc trước khi nhường quyền điều khiển cho `b`, vì
nó gọi `slow` trước khi gọi `trpl::sleep`. Nhưng sau đó, hai future
luân phiên nhau mỗi khi một future chạm đến điểm await. Trong trường hợp này, ta
làm điều đó sau mỗi lời gọi đến `slow`, nhưng ta có thể chia nhỏ công việc
theo bất kỳ cách nào phù hợp nhất.

Tuy nhiên, ta không thực sự muốn _ngủ_ ở đây: ta muốn tiếp tục xử lý nhanh nhất có thể. Ta chỉ cần trả quyền điều khiển lại cho runtime. Ta có thể làm điều đó trực tiếp bằng hàm `trpl::yield_now`. Trong Listing 17-17, ta thay
tất cả các lời gọi `trpl::sleep` đó bằng `trpl::yield_now`.

<Listing number="17-17" caption="Using `yield_now` to let operations switch off making progress" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-17/src/main.rs:yields}}
```

</Listing>

Đoạn mã này thể hiện rõ hơn ý định thực sự và có thể chạy nhanh hơn đáng kể
so với khi dùng `sleep`, vì các bộ hẹn giờ như bộ được `sleep` sử dụng thường
có giới hạn về độ phân giải. Chẳng hạn, phiên bản `sleep` mà ta đang dùng
luôn ngủ ít nhất một mili giây, ngay cả khi ta truyền cho nó giá trị
`Duration` là một nano giây. Một lần nữa, máy tính hiện đại _rất nhanh_: chúng có thể xử lý được
rất nhiều việc trong một mili giây!

Điều này có nghĩa là async cũng có thể hữu ích cho các tác vụ bị giới hạn bởi CPU, tùy vào
những việc khác mà chương trình của bạn đang thực hiện, vì nó cung cấp một công cụ hữu ích để
tổ chức mối quan hệ giữa các phần khác nhau của chương trình (đổi lại là chi phí overhead của máy trạng thái async). Đây là một dạng
_đa nhiệm hợp tác_, trong đó mỗi future có thể quyết định khi nào
nhường quyền điều khiển thông qua các điểm await. Vì vậy, mỗi future cũng có
trách nhiệm tránh chặn quá lâu. Trong một số hệ điều hành nhúng dựa trên Rust, đây
là kiểu đa nhiệm _duy nhất_!

Dĩ nhiên, trong mã thực tế, bạn thường sẽ không xen kẽ các lời gọi hàm với điểm await
trên từng dòng. Dù việc nhường quyền điều khiển theo cách này tương đối ít tốn kém, nhưng không phải là miễn phí. Trong nhiều trường hợp, việc cố gắng chia nhỏ một
tác vụ bị giới hạn bởi CPU có thể khiến tác vụ đó chạy chậm hơn đáng kể, vì vậy đôi khi để một thao tác chặn trong chốc lát sẽ tốt hơn cho hiệu năng _tổng thể_. Hãy luôn
đo lường để biết chính xác điểm nghẽn hiệu năng trong mã của bạn. Tuy vậy, điều quan trọng là phải ghi nhớ động lực cơ bản này nếu bạn _đang_ thấy nhiều công việc diễn ra tuần tự trong khi bạn mong đợi chúng chạy đồng thời!

### Tự xây dựng các abstraction async

Ta cũng có thể kết hợp các future để tạo ra những mẫu mới. Chẳng hạn, ta có thể
xây dựng hàm `timeout` bằng các khối xây dựng async sẵn có. Khi
hoàn tất, kết quả sẽ là một khối xây dựng khác mà ta có thể dùng để tạo thêm
các abstraction async.

Listing 17-18 cho thấy cách ta kỳ vọng `timeout` này hoạt động với một future
chạy chậm.

<Listing number="17-18" caption="Using our imagined `timeout` to run a slow operation with a time limit" file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-18/src/main.rs:here}}
```

</Listing>

Hãy triển khai nó! Trước hết, hãy nghĩ về API của `timeout`:

- Bản thân nó cần là một hàm async để ta có thể await hàm này.
- Tham số đầu tiên phải là một future cần chạy. Ta có thể dùng generic để hàm
  hoạt động với mọi future.
- Tham số thứ hai sẽ là thời gian chờ tối đa. Nếu dùng `Duration`,
  ta sẽ dễ dàng truyền giá trị đó cho `trpl::sleep`.
- Hàm nên trả về một `Result`. Nếu future hoàn tất thành công, giá trị
  `Result` sẽ là `Ok` cùng với giá trị mà future tạo ra. Nếu thời gian chờ
  hết trước, giá trị `Result` sẽ là `Err` cùng với khoảng thời gian mà bộ hẹn giờ
  đã chờ.

Listing 17-19 cho thấy khai báo này.

<!-- Đoạn này không được kiểm thử vì cố ý không biên dịch được. -->

<Listing number="17-19" caption="Defining the signature of `timeout`" file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-19/src/main.rs:declaration}}
```

</Listing>

Như vậy, các kiểu dữ liệu đã đáp ứng mục tiêu của ta. Giờ hãy nghĩ về _hành vi_ cần có: ta muốn đua future được truyền vào với khoảng thời gian chờ. Ta có thể dùng
`trpl::sleep` để tạo một future bộ hẹn giờ từ khoảng thời gian đó, rồi dùng `trpl::select`
để chạy bộ hẹn giờ cùng với future mà bên gọi truyền vào.

Trong Listing 17-20, ta triển khai `timeout` bằng cách match kết quả của thao tác await
`trpl::select`.

<Listing number="17-20" caption="Defining `timeout` with `select` and `sleep`" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-20/src/main.rs:implementation}}
```

</Listing>

Phần triển khai của `trpl::select` không công bằng: nó luôn poll các đối số theo
thứ tự được truyền vào (các phần triển khai khác của `select` sẽ
chọn ngẫu nhiên đối số được poll trước). Vì vậy, ta truyền `future_to_try` cho
`select` trước để nó có cơ hội hoàn tất ngay cả khi `max_time` là một
khoảng thời gian rất ngắn. Nếu `future_to_try` hoàn tất trước, `select` sẽ trả về `Left`
kèm đầu ra từ `future_to_try`. Nếu `timer` hoàn tất trước, `select` sẽ
trả về `Right` kèm đầu ra `()` của bộ hẹn giờ.

Nếu `future_to_try` thành công và ta nhận được một `Left(output)`, ta trả về
`Ok(output)`. Nếu bộ hẹn giờ sleep hết thời gian trước và ta nhận được một `Right(())`, ta
bỏ qua `()` bằng `_` và thay vào đó trả về `Err(max_time)`.

Vậy là ta đã tạo được một `timeout` hoạt động được, xây dựng từ hai helper async khác. Nếu
chạy mã, chương trình sẽ in ra trạng thái thất bại sau khi hết thời gian chờ:

```text
Failed after 2 seconds
```

Vì các future có thể kết hợp với nhau, bạn có thể xây dựng những công cụ rất mạnh
bằng các khối xây dựng async nhỏ hơn. Chẳng hạn, bạn có thể dùng cách này
để kết hợp timeout với retry, rồi kết hợp chúng với các thao tác như lời gọi mạng (chẳng hạn
các thao tác trong Listing 17-5).

Trên thực tế, bạn thường sẽ làm việc trực tiếp với `async` và `await`, và
thỉnh thoảng dùng các hàm như `select` cùng các macro như macro `join!`
để kiểm soát cách các future ngoài cùng được thực thi.

Đến đây, ta đã tìm hiểu một số cách làm việc với nhiều future cùng lúc.
Tiếp theo, ta sẽ xem cách làm việc với nhiều future theo một chuỗi xuyên suốt
thời gian bằng _stream_.

[async-program]: ch17-01-futures-and-syntax.html#our-first-async-program