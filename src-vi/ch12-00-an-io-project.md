# Một dự án I/O: Xây dựng chương trình dòng lệnh

Chương này sẽ ôn lại nhiều kỹ năng bạn đã học cho đến nay và khám phá thêm một số tính năng của thư viện chuẩn. Chúng ta sẽ xây dựng một công cụ dòng lệnh tương tác với đầu vào/đầu ra từ tệp và dòng lệnh để thực hành một số khái niệm về Rust mà bạn đã nắm được.

Tốc độ, tính an toàn, khả năng tạo ra một tệp nhị phân duy nhất và khả năng hỗ trợ đa nền tảng khiến Rust trở thành ngôn ngữ lý tưởng để tạo công cụ dòng lệnh. Vì vậy, trong dự án này, chúng ta sẽ tạo phiên bản riêng của công cụ tìm kiếm dòng lệnh kinh điển `grep` (tìm kiếm toàn cục bằng biểu thức chính quy và in). Trong trường hợp sử dụng đơn giản nhất, `grep` tìm kiếm một chuỗi được chỉ định trong một tệp được chỉ định. Để làm vậy, `grep` nhận đường dẫn tệp và một chuỗi làm đối số. Sau đó, chương trình đọc tệp, tìm các dòng trong tệp có chứa chuỗi đó và in những dòng này.

Trong quá trình thực hiện, chúng ta sẽ chỉ ra cách để công cụ dòng lệnh sử dụng những tính năng của terminal mà nhiều công cụ dòng lệnh khác cũng dùng. Chúng ta sẽ đọc giá trị của một biến môi trường để người dùng có thể cấu hình cách hoạt động của công cụ. Chúng ta cũng sẽ in thông báo lỗi ra luồng console lỗi chuẩn (`stderr`) thay vì đầu ra chuẩn (`stdout`), để chẳng hạn người dùng có thể chuyển hướng đầu ra thành công vào một tệp mà vẫn nhìn thấy thông báo lỗi trên màn hình.

Andrew Gallant, một thành viên của cộng đồng Rust, đã tạo ra một phiên bản `grep` đầy đủ tính năng và rất nhanh, có tên là `ripgrep`. So với phiên bản đó, phiên bản của chúng ta sẽ khá đơn giản, nhưng chương này sẽ cung cấp cho bạn một số kiến thức nền cần thiết để hiểu một dự án thực tế như `ripgrep`.

Dự án `grep` của chúng ta sẽ kết hợp một số khái niệm bạn đã học:

- Tổ chức mã ([Chương 7][ch7]<!-- ignore -->)
- Sử dụng vector và chuỗi ([Chương 8][ch8]<!-- ignore -->)
- Xử lý lỗi ([Chương 9][ch9]<!-- ignore -->)
- Sử dụng trait và lifetime khi thích hợp ([Chương 10][ch10]<!-- ignore -->)
- Viết kiểm thử ([Chương 11][ch11]<!-- ignore -->)

Chúng ta cũng sẽ giới thiệu ngắn gọn về closure, iterator và trait object; các khái niệm này sẽ được trình bày chi tiết trong [Chương 13][ch13]<!-- ignore --> và [Chương 18][ch18]<!-- ignore -->.

[ch7]: ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
[ch8]: ch08-00-common-collections.html
[ch9]: ch09-00-error-handling.html
[ch10]: ch10-00-generics.html
[ch11]: ch11-00-testing.html
[ch13]: ch13-00-functional-features.html
[ch18]: ch18-00-oop.html