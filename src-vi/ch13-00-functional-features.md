# Các tính năng của ngôn ngữ hàm: Iterator và Closure

Rust được thiết kế dựa trên cảm hứng từ nhiều ngôn ngữ và kỹ thuật hiện có, trong đó một ảnh hưởng đáng kể là _lập trình hàm_ (functional programming).
Lập trình theo phong cách hàm thường bao gồm việc dùng hàm như các giá trị: truyền hàm làm đối số, trả về hàm từ các hàm khác, gán hàm cho biến để thực thi sau, v.v.

Trong chương này, chúng ta sẽ không tranh luận về việc lập trình hàm là gì hay không phải là gì, mà thay vào đó sẽ thảo luận về một số tính năng của Rust tương tự với các tính năng trong nhiều ngôn ngữ thường được xem là theo phong cách hàm.

Cụ thể hơn, chúng ta sẽ tìm hiểu:

- _Closure_ (bao đóng), một cấu trúc tương tự hàm mà bạn có thể lưu trong biến
- _Iterator_ (bộ lặp), một cách xử lý một chuỗi phần tử
- Cách dùng closure và iterator để cải tiến dự án I/O ở Chương 12
- Hiệu năng của closure và iterator (bật mí: chúng nhanh hơn bạn tưởng!)

Chúng ta đã tìm hiểu một số tính năng khác của Rust, chẳng hạn như pattern matching và enum, cũng chịu ảnh hưởng từ phong cách hàm. Vì thành thạo closure và iterator là một phần quan trọng để viết mã Rust nhanh và đúng phong cách, chúng ta sẽ dành trọn chương này để tìm hiểu chúng.