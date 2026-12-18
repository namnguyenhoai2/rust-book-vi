# Tính năng nâng cao

Đến đây, bạn đã tìm hiểu những phần được sử dụng phổ biến nhất của ngôn ngữ lập trình Rust. Trước khi thực hiện thêm một dự án nữa ở Chương 21, chúng ta sẽ xem qua một vài khía cạnh của ngôn ngữ mà thỉnh thoảng bạn có thể gặp nhưng không nhất thiết dùng hằng ngày. Bạn có thể dùng chương này làm tài liệu tham khảo khi gặp điều gì chưa biết. Các tính năng được đề cập ở đây rất hữu ích trong những tình huống cụ thể. Dù có thể bạn sẽ không thường xuyên cần đến chúng, chúng tôi muốn đảm bảo rằng bạn nắm được tất cả những tính năng mà Rust cung cấp.

Trong chương này, chúng ta sẽ tìm hiểu:

- Rust không an toàn (Unsafe Rust): Cách bỏ qua một số bảo đảm của Rust và tự chịu trách nhiệm duy trì những bảo đảm đó
- Trait nâng cao: Kiểu liên kết, tham số kiểu mặc định, cú pháp định danh đầy đủ, supertrait và mẫu newtype trong mối liên hệ với trait
- Kiểu nâng cao: Tìm hiểu thêm về mẫu newtype, bí danh kiểu, kiểu never và kiểu có kích thước động
- Hàm và closure nâng cao: Con trỏ hàm và cách trả về closure
- Macro: Các cách định nghĩa mã để tạo ra thêm mã tại thời điểm biên dịch

Rust có vô vàn tính năng, phù hợp với mọi người! Cùng bắt đầu nào!