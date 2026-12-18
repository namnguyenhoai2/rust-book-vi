<!-- Old headings. Do not remove or links may break. -->

<a id="extensible-concurrency-with-the-sync-and-send-traits"></a>
<a id="extensible-concurrency-with-the-send-and-sync-traits"></a>

## Khả năng đồng thời mở rộng với `Send` và `Sync`

Điều thú vị là gần như mọi tính năng về concurrency mà chúng ta đã đề cập đến trong chương này đều thuộc thư viện chuẩn, chứ không phải ngôn ngữ. Các lựa chọn xử lý concurrency của bạn không chỉ giới hạn ở ngôn ngữ hay thư viện chuẩn; bạn có thể tự viết các tính năng concurrency hoặc sử dụng những tính năng do người khác viết.

Tuy nhiên, trong số các khái niệm cốt yếu về concurrency được tích hợp trong ngôn ngữ thay vì thư viện chuẩn có các trait `std::marker` `Send` và `Sync`.

<!-- Old headings. Do not remove or links may break. -->

<a id="allowing-transference-of-ownership-between-threads-with-send"></a>

### Chuyển quyền sở hữu giữa các luồng

Marker trait `Send` cho biết quyền sở hữu các giá trị thuộc kiểu triển khai `Send` có thể được chuyển giữa các luồng. Hầu hết mọi kiểu Rust đều triển khai `Send`, nhưng cũng có một số ngoại lệ, bao gồm `Rc<T>`: Kiểu này không thể triển khai `Send` vì nếu bạn clone một giá trị `Rc<T>` rồi thử chuyển quyền sở hữu bản clone đó sang một luồng khác, cả hai luồng có thể đồng thời cập nhật bộ đếm tham chiếu. Vì lý do này, `Rc<T>` được triển khai để dùng trong các tình huống đơn luồng khi bạn không muốn phải chịu mức giảm hiệu năng để đảm bảo an toàn cho luồng.

Do đó, hệ thống kiểu và các ràng buộc trait của Rust đảm bảo bạn không bao giờ vô tình gửi một giá trị `Rc<T>` qua các luồng một cách không an toàn. Khi thử làm điều này trong Listing 16-14, chúng ta gặp lỗi `` the trait `Send` is not implemented for `Rc<Mutex<i32>>` ``. When we switched to `Arc<T>`, vốn có triển khai `Send`, thì mã đã biên dịch thành công.

Mọi kiểu được cấu thành hoàn toàn từ các kiểu `Send` cũng tự động được đánh dấu là `Send`. Hầu hết các kiểu nguyên thủy đều là `Send`, ngoại trừ con trỏ thô, mà chúng ta sẽ thảo luận trong Chương 20.

<!-- Old headings. Do not remove or links may break. -->

<a id="allowing-access-from-multiple-threads-with-sync"></a>

### Truy cập từ nhiều luồng

Marker trait `Sync` cho biết kiểu triển khai `Sync` có thể được tham chiếu an toàn từ nhiều luồng. Nói cách khác, một kiểu bất kỳ `T` triển khai `Sync` nếu `&T` (một tham chiếu bất biến đến `T`) triển khai `Send`, nghĩa là có thể gửi tham chiếu đó an toàn sang một luồng khác. Tương tự như `Send`, mọi kiểu nguyên thủy đều triển khai `Sync`, và các kiểu được cấu thành hoàn toàn từ những kiểu triển khai `Sync` cũng triển khai `Sync`.

Con trỏ thông minh `Rc<T>` cũng không triển khai `Sync` vì những lý do tương tự như khi nó không triển khai `Send`. Kiểu `RefCell<T>` (mà chúng ta đã đề cập trong Chương 15) và họ các kiểu `Cell<T>` liên quan cũng không triển khai `Sync`. Cách triển khai borrow checking mà `RefCell<T>` thực hiện trong runtime không an toàn cho luồng. Con trỏ thông minh `Mutex<T>` triển khai `Sync` và có thể được dùng để chia sẻ quyền truy cập giữa nhiều luồng, như bạn đã thấy trong [“Truy cập dùng chung vào
`Mutex<T>`”][shared-access]<!-- ignore -->.

### Tự triển khai `Send` và `Sync` là không an toàn

Vì các kiểu được cấu thành hoàn toàn từ những kiểu khác triển khai các trait `Send` và
`Sync` cũng tự động triển khai `Send` và `Sync`, nên chúng ta không cần tự triển khai các trait đó. Là các marker trait, chúng thậm chí không có phương thức nào cần triển khai. Chúng chỉ hữu ích trong việc thực thi các bất biến liên quan đến concurrency.

Việc tự triển khai các trait này đòi hỏi phải viết mã Rust không an toàn. Chúng ta sẽ thảo luận về việc sử dụng mã Rust không an toàn trong Chương 20; hiện tại, điều quan trọng cần biết là việc tạo các kiểu đồng thời mới không được cấu thành từ các thành phần `Send` và `Sync` đòi hỏi phải suy xét cẩn thận để duy trì các đảm bảo an toàn. [“The
Rustonomicon”][nomicon] có thêm thông tin về những đảm bảo này và cách duy trì chúng.

## Tóm tắt

Đây chưa phải lần cuối bạn gặp chủ đề concurrency trong cuốn sách này: Chương tiếp theo tập trung vào lập trình async, còn dự án ở Chương 21 sẽ sử dụng các khái niệm trong chương này trong một tình huống thực tế hơn những ví dụ nhỏ đã thảo luận ở đây.

Như đã đề cập trước đó, vì rất ít khía cạnh trong cách Rust xử lý concurrency thuộc về ngôn ngữ, nên nhiều giải pháp concurrency được triển khai dưới dạng crate. Chúng phát triển nhanh hơn thư viện chuẩn, vì vậy hãy nhớ tìm kiếm trên mạng các crate hiện đại nhất để dùng trong những tình huống đa luồng.

Thư viện chuẩn của Rust cung cấp các channel để truyền thông điệp và các kiểu con trỏ thông minh, chẳng hạn như `Mutex<T>` và `Arc<T>`, vốn an toàn khi sử dụng trong ngữ cảnh đồng thời. Hệ thống kiểu và borrow checker đảm bảo mã sử dụng những giải pháp này sẽ không gặp data race hay tham chiếu không hợp lệ. Khi biên dịch được mã, bạn có thể yên tâm rằng mã sẽ chạy ổn định trên nhiều luồng mà không gặp những lỗi khó lần ra thường thấy ở các ngôn ngữ khác. Lập trình đồng thời không còn là khái niệm đáng sợ nữa: Hãy tự tin tạo các chương trình đồng thời!

[shared-access]: ch16-03-shared-state.html#shared-access-to-mutext
[nomicon]: ../nomicon/index.html