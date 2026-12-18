# Mẫu và đối sánh

Mẫu là cú pháp đặc biệt trong Rust dùng để đối sánh với cấu trúc của các kiểu dữ liệu, dù phức tạp hay đơn giản. Kết hợp mẫu với các biểu thức `match` và những cấu trúc khác giúp bạn kiểm soát luồng điều khiển của chương trình tốt hơn. Một mẫu gồm một số thành phần sau:

- Giá trị literal
- Mảng, enum, struct hoặc tuple được phân rã
- Biến
- Ký tự đại diện
- Placeholder

Một số mẫu ví dụ gồm `x`, `(a, 3)` và `Some(Color::Red)`. Trong những ngữ cảnh cho phép sử dụng mẫu, các thành phần này mô tả hình dạng của dữ liệu. Sau đó, chương trình của chúng ta đối sánh các giá trị với mẫu để xác định xem dữ liệu có đúng hình dạng cần thiết để tiếp tục chạy một phần mã cụ thể hay không.

Để sử dụng một mẫu, chúng ta so sánh mẫu đó với một giá trị. Nếu mẫu khớp với giá trị, chúng ta sử dụng các phần của giá trị trong mã. Hãy nhớ lại các biểu thức `match` trong Chương 6 có sử dụng mẫu, chẳng hạn như ví dụ về máy phân loại tiền xu. Nếu giá trị phù hợp với hình dạng của mẫu, chúng ta có thể sử dụng các phần được đặt tên. Nếu không, mã gắn với mẫu đó sẽ không chạy.

Chương này là tài liệu tham khảo về mọi khía cạnh liên quan đến mẫu. Chúng ta sẽ tìm hiểu những nơi có thể sử dụng mẫu, sự khác biệt giữa mẫu có thể bác bỏ và mẫu không thể bác bỏ, cùng các loại cú pháp mẫu khác nhau mà bạn có thể gặp. Đến cuối chương, bạn sẽ biết cách dùng mẫu để diễn đạt nhiều khái niệm một cách rõ ràng.