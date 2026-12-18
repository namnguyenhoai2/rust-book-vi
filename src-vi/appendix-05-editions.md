## Phụ lục E: Các edition

Trong Chương 1, bạn đã thấy `cargo new` thêm một chút metadata về edition vào tệp _Cargo.toml_ của bạn. Phụ lục này sẽ giải thích điều đó có nghĩa là gì!

Ngôn ngữ Rust và trình biên dịch Rust có chu kỳ phát hành sáu tuần, nghĩa là người dùng liên tục nhận được các tính năng mới. Các ngôn ngữ lập trình khác thường phát hành những thay đổi lớn hơn nhưng ít thường xuyên hơn; Rust thì phát hành các bản cập nhật nhỏ hơn với tần suất cao hơn. Theo thời gian, tất cả những thay đổi nhỏ này sẽ cộng dồn lại. Nhưng khi so sánh từng bản phát hành, có thể khó nhìn lại và nói: “Chà, Rust đã thay đổi rất nhiều trong khoảng từ Rust 1.10 đến Rust 1.31!”

Cứ khoảng ba năm một lần, nhóm Rust lại tạo ra một _edition_ mới. Mỗi edition tập hợp các tính năng đã được đưa vào thành một gói rõ ràng, đi kèm với tài liệu và công cụ được cập nhật đầy đủ. Các edition mới được phát hành theo quy trình phát hành sáu tuần thông thường.

Các edition phục vụ những mục đích khác nhau đối với từng nhóm người:

- Với những người đang sử dụng Rust, edition mới tập hợp các thay đổi dần dần thành một gói dễ hiểu.
- Với những người chưa sử dụng Rust, edition mới báo hiệu rằng một số cải tiến lớn đã được đưa vào, có thể khiến họ muốn xem xét Rust một lần nữa.
- Với những người phát triển Rust, edition mới tạo ra một cột mốc chung cho toàn bộ dự án.

Tại thời điểm viết nội dung này, có bốn edition Rust: Rust 2015, Rust 2018, Rust 2021 và Rust 2024. Cuốn sách này sử dụng các quy ước của edition Rust 2024.

Khóa `edition` trong _Cargo.toml_ cho biết trình biên dịch nên sử dụng edition nào cho mã của bạn. Nếu không có khóa này, Rust sẽ dùng `2015` làm giá trị edition vì lý do tương thích ngược.

Mỗi dự án có thể chọn dùng một edition khác với edition 2015 mặc định. Các edition có thể bao gồm những thay đổi không tương thích, chẳng hạn như thêm một từ khóa mới trùng với một identifier trong mã. Tuy nhiên, nếu không chọn áp dụng những thay đổi đó, mã của bạn vẫn tiếp tục biên dịch được ngay cả khi bạn nâng cấp phiên bản trình biên dịch Rust đang sử dụng.

Tất cả các phiên bản trình biên dịch Rust đều hỗ trợ mọi edition đã tồn tại trước khi phiên bản đó được phát hành, và chúng có thể liên kết các crate thuộc mọi edition được hỗ trợ với nhau. Những thay đổi về edition chỉ ảnh hưởng đến cách trình biên dịch phân tích cú pháp mã ban đầu. Vì vậy, nếu bạn dùng Rust 2015 và một dependency của bạn dùng Rust 2018, dự án của bạn vẫn biên dịch được và có thể sử dụng dependency đó. Trường hợp ngược lại, khi dự án của bạn dùng Rust 2018 còn dependency dùng Rust 2015, cũng hoạt động tương tự.

Nói rõ hơn: Hầu hết các tính năng đều có trên tất cả các edition. Các nhà phát triển dùng bất kỳ edition Rust nào cũng sẽ tiếp tục nhận được những cải tiến khi có các bản phát hành ổn định mới. Tuy nhiên, trong một số trường hợp, chủ yếu là khi có từ khóa mới, một số tính năng mới có thể chỉ dùng được trong các edition mới hơn. Bạn cần chuyển sang edition khác nếu muốn tận dụng những tính năng đó.

Để biết thêm chi tiết, hãy xem [_The Rust Edition Guide_][edition-guide]. Đây là một cuốn sách đầy đủ, liệt kê sự khác biệt giữa các edition và giải thích cách tự động nâng cấp mã của bạn lên edition mới bằng `cargo fix`.

[edition-guide]: https://doc.rust-lang.org/stable/edition-guide