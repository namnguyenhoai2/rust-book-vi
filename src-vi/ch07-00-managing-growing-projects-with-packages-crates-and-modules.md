<!-- Old headings. Do not remove or links may break. -->

<a id="managing-growing-projects-with-packages-crates-and-modules"></a>

# Gói, Crate và Module

Khi viết các chương trình lớn, việc tổ chức mã sẽ ngày càng trở nên quan trọng. Bằng cách nhóm các chức năng có liên quan và tách riêng mã có những đặc điểm khác nhau, bạn sẽ làm rõ nơi tìm thấy mã triển khai một tính năng cụ thể và nơi cần chỉnh sửa để thay đổi cách hoạt động của tính năng đó.

Các chương trình chúng ta đã viết cho đến nay đều nằm trong một module duy nhất trong một tệp duy nhất. Khi dự án phát triển, bạn nên tổ chức mã bằng cách chia mã thành nhiều module, rồi thành nhiều tệp. Một package có thể chứa nhiều binary crate và tùy chọn thêm một library crate. Khi package phát triển, bạn có thể trích các phần thành những crate riêng, trở thành các dependency bên ngoài. Chương này trình bày tất cả những kỹ thuật đó. Với các dự án rất lớn gồm một nhóm package có liên quan với nhau và cùng phát triển, Cargo cung cấp workspace, nội dung này sẽ được trình bày trong [“Cargo Workspaces”][workspaces]<!-- ignore --> ở Chương 14.

Chúng ta cũng sẽ bàn về việc đóng gói các chi tiết triển khai, giúp bạn tái sử dụng mã ở cấp độ cao hơn: Sau khi triển khai một thao tác, mã khác có thể gọi mã của bạn thông qua giao diện công khai mà không cần biết cách triển khai hoạt động ra sao. Cách bạn viết mã xác định những phần nào được công khai để mã khác sử dụng và những phần nào là chi tiết triển khai riêng tư mà bạn giữ quyền thay đổi. Đây là một cách khác để giới hạn lượng chi tiết bạn cần ghi nhớ.

Một khái niệm có liên quan là phạm vi (scope): Ngữ cảnh lồng nhau nơi mã được viết có một tập hợp các tên được xác định là “nằm trong phạm vi”. Khi đọc, viết và biên dịch mã, lập trình viên và trình biên dịch cần biết liệu một tên cụ thể tại một vị trí cụ thể có tham chiếu đến biến, hàm, struct, enum, module, hằng số hay mục khác hay không, và mục đó có ý nghĩa gì. Bạn có thể tạo phạm vi và thay đổi những tên nào nằm trong hoặc nằm ngoài phạm vi. Bạn không thể có hai mục cùng tên trong cùng một phạm vi; có các công cụ giúp xử lý xung đột tên.

Rust có một số tính năng cho phép bạn quản lý cách tổ chức mã, bao gồm những chi tiết nào được công khai, những chi tiết nào là riêng tư và những tên nào nằm trong từng phạm vi trong chương trình. Các tính năng này đôi khi được gọi chung là _hệ thống module_, bao gồm:

* **Package**: Tính năng của Cargo cho phép bạn build, kiểm thử và chia sẻ crate
* **Crate**: Cây module tạo ra một thư viện hoặc tệp thực thi
* **Module và use**: Cho phép bạn kiểm soát cách tổ chức, phạm vi và quyền riêng tư của các đường dẫn
* **Đường dẫn**: Cách gọi tên một mục, chẳng hạn như struct, hàm hoặc module

Trong chương này, chúng ta sẽ trình bày tất cả các tính năng này, thảo luận cách chúng tương tác với nhau và giải thích cách sử dụng chúng để quản lý phạm vi. Đến cuối chương, bạn sẽ hiểu vững chắc về hệ thống module và có thể làm việc với phạm vi một cách thành thạo!

[workspaces]: ch14-03-cargo-workspaces.html