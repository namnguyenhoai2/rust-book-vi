# Dùng Struct để tổ chức dữ liệu có liên quan

_ struct_, hay _structure_, là một kiểu dữ liệu tùy chỉnh cho phép bạn đóng gói
và đặt tên cho nhiều giá trị có liên quan, tạo thành một nhóm có ý nghĩa. Nếu
đã quen với một ngôn ngữ hướng đối tượng, bạn có thể hình dung struct giống như
các thuộc tính dữ liệu của một object. Trong chương này, chúng ta sẽ so sánh
tuple với struct để vận dụng những kiến thức bạn đã biết, đồng thời minh họa
khi nào struct là cách tốt hơn để nhóm dữ liệu.

Chúng ta sẽ minh họa cách định nghĩa và khởi tạo struct. Chúng ta cũng sẽ tìm
hiểu cách định nghĩa các hàm liên kết (associated functions), đặc biệt là loại
hàm liên kết được gọi là _method_, để chỉ định hành vi gắn với một kiểu struct.
Struct và enum (được thảo luận trong Chương 6) là những khối xây dựng để tạo
các kiểu mới trong miền bài toán của chương trình, giúp tận dụng tối đa khả
năng kiểm tra kiểu tại thời điểm biên dịch của Rust.