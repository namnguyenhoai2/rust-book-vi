# Dự án cuối: Xây dựng web server đa luồng

Hành trình đã dài, nhưng chúng ta đã đi đến cuối cuốn sách. Trong chương này, chúng ta sẽ cùng nhau xây dựng thêm một dự án để minh họa một số khái niệm đã tìm hiểu trong những chương cuối, đồng thời ôn lại một số bài học trước đó.

Trong dự án cuối cùng, chúng ta sẽ tạo một web server hiển thị “Hello!” và trông như Hình 21-1 trong trình duyệt web.

Sau đây là kế hoạch xây dựng web server:

1. Tìm hiểu đôi chút về TCP và HTTP.
2. Lắng nghe các kết nối TCP trên một socket.
3. Phân tích một số ít HTTP request.
4. Tạo HTTP response phù hợp.
5. Cải thiện thông lượng của server bằng thread pool.

<img alt="Screenshot of a web browser visiting the address 127.0.0.1:8080 displaying a webpage with the text content “Hello! Hi from Rust”" src="img/trpl21-01.png" class="center" style="width: 50%;" />

<span class="caption">Hình 21-1: Dự án chung cuối cùng của chúng ta</span>

Trước khi bắt đầu, chúng ta cần đề cập đến hai điều. Thứ nhất, phương pháp chúng ta sẽ dùng không phải là cách tốt nhất để xây dựng web server bằng Rust. Các thành viên trong cộng đồng đã phát hành nhiều crate sẵn sàng dùng trong môi trường production tại [crates.io](https://crates.io/) với các triển khai web server và thread pool đầy đủ hơn những gì chúng ta sẽ xây dựng. Tuy nhiên, mục đích của chương này là giúp bạn học hỏi, chứ không phải chọn con đường dễ dàng. Vì Rust là một ngôn ngữ lập trình hệ thống, chúng ta có thể chọn mức độ trừu tượng muốn làm việc và đi xuống mức thấp hơn so với mức có thể hoặc thực tế trong những ngôn ngữ khác.

Thứ hai, ở đây chúng ta sẽ không dùng async và await. Tự xây dựng thread pool đã là một thử thách đủ lớn, chưa kể đến việc xây dựng thêm async runtime! Tuy nhiên, chúng ta sẽ lưu ý những vấn đề tương tự trong chương này có thể áp dụng async và await như thế nào. Cuối cùng, như đã đề cập ở Chương 17, nhiều async runtime sử dụng thread pool để quản lý công việc.

Vì vậy, chúng ta sẽ tự viết HTTP server cơ bản và thread pool để bạn có thể tìm hiểu những ý tưởng và kỹ thuật tổng quát đằng sau các crate mà bạn có thể sẽ dùng trong tương lai.