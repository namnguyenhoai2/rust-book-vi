## Kết hợp tất cả: Future, Task và Thread

Như đã thấy trong [Chương 16][ch16]<!-- ignore -->, thread là một cách tiếp cận để xử lý tính đồng thời. Trong chương này, chúng ta đã tìm hiểu một cách tiếp cận khác: sử dụng async cùng với future và stream. Nếu bạn đang băn khoăn nên chọn cách nào, câu trả lời là: tùy trường hợp! Và trong nhiều tình huống, lựa chọn không phải là thread _hoặc_ async, mà là thread _và_ async.

Từ nhiều thập kỷ nay, nhiều hệ điều hành đã cung cấp mô hình xử lý đồng thời dựa trên thread, và vì thế nhiều ngôn ngữ lập trình cũng hỗ trợ mô hình này. Tuy nhiên, những mô hình này cũng có các đánh đổi. Trên nhiều hệ điều hành, mỗi thread tiêu tốn khá nhiều bộ nhớ. Thread cũng chỉ là một lựa chọn khi hệ điều hành và phần cứng của bạn hỗ trợ chúng. Không giống máy tính để bàn và thiết bị di động phổ biến, một số hệ thống nhúng hoàn toàn không có hệ điều hành, nên cũng không có thread.

Mô hình async mang đến một tập hợp đánh đổi khác—và cuối cùng là bổ trợ cho mô hình thread. Trong mô hình async, các thao tác đồng thời không cần thread riêng. Thay vào đó, chúng có thể chạy dưới dạng task, như khi chúng ta dùng `trpl::spawn_task` để khởi chạy công việc từ một hàm đồng bộ trong phần về stream. Task tương tự thread, nhưng thay vì được hệ điều hành quản lý, nó được quản lý bởi mã ở cấp thư viện: runtime.

Có lý do khiến API để tạo thread và tạo task rất giống nhau. Thread là ranh giới cho các nhóm thao tác đồng bộ; tính đồng thời có thể diễn ra _giữa_ các thread. Task là ranh giới cho các nhóm thao tác _bất đồng bộ_; tính đồng thời có thể diễn ra cả _giữa_ lẫn _bên trong_ các task, vì một task có thể chuyển đổi giữa các future trong phần thân của nó. Cuối cùng, future là đơn vị đồng thời có mức độ chi tiết nhỏ nhất của Rust, và mỗi future có thể đại diện cho một cây gồm các future khác. Runtime—cụ thể là executor của nó—quản lý task, còn task quản lý future. Xét ở khía cạnh đó, task tương tự các thread nhẹ do runtime quản lý, với những khả năng bổ sung có được nhờ runtime quản lý thay vì hệ điều hành.

Điều này không có nghĩa là task async luôn tốt hơn thread (hoặc ngược lại). Xét ở một số khía cạnh, xử lý đồng thời bằng thread có mô hình lập trình đơn giản hơn xử lý đồng thời bằng `async`. Đây có thể là ưu điểm hoặc nhược điểm. Thread có phần giống kiểu “chạy rồi thôi”; chúng không có cơ chế tương đương với future được tích hợp sẵn, nên cứ chạy cho đến khi hoàn tất mà không bị ngắt, trừ khi chính hệ điều hành ngắt chúng.

Hóa ra thread và task thường phối hợp rất hiệu quả, vì task có thể (ít nhất là trong một số runtime) được chuyển qua lại giữa các thread. Trên thực tế, bên dưới, runtime mà chúng ta đang dùng—bao gồm cả các hàm `spawn_blocking` và `spawn_task`—mặc định chạy đa luồng! Nhiều runtime sử dụng cách tiếp cận gọi là _work stealing_ để tự động chuyển task giữa các thread, dựa trên mức độ sử dụng hiện tại của các thread, nhằm cải thiện hiệu năng tổng thể của hệ thống. Cách tiếp cận này thực sự cần cả thread _và_ task, và do đó cần cả future.

Khi cân nhắc nên dùng phương pháp nào, hãy tham khảo các nguyên tắc chung sau:

- Nếu công việc _có thể song song hóa rất cao_ (tức là bị giới hạn bởi CPU), chẳng hạn như xử lý một lượng lớn dữ liệu mà mỗi phần có thể được xử lý riêng, thread là lựa chọn tốt hơn.
- Nếu công việc _có tính đồng thời rất cao_ (tức là bị giới hạn bởi I/O), chẳng hạn như xử lý thông điệp từ nhiều nguồn khác nhau với tần suất hoặc khoảng thời gian gửi khác nhau, async là lựa chọn tốt hơn.

Nếu cần cả tính song song lẫn tính đồng thời, bạn không phải chọn giữa thread và async. Bạn có thể thoải mái kết hợp chúng, để mỗi phương pháp đảm nhiệm phần việc phù hợp nhất. Ví dụ, Danh sách 17-25 cho thấy một trường hợp kết hợp khá phổ biến trong mã Rust thực tế.

<Listing number="17-25" caption="Sending messages with blocking code in a thread and awaiting the messages in an async block" file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-25/src/main.rs:all}}
```

</Listing>

Chúng ta bắt đầu bằng cách tạo một channel async, sau đó tạo một thread nhận quyền sở hữu đầu gửi của channel bằng từ khóa `move`. Bên trong thread, chúng ta gửi các số từ 1 đến 10, nghỉ một giây giữa mỗi lần gửi. Cuối cùng, chúng ta chạy một future được tạo bằng một khối async truyền cho `trpl::block_on`, giống như trong suốt chương này. Trong future đó, chúng ta chờ nhận các thông điệp, như trong những ví dụ truyền thông điệp khác mà chúng ta đã xem.

Quay lại tình huống mở đầu chương, hãy tưởng tượng chạy một loạt tác vụ mã hóa video bằng một thread chuyên dụng (vì mã hóa video bị giới hạn bởi khả năng tính toán), nhưng dùng channel async để báo cho giao diện người dùng biết các thao tác đó đã hoàn tất. Có vô số ví dụ về kiểu kết hợp này trong các trường hợp sử dụng thực tế.

## Tóm tắt

Đây chưa phải lần cuối bạn gặp chủ đề xử lý đồng thời trong cuốn sách này. Dự án trong [Chương 21][ch21]<!-- ignore --> sẽ áp dụng những khái niệm này vào một tình huống thực tế hơn các ví dụ đơn giản được trình bày ở đây, đồng thời so sánh trực tiếp hơn cách giải quyết vấn đề bằng thread với cách dùng task và future.

Dù chọn cách tiếp cận nào, Rust cũng cung cấp những công cụ cần thiết để bạn viết mã an toàn, nhanh và có tính đồng thời—dù là cho một web server có thông lượng cao hay một hệ điều hành nhúng.

Tiếp theo, chúng ta sẽ bàn về những cách thức theo chuẩn Rust để mô hình hóa vấn đề và xây dựng cấu trúc lời giải khi chương trình Rust ngày càng lớn. Ngoài ra, chúng ta cũng sẽ thảo luận cách các quy ước của Rust liên hệ với những quy ước bạn có thể đã biết từ lập trình hướng đối tượng.

[ch16]: ch16-00-concurrency.html
[combining-futures]: ch17-03-more-futures.html#building-our-own-async-abstractions
[streams]: ch17-04-streams.html#composing-streams
[ch21]: ch21-00-final-project-a-web-server.html