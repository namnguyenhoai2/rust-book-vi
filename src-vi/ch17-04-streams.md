<!-- Old headings. Do not remove or links may break. -->

<a id="streams"></a>

## Stream: Future theo trình tự

Hãy nhớ lại cách chúng ta đã dùng receiver cho async channel ở phần trước
của chương này, trong mục [“Truyền thông điệp”][17-02-messages]<!-- ignore -->. Phương thức
`recv` async tạo ra một chuỗi phần tử theo thời gian. Đây là một ví dụ về một
mẫu tổng quát hơn nhiều, được gọi là _stream_ (luồng dữ liệu). Nhiều khái niệm có thể được
biểu diễn tự nhiên dưới dạng stream: các phần tử lần lượt sẵn sàng trong hàng đợi, những
khối dữ liệu được đọc dần từ hệ thống tệp khi toàn bộ tập dữ liệu quá lớn so với bộ nhớ
máy tính, hoặc dữ liệu đến qua mạng theo thời gian. Vì stream là future, chúng ta có thể
dùng chúng với bất kỳ loại future nào khác và kết hợp chúng theo những cách thú vị. Ví dụ,
chúng ta có thể gom các sự kiện thành từng đợt để tránh kích hoạt quá nhiều network call,
đặt thời gian chờ cho chuỗi thao tác chạy lâu, hoặc giới hạn tần suất sự kiện giao diện
người dùng để tránh thực hiện những công việc không cần thiết.

Chúng ta đã gặp một chuỗi phần tử ở Chương 13, khi tìm hiểu trait Iterator trong mục
[“Trait Iterator và phương thức `next`”][iterator-trait]<!--
ignore -->, nhưng giữa iterator và async channel receiver có hai điểm khác biệt. Điểm
khác biệt đầu tiên là thời gian: iterator là đồng bộ, còn channel receiver là bất đồng bộ.
Điểm khác biệt thứ hai là API. Khi làm việc trực tiếp với `Iterator`, chúng ta gọi
phương thức đồng bộ `next` của nó. Còn với stream `trpl::Receiver` cụ thể, chúng ta gọi
phương thức bất đồng bộ `recv` thay thế. Ngoài ra, các API này có cảm giác rất
giống nhau, và sự tương đồng đó không phải ngẫu nhiên. Stream giống như một dạng lặp bất
đồng bộ. Tuy nhiên, trong khi `trpl::Receiver` chỉ chờ nhận thông điệp, API stream đa dụng
có phạm vi rộng hơn nhiều: nó cung cấp phần tử kế tiếp như `Iterator`, nhưng theo cách
bất đồng bộ.

Sự tương đồng giữa iterator và stream trong Rust có nghĩa là chúng ta thực sự có thể
tạo stream từ bất kỳ iterator nào. Cũng như với iterator, chúng ta có thể làm việc với
stream bằng cách gọi phương thức `next` của nó rồi chờ kết quả, như trong Liệt kê
17-21, đoạn mã này hiện chưa biên dịch được.

<Listing number="17-21" caption="Creating a stream from an iterator and printing its values" file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-21/src/main.rs:stream}}
```

</Listing>

Chúng ta bắt đầu với một mảng số, chuyển nó thành iterator rồi gọi `map` để nhân đôi
tất cả giá trị. Sau đó, chúng ta chuyển iterator thành stream bằng hàm
`trpl::stream_from_iter`. Tiếp theo, chúng ta lặp qua các phần tử trong stream khi chúng đến bằng
vòng lặp `while let`.

Đáng tiếc là khi thử chạy đoạn mã, nó không biên dịch được mà thay vào đó báo rằng
không có phương thức `next`:

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-21
cargo build
copy only the error output
-->

```text
error[E0599]: no method named `next` found for struct `tokio_stream::iter::Iter` in the current scope
  --> src/main.rs:10:40
   |
10 |         while let Some(value) = stream.next().await {
   |                                        ^^^^
   |
   = help: items from traits can only be used if the trait is in scope
help: the following traits which provide `next` are implemented but not in scope; perhaps you want to import one of them
   |
1  + use crate::trpl::StreamExt;
   |
1  + use futures_util::stream::stream::StreamExt;
   |
1  + use std::iter::Iterator;
   |
1  + use std::str::pattern::Searcher;
   |
help: there is a method `try_next` with a similar name
   |
10 |         while let Some(value) = stream.try_next().await {
   |                                        ~~~~~~~~
```

Như kết quả này giải thích, lỗi biên dịch xảy ra vì chúng ta cần đưa trait phù hợp vào
phạm vi để có thể dùng phương thức `next`. Dựa trên những gì đã thảo luận đến
đây, bạn có thể hợp lý mà nghĩ rằng trait đó là `Stream`, nhưng thực ra nó là
`StreamExt`. Viết tắt của _extension_, `Ext` là một mẫu phổ biến trong cộng đồng
Rust, dùng để mở rộng một trait bằng một trait khác.

Trait `Stream` định nghĩa một giao diện cấp thấp, về cơ bản kết hợp các trait
`Iterator` và `Future`. `StreamExt` cung cấp một tập hợp API cấp cao hơn dựa trên
`Stream`, bao gồm phương thức `next` cùng các phương thức tiện ích khác tương tự
những phương thức mà trait `Iterator` cung cấp. `Stream` và
`StreamExt` hiện chưa thuộc thư viện chuẩn của Rust, nhưng hầu hết crate trong hệ sinh thái
đều dùng các định nghĩa tương tự.

Cách khắc phục lỗi biên dịch là thêm câu lệnh `use` cho
`trpl::StreamExt`, như trong Liệt kê 17-22.

<Listing number="17-22" caption="Successfully using an iterator as the basis for a stream" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-22/src/main.rs:all}}
```

</Listing>

Khi ghép tất cả các phần lại, đoạn mã này hoạt động đúng như mong muốn! Hơn nữa, giờ
đây khi đã đưa `StreamExt` vào phạm vi, chúng ta có thể dùng tất cả các phương thức tiện
ích của nó, giống như với iterator.

[17-02-messages]: ch17-02-concurrency-with-async.html#message-passing
[iterator-trait]: ch13-02-iterators.html#the-iterator-trait-and-the-next-method