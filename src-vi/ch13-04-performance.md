<!-- Các tiêu đề cũ. Đừng xóa, nếu không các liên kết có thể bị hỏng. -->

<a id="comparing-performance-loops-vs-iterators"></a>

## Hiệu năng của vòng lặp so với iterator

Để xác định nên dùng vòng lặp hay iterator, bạn cần biết cách triển khai nào nhanh hơn: phiên bản hàm `search` dùng vòng lặp `for` tường minh hay phiên bản dùng iterator.

Chúng tôi đã chạy benchmark bằng cách nạp toàn bộ nội dung cuốn _The Adventures of
Sherlock Holmes_ của Sir Arthur Conan Doyle vào một `String` rồi tìm từ _the_ trong nội dung đó. Sau đây là kết quả benchmark giữa phiên bản `search` dùng vòng lặp `for` và phiên bản dùng iterator:

```text
test bench_search_for  ... bench:  19,620,300 ns/iter (+/- 915,700)
test bench_search_iter ... bench:  19,234,900 ns/iter (+/- 657,200)
```

Hai cách triển khai có hiệu năng tương đương! Chúng tôi sẽ không giải thích mã benchmark ở đây vì mục đích không phải chứng minh hai phiên bản tương đương, mà là giúp bạn có cái nhìn tổng quát về hiệu năng của hai cách triển khai này.

Để có benchmark toàn diện hơn, bạn nên thử với nhiều văn bản có kích thước khác nhau làm `contents`, các từ khác nhau và các từ có độ dài khác nhau làm `query`, cùng đủ loại biến thể khác. Ý chính là: dù là một abstraction ở cấp độ cao, iterator vẫn được biên dịch thành mã gần như giống với mã cấp thấp mà bạn tự viết. Iterator là một trong những _abstraction không tốn chi phí (zero-cost abstractions)_ của Rust; nghĩa là việc sử dụng abstraction này không làm tăng chi phí runtime. Điều này tương tự với định nghĩa về zero-overhead mà Bjarne Stroustrup, người thiết kế và triển khai C++ đầu tiên, đưa ra trong bài phát biểu chính tại ETAPS năm 2012, “Foundations of C++”:

> Nhìn chung, các bản triển khai C++ tuân theo nguyên tắc zero-overhead: Bạn không dùng thứ gì thì không phải trả giá cho thứ đó. Hơn nữa: Những gì bạn dùng thì bạn cũng không thể tự viết mã tốt hơn.

Trong nhiều trường hợp, mã Rust dùng iterator được biên dịch thành cùng mã assembly mà bạn sẽ tự viết. Các tối ưu hóa như mở vòng lặp và loại bỏ việc kiểm tra giới hạn khi truy cập mảng đều được áp dụng, giúp mã tạo ra cực kỳ hiệu quả. Giờ đã biết điều này, bạn có thể yên tâm sử dụng iterator và closure! Chúng giúp mã trông có vẻ ở cấp độ cao hơn mà không làm giảm hiệu năng runtime.

## Tóm tắt

Closure và iterator là các tính năng của Rust lấy cảm hứng từ những ý tưởng trong ngôn ngữ lập trình hàm. Chúng giúp Rust diễn đạt rõ ràng các ý tưởng cấp cao mà vẫn đạt hiệu năng cấp thấp. Cách triển khai closure và iterator không ảnh hưởng đến hiệu năng runtime. Đây là một phần trong mục tiêu của Rust: cung cấp các abstraction không tốn chi phí.

Giờ đây, khi đã cải thiện khả năng diễn đạt của dự án I/O, hãy cùng tìm hiểu thêm một số tính năng của `cargo` sẽ giúp chúng ta chia sẻ dự án với mọi người.