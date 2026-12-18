# Viết kiểm thử tự động

Trong bài luận năm 1972 “The Humble Programmer”, Edsger W. Dijkstra nói rằng “kiểm thử chương trình có thể là một cách rất hiệu quả để chứng minh sự hiện diện của lỗi, nhưng hoàn toàn không đủ để chứng minh rằng không có lỗi”. Điều đó không có nghĩa là chúng ta không nên cố gắng kiểm thử nhiều nhất có thể!

_Tính đúng đắn_ của chương trình là mức độ mã của chúng ta thực hiện đúng những gì chúng ta dự định. Rust được thiết kế với sự chú trọng cao đến tính đúng đắn của chương trình, nhưng tính đúng đắn rất phức tạp và không dễ chứng minh. Hệ thống kiểu của Rust đảm nhận phần lớn gánh nặng này, nhưng hệ thống kiểu không thể phát hiện mọi thứ. Vì vậy, Rust hỗ trợ viết các kiểm thử phần mềm tự động.

Giả sử chúng ta viết một hàm `add_two` cộng 2 vào bất kỳ số nào được truyền cho nó. Chữ ký của hàm này nhận một số nguyên làm tham số và trả về một số nguyên. Khi triển khai và biên dịch hàm đó, Rust thực hiện tất cả việc kiểm tra kiểu và kiểm tra mượn (borrow checking) mà bạn đã tìm hiểu cho đến nay để đảm bảo rằng, chẳng hạn, chúng ta không truyền một giá trị `String` hoặc một tham chiếu không hợp lệ cho hàm này. Nhưng Rust _không thể_ kiểm tra xem hàm có thực hiện chính xác điều chúng ta dự định hay không: trả về tham số cộng 2 thay vì, chẳng hạn, tham số cộng 10 hoặc trừ 50! Đó là lúc các kiểm thử phát huy tác dụng.

Chúng ta có thể viết các kiểm thử để xác nhận, chẳng hạn, rằng khi truyền `3` cho hàm `add_two`, giá trị trả về là `5`. Chúng ta có thể chạy các kiểm thử này mỗi khi thay đổi mã để đảm bảo rằng mọi hành vi đúng hiện có vẫn không thay đổi.

Kiểm thử là một kỹ năng phức tạp: Mặc dù không thể đề cập mọi chi tiết về cách viết các kiểm thử tốt trong một chương, chương này sẽ trình bày cơ chế của các tiện ích kiểm thử trong Rust. Chúng ta sẽ tìm hiểu các annotation và macro có sẵn khi viết kiểm thử, hành vi mặc định và các tùy chọn được cung cấp khi chạy kiểm thử, cũng như cách tổ chức kiểm thử thành kiểm thử đơn vị và kiểm thử tích hợp.