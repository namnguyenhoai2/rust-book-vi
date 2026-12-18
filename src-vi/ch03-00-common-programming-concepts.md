# Các khái niệm lập trình phổ biến

Chương này trình bày những khái niệm xuất hiện trong hầu hết mọi ngôn ngữ lập trình và cách chúng hoạt động trong Rust. Nhiều ngôn ngữ lập trình có những điểm chung cốt lõi. Không khái niệm nào được giới thiệu trong chương này chỉ có ở Rust, nhưng chúng ta sẽ thảo luận về các khái niệm đó trong bối cảnh Rust và giải thích những quy ước khi sử dụng chúng.

Cụ thể, bạn sẽ tìm hiểu về biến, kiểu dữ liệu cơ bản, hàm, chú thích và luồng điều khiển. Những kiến thức nền tảng này sẽ xuất hiện trong mọi chương trình Rust, và học chúng từ sớm sẽ giúp bạn xây dựng nền tảng vững chắc để bắt đầu.

> #### Từ khóa
>
> Ngôn ngữ Rust có một tập hợp _từ khóa_ chỉ dành riêng cho ngôn ngữ, giống như ở các ngôn ngữ khác. Hãy nhớ rằng bạn không thể dùng những từ này làm tên biến hoặc tên hàm. Hầu hết các từ khóa đều có ý nghĩa đặc biệt và bạn sẽ dùng chúng để thực hiện nhiều tác vụ khác nhau trong các chương trình Rust; một số ít hiện chưa gắn với chức năng nào nhưng được dành sẵn cho những chức năng có thể được bổ sung vào Rust trong tương lai. Bạn có thể tìm danh sách từ khóa trong [Phụ lục A][appendix_a]<!-- ignore -->.

[appendix_a]: appendix-01-keywords.md