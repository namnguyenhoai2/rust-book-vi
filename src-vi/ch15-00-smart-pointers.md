# Con trỏ thông minh

Con trỏ là khái niệm chung chỉ một biến chứa địa chỉ trong bộ nhớ. Địa chỉ này tham chiếu đến, hay “trỏ tới”, một dữ liệu khác. Loại con trỏ phổ biến nhất trong Rust là tham chiếu, mà bạn đã tìm hiểu ở Chương 4. Tham chiếu được biểu thị bằng ký hiệu `&` và mượn giá trị mà chúng trỏ tới. Chúng không có khả năng đặc biệt nào ngoài việc tham chiếu đến dữ liệu và không gây thêm chi phí.

Ngược lại, _con trỏ thông minh_ là các cấu trúc dữ liệu hoạt động như con trỏ nhưng còn có thêm siêu dữ liệu và khả năng. Khái niệm con trỏ thông minh không chỉ có trong Rust: Con trỏ thông minh bắt nguồn từ C++ và cũng tồn tại trong các ngôn ngữ khác. Rust có nhiều loại con trỏ thông minh được định nghĩa trong thư viện chuẩn, cung cấp chức năng vượt ngoài những gì tham chiếu có thể làm. Để tìm hiểu khái niệm chung này, chúng ta sẽ xem qua một vài ví dụ khác nhau về con trỏ thông minh, trong đó có một kiểu con trỏ thông minh _đếm tham chiếu_. Con trỏ này cho phép dữ liệu có nhiều chủ sở hữu bằng cách theo dõi số lượng chủ sở hữu và dọn dẹp dữ liệu khi không còn chủ sở hữu nào.

Trong Rust, với khái niệm quyền sở hữu và mượn, tham chiếu và con trỏ thông minh còn khác nhau ở một điểm: Trong khi tham chiếu chỉ mượn dữ liệu thì trong nhiều trường hợp, con trỏ thông minh _sở hữu_ dữ liệu mà chúng trỏ tới.

Con trỏ thông minh thường được triển khai bằng struct. Khác với struct thông thường, con trỏ thông minh triển khai các trait `Deref` và `Drop`. Trait `Deref` cho phép một thực thể của struct con trỏ thông minh hoạt động như một tham chiếu, nhờ đó bạn có thể viết mã để dùng được với cả tham chiếu lẫn con trỏ thông minh. Trait `Drop` cho phép bạn tùy chỉnh đoạn mã chạy khi một thực thể của con trỏ thông minh ra khỏi phạm vi. Trong chương này, chúng ta sẽ tìm hiểu cả hai trait này và minh họa vì sao chúng quan trọng đối với con trỏ thông minh.

Vì mẫu con trỏ thông minh là một mẫu thiết kế tổng quát thường được dùng trong Rust, chương này sẽ không đề cập đến mọi loại con trỏ thông minh hiện có. Nhiều thư viện có con trỏ thông minh riêng, và bạn thậm chí có thể tự viết con trỏ của mình. Chúng ta sẽ tìm hiểu những con trỏ thông minh phổ biến nhất trong thư viện chuẩn:

- `Box<T>`, dùng để cấp phát giá trị trên heap
- `Rc<T>`, một kiểu đếm tham chiếu cho phép có nhiều chủ sở hữu
- `Ref<T>` và `RefMut<T>`, được truy cập thông qua `RefCell<T>`, một kiểu thực thi các quy tắc mượn tại runtime thay vì lúc biên dịch

Ngoài ra, chúng ta sẽ tìm hiểu mẫu _tính khả biến bên trong_ (interior mutability), trong đó một kiểu bất biến cung cấp API để thay đổi giá trị bên trong. Chúng ta cũng sẽ thảo luận về các chu trình tham chiếu: cách chúng có thể gây rò rỉ bộ nhớ và cách ngăn chặn chúng.

Hãy cùng bắt đầu!