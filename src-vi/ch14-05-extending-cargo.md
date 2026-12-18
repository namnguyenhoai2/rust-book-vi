## Mở rộng Cargo bằng các lệnh tùy chỉnh

Cargo được thiết kế để bạn có thể mở rộng bằng các lệnh con mới mà không cần
chỉnh sửa Cargo. Nếu một tệp nhị phân trong `$PATH` của bạn có tên là `cargo-something`, bạn có thể
chạy nó như một lệnh con của Cargo bằng cách chạy `cargo something`. Các lệnh
tùy chỉnh như vậy cũng được liệt kê khi bạn chạy `cargo --list`. Khả năng
dùng `cargo install` để cài đặt các phần mở rộng rồi chạy chúng giống như
các công cụ Cargo tích hợp sẵn là một lợi ích cực kỳ tiện lợi trong thiết kế của Cargo!

## Tóm tắt

Chia sẻ mã với Cargo và [crates.io](https://crates.io/)<!-- ignore --> là
một phần tạo nên tính hữu ích của hệ sinh thái Rust cho nhiều tác vụ khác nhau. Thư viện
chuẩn của Rust nhỏ gọn và ổn định, nhưng các crate rất dễ chia sẻ, sử dụng và
cải tiến theo một lộ trình khác với ngôn ngữ. Đừng ngần ngại chia sẻ mã hữu ích với bạn trên [crates.io](https://crates.io/)<!-- ignore
-->; rất có thể nó cũng sẽ hữu ích với người khác!