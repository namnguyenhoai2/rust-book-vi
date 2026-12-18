# Giới thiệu

> Lưu ý: Ấn bản này của cuốn sách giống với [The Rust Programming
> Language][nsprust] được phát hành dưới dạng sách in và ebook bởi [No Starch
> Press][nsp].

[nsprust]: https://nostarch.com/rust-programming-language-3rd-edition
[nsp]: https://nostarch.com/

Chào mừng bạn đến với _The Rust Programming Language_, cuốn sách nhập môn về Rust.
Ngôn ngữ lập trình Rust giúp bạn viết phần mềm nhanh hơn và đáng tin cậy hơn.
Trong thiết kế ngôn ngữ lập trình, khả năng sử dụng thuận tiện ở cấp cao và khả
năng kiểm soát ở cấp thấp thường mâu thuẫn với nhau; Rust thách thức sự mâu thuẫn
đó. Bằng cách cân bằng năng lực kỹ thuật mạnh mẽ với trải nghiệm tuyệt vời cho
nhà phát triển, Rust cho phép bạn kiểm soát các chi tiết cấp thấp (chẳng hạn
như mức sử dụng bộ nhớ) mà không phải chịu tất cả những phiền toái vốn thường
đi kèm với việc kiểm soát như vậy.

## Rust phù hợp với ai

Rust phù hợp với nhiều người vì nhiều lý do khác nhau. Hãy cùng xem qua một vài
nhóm quan trọng nhất.

### Nhóm nhà phát triển

Rust đang chứng tỏ là một công cụ hữu ích cho việc cộng tác giữa các nhóm nhà
phát triển lớn có mức độ hiểu biết khác nhau về lập trình hệ thống. Code cấp
thấp dễ mắc nhiều lỗi tinh vi mà trong hầu hết các ngôn ngữ khác, chỉ có thể
phát hiện thông qua kiểm thử kỹ lưỡng và review code cẩn thận bởi các nhà phát
triển giàu kinh nghiệm. Trong Rust, compiler đóng vai trò như người gác cổng,
từ chối biên dịch code có những lỗi khó phát hiện này, bao gồm cả lỗi đồng thời.
Khi phối hợp với compiler, nhóm có thể dành thời gian tập trung vào logic của
chương trình thay vì truy tìm lỗi.

Rust cũng mang đến những công cụ phát triển hiện đại cho lĩnh vực lập trình hệ
thống:

- Cargo, công cụ quản lý dependency và build được tích hợp sẵn, giúp việc thêm,
  biên dịch và quản lý dependency trở nên dễ dàng và nhất quán trong hệ sinh thái Rust.
- Công cụ định dạng `rustfmt` đảm bảo phong cách viết code nhất quán giữa các
  nhà phát triển.
- Rust Language Server hỗ trợ tích hợp với môi trường phát triển tích hợp (IDE)
  để tự động hoàn thành code và hiển thị thông báo lỗi ngay trong code.

Bằng cách sử dụng những công cụ này cùng các công cụ khác trong hệ sinh thái
Rust, nhà phát triển có thể làm việc hiệu quả khi viết code ở cấp hệ thống.

### Sinh viên

Rust dành cho sinh viên và những người muốn tìm hiểu về các khái niệm hệ thống.
Nhiều người đã học về các chủ đề như phát triển hệ điều hành bằng Rust. Cộng
đồng rất thân thiện và sẵn lòng trả lời câu hỏi của sinh viên. Thông qua những
nỗ lực như cuốn sách này, các nhóm Rust mong muốn giúp nhiều người tiếp cận các
khái niệm hệ thống dễ dàng hơn, đặc biệt là những người mới học lập trình.

### Doanh nghiệp

Hàng trăm doanh nghiệp lớn nhỏ sử dụng Rust trong môi trường production cho
nhiều tác vụ khác nhau, bao gồm công cụ dòng lệnh, dịch vụ web, công cụ DevOps,
thiết bị nhúng, phân tích và chuyển mã âm thanh, video, tiền mã hóa,
tin sinh học, công cụ tìm kiếm, ứng dụng Internet of Things, machine learning,
và thậm chí cả những thành phần lớn của trình duyệt web Firefox.

### Nhà phát triển mã nguồn mở

Rust dành cho những người muốn xây dựng ngôn ngữ lập trình Rust, cộng đồng,
công cụ dành cho nhà phát triển và thư viện. Chúng tôi rất mong bạn đóng góp
cho ngôn ngữ Rust.

### Những người coi trọng tốc độ và tính ổn định

Rust dành cho những người mong muốn một ngôn ngữ vừa nhanh vừa ổn định. Nói về
tốc độ, chúng tôi muốn đề cập cả tốc độ chạy của code Rust lẫn tốc độ Rust giúp
bạn viết chương trình. Các bước kiểm tra của Rust compiler đảm bảo tính ổn định
khi bổ sung tính năng và refactor code. Điều này khác với code cũ khó sửa trong
các ngôn ngữ không có những bước kiểm tra đó, vốn thường khiến nhà phát triển
ngại chỉnh sửa. Bằng cách hướng tới các abstraction không tốn chi phí—những
tính năng cấp cao được biên dịch thành code cấp thấp nhanh như code viết thủ
công—Rust nỗ lực để code an toàn cũng là code nhanh.

Ngôn ngữ Rust cũng mong muốn hỗ trợ nhiều người dùng khác; những nhóm được nhắc
đến ở đây chỉ là một số bên liên quan lớn nhất. Nhìn chung, tham vọng lớn nhất
của Rust là loại bỏ những sự đánh đổi mà lập trình viên đã chấp nhận suốt nhiều
thập kỷ, bằng cách mang lại cả tính an toàn _và_ năng suất, tốc độ _và_ sự tiện
dụng. Hãy thử Rust và xem liệu những lựa chọn của ngôn ngữ này có phù hợp với bạn
hay không.

## Cuốn sách này dành cho ai

Cuốn sách này giả định rằng bạn đã viết code bằng một ngôn ngữ lập trình khác,
nhưng không giả định bạn đã dùng ngôn ngữ nào. Chúng tôi cố gắng trình bày nội
dung sao cho dễ tiếp cận với người có nhiều nền tảng lập trình khác nhau. Chúng
tôi không dành nhiều thời gian để nói về lập trình _là gì_ hay cách tư duy về
lập trình. Nếu bạn hoàn toàn chưa từng lập trình, tốt hơn hết bạn nên đọc một
cuốn sách chuyên giới thiệu về lập trình.

## Cách sử dụng cuốn sách này

Nhìn chung, cuốn sách giả định rằng bạn đọc theo thứ tự từ đầu đến cuối. Các
chương sau xây dựng dựa trên những khái niệm trong các chương trước, và các
chương trước có thể không đi sâu vào chi tiết của một chủ đề nào đó, nhưng sẽ
quay lại chủ đề ấy trong một chương sau.

Cuốn sách có hai dạng chương: chương trình bày khái niệm và chương thực hành dự
án. Trong các chương trình bày khái niệm, bạn sẽ tìm hiểu một khía cạnh của
Rust. Trong các chương thực hành dự án, chúng ta sẽ cùng xây dựng những chương
trình nhỏ, áp dụng những gì bạn đã học. Chương 2, Chương 12 và Chương 21 là các
chương thực hành dự án; những chương còn lại trình bày khái niệm.

**Chương 1** giải thích cách cài đặt Rust, cách viết chương trình “Hello, world!”
và cách sử dụng Cargo, trình quản lý package và công cụ build của Rust. **Chương
2** là phần giới thiệu thực hành về cách viết chương trình bằng Rust, trong đó
bạn sẽ xây dựng một trò chơi đoán số. Ở đây, chúng ta đề cập đến các khái niệm ở
mức tổng quan; các chương sau sẽ cung cấp thêm chi tiết. Nếu muốn bắt tay vào
thực hành ngay, Chương 2 chính là nơi dành cho bạn. Nếu bạn là người học đặc
biệt tỉ mỉ và muốn nắm mọi chi tiết trước khi chuyển sang phần tiếp theo, bạn có
thể bỏ qua Chương 2 và chuyển thẳng đến **Chương 3**, chương trình bày các tính
năng của Rust tương tự những tính năng trong các ngôn ngữ lập trình khác; sau
đó, bạn có thể quay lại Chương 2 khi muốn thực hiện một dự án áp dụng những chi
tiết đã học.

Trong **Chương 4**, bạn sẽ tìm hiểu về hệ thống ownership (quyền sở hữu) của
Rust. **Chương 5** trình bày về struct và method. **Chương 6** đề cập đến enum,
các biểu thức `match`, và các cấu trúc điều khiển luồng `if let` và
`let...else`. Bạn sẽ sử dụng struct và enum để tạo các kiểu tùy chỉnh.

Trong **Chương 7**, bạn sẽ tìm hiểu về hệ thống module của Rust và các quy tắc
riêng tư dùng để tổ chức code cũng như giao diện lập trình ứng dụng (API) công
khai của code. **Chương 8** trình bày một số cấu trúc dữ liệu collection phổ
biến mà thư viện chuẩn cung cấp: vector, string và hash map. **Chương 9** khám
phá triết lý và các kỹ thuật xử lý lỗi của Rust.

**Chương 10** đi sâu vào generics, trait và lifetime, những tính năng cho phép
bạn định nghĩa code áp dụng được cho nhiều kiểu dữ liệu. **Chương 11** tập trung
vào kiểm thử; ngay cả khi có các đảm bảo an toàn của Rust, kiểm thử vẫn cần
thiết để đảm bảo logic chương trình chính xác. Trong **Chương 12**, chúng ta sẽ
tự xây dựng một phần chức năng của công cụ dòng lệnh `grep`, dùng để tìm
văn bản trong các tệp. Để làm việc này, chúng ta sẽ sử dụng nhiều khái niệm đã
bàn trong các chương trước.

**Chương 13** khám phá closure và iterator: những tính năng của Rust bắt nguồn
từ các ngôn ngữ lập trình hàm. Trong **Chương 14**, chúng ta sẽ xem xét Cargo
kỹ hơn và bàn về các phương pháp tốt nhất để chia sẻ thư viện của bạn với người
khác. **Chương 15** trình bày các smart pointer do thư viện chuẩn cung cấp và
các trait giúp chúng hoạt động.

Trong **Chương 16**, chúng ta sẽ tìm hiểu các mô hình lập trình đồng thời khác
nhau và nói về cách Rust giúp bạn lập trình đa luồng một cách an tâm. Trong
**Chương 17**, chúng ta sẽ tiếp nối nội dung đó bằng cách khám phá cú pháp async
và await của Rust, cùng với task, future và stream, cũng như mô hình đồng thời
nhẹ mà chúng hỗ trợ.

**Chương 18** xem xét cách các thành ngữ trong Rust so sánh với những nguyên
tắc lập trình hướng đối tượng mà bạn có thể đã biết. **Chương 19** là tài liệu
tham khảo về pattern và pattern matching, những cách thể hiện ý tưởng mạnh mẽ
được sử dụng xuyên suốt các chương trình Rust. **Chương 20** tập hợp nhiều chủ
đề nâng cao đáng chú ý, bao gồm Rust không an toàn, macro và những nội dung khác
về lifetime, trait, kiểu dữ liệu, hàm và closure.

Trong **Chương 21**, chúng ta sẽ hoàn thành một dự án xây dựng web server đa
luồng cấp thấp!

Cuối cùng, một số phụ lục cung cấp thông tin hữu ích về ngôn ngữ theo định dạng
giống tài liệu tham khảo hơn. **Phụ lục A** trình bày các từ khóa của Rust,
**Phụ lục B** trình bày các toán tử và ký hiệu của Rust, **Phụ lục C** trình
bày các trait có thể derive do thư viện chuẩn cung cấp, **Phụ lục D** giới
thiệu một số công cụ phát triển hữu ích, và **Phụ lục E** giải thích các edition
của Rust. Trong **Phụ lục F**, bạn có thể tìm thấy các bản dịch của cuốn sách,
còn trong **Phụ lục G**, chúng ta sẽ tìm hiểu Rust được tạo ra như thế nào và
Rust nightly là gì.

Không có cách đọc cuốn sách này nào là sai: Nếu muốn đọc trước, cứ tự nhiên!
Nếu cảm thấy bối rối, có thể bạn sẽ cần quay lại các chương trước. Nhưng hãy
đọc theo cách phù hợp với bạn.

<span id="ferris"></span>

Một phần quan trọng trong quá trình học Rust là học cách đọc thông báo lỗi mà
compiler hiển thị: chúng sẽ hướng dẫn bạn tạo ra code hoạt động. Vì vậy, chúng
tôi sẽ đưa ra nhiều ví dụ không biên dịch được, kèm theo thông báo lỗi mà
compiler sẽ hiển thị trong từng tình huống. Hãy lưu ý rằng nếu bạn nhập và chạy
một ví dụ bất kỳ, có thể nó sẽ không biên dịch được! Hãy đọc phần văn bản xung
quanh để biết ví dụ bạn định chạy có được chủ ý tạo ra để báo lỗi hay không.
Trong hầu hết trường hợp, chúng tôi sẽ hướng dẫn bạn đến phiên bản đúng của
đoạn code không biên dịch được. Ferris cũng sẽ giúp bạn phân biệt code không
được tạo ra để chạy thành công:

| Ferris                                                                                                           | Ý nghĩa                                          |
| ---------------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| <img src="img/ferris/does_not_compile.svg" class="ferris-explain" alt="Ferris with a question mark"/>            | Đoạn mã này không biên dịch được!                      |
| <img src="img/ferris/panics.svg" class="ferris-explain" alt="Ferris throwing up their hands"/>                   | Đoạn mã này gây panic!                                |
| <img src="img/ferris/not_desired_behavior.svg" class="ferris-explain" alt="Ferris with one claw up, shrugging"/> | Đoạn mã này không tạo ra hành vi mong muốn. |

Trong hầu hết các trường hợp, chúng tôi sẽ hướng dẫn bạn đến phiên bản đúng của mọi đoạn mã
không biên dịch được.

## Mã nguồn

Bạn có thể tìm thấy các tệp nguồn dùng để tạo nên cuốn sách này trên
[GitHub][book].

[book]: https://github.com/rust-lang/book/tree/main/src