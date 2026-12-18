# Các collection phổ biến

Thư viện chuẩn của Rust bao gồm một số cấu trúc dữ liệu rất hữu ích, được gọi là _collection_. Hầu hết các kiểu dữ liệu khác biểu diễn một giá trị cụ thể, nhưng collection có thể chứa nhiều giá trị. Không giống như các kiểu array và tuple dựng sẵn, dữ liệu mà các collection này trỏ đến được lưu trên heap. Điều đó có nghĩa là không cần biết lượng dữ liệu tại thời điểm biên dịch, và lượng dữ liệu có thể tăng hoặc giảm khi chương trình chạy. Mỗi loại collection có những khả năng và chi phí khác nhau, và lựa chọn loại phù hợp với tình huống hiện tại là một kỹ năng bạn sẽ phát triển theo thời gian. Trong chương này, chúng ta sẽ tìm hiểu ba collection được sử dụng rất thường xuyên trong các chương trình Rust:

- Một _vector_ cho phép bạn lưu trữ một số lượng giá trị thay đổi được cạnh nhau.
- Một _string_ là một collection các ký tự. Trước đó, chúng ta đã nhắc đến kiểu `String`, nhưng trong chương này, chúng ta sẽ tìm hiểu sâu về kiểu này.
- Một _hash map_ cho phép bạn liên kết một giá trị với một khóa cụ thể. Đây là một cách triển khai cụ thể của cấu trúc dữ liệu tổng quát hơn có tên là _map_.

Để tìm hiểu về các loại collection khác do thư viện chuẩn cung cấp, hãy xem [tài liệu][collections].

Chúng ta sẽ tìm hiểu cách tạo và cập nhật vector, string và hash map, cũng như những điểm đặc biệt của từng loại.

[collections]: ../std/collections/index.html