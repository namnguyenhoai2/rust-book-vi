## Gọi `panic!` hay không gọi `panic!`

Vậy làm thế nào để quyết định khi nào nên gọi `panic!` và khi nào nên trả về
`Result`? Khi code panic, bạn không thể khôi phục. Bạn có thể gọi `panic!`
trong bất kỳ tình huống lỗi nào, bất kể có thể khôi phục hay không, nhưng
như vậy là bạn quyết định thay cho code gọi hàm rằng tình huống đó không thể khôi phục. Khi chọn trả về giá trị `Result`, bạn trao cho
code gọi hàm nhiều lựa chọn. Code gọi hàm có thể chọn thử khôi phục theo
cách phù hợp với tình huống của mình, hoặc quyết định rằng giá trị `Err`
trong trường hợp này không thể khôi phục, nên có thể gọi `panic!` để biến
lỗi có thể khôi phục của bạn thành lỗi không thể khôi phục. Vì vậy, trả về `Result` là lựa chọn mặc định phù hợp khi bạn định nghĩa một hàm có thể thất bại.

Trong những tình huống như ví dụ, code nguyên mẫu và bài kiểm thử, viết code panic thay vì trả về `Result` sẽ phù hợp hơn. Hãy cùng tìm hiểu lý do, rồi thảo luận những tình huống mà compiler không thể biết rằng việc thất bại là bất khả thi, nhưng bạn với tư cách con người thì có thể biết. Cuối chương, chúng ta sẽ tổng kết một số hướng dẫn chung để quyết định có nên panic trong code thư viện hay không.

### Ví dụ, code nguyên mẫu và bài kiểm thử

Khi viết một ví dụ để minh họa một khái niệm, việc thêm cả code xử lý lỗi vững chắc có thể khiến ví dụ kém rõ ràng hơn. Trong các ví dụ, người đọc hiểu rằng lời gọi một phương thức như `unwrap`, vốn có thể panic, chỉ là chỗ thay thế cho cách bạn muốn ứng dụng xử lý lỗi; cách xử lý đó có thể khác nhau tùy vào phần còn lại của code đang làm gì.

Tương tự, các phương thức `unwrap` và `expect` rất hữu ích khi bạn đang tạo nguyên mẫu và chưa sẵn sàng quyết định cách xử lý lỗi. Chúng đánh dấu rõ trong code những chỗ bạn cần xem lại khi sẵn sàng làm cho chương trình vững chắc hơn.

Nếu một lời gọi phương thức thất bại trong bài kiểm thử, bạn sẽ muốn toàn bộ bài kiểm thử thất bại, ngay cả khi chức năng đó không phải là thứ đang được kiểm thử. Vì `panic!` là cách đánh dấu một bài kiểm thử thất bại, nên gọi `unwrap` hoặc `expect` chính là điều nên làm.

<!-- Các tiêu đề cũ. Đừng xóa vì liên kết có thể bị hỏng. -->

<a id="cases-in-which-you-have-more-information-than-the-compiler"></a>

### Khi bạn biết nhiều hơn compiler

Gọi `expect` cũng phù hợp khi có một logic khác đảm bảo rằng `Result` sẽ có giá trị `Ok`, nhưng compiler không hiểu được logic đó. Bạn vẫn có giá trị `Result` cần xử lý: Thao tác bạn đang gọi vẫn có thể thất bại nói chung, dù trong tình huống cụ thể của bạn, điều đó là bất khả thi về mặt logic. Nếu tự kiểm tra code và có thể đảm bảo rằng sẽ không bao giờ có biến thể `Err`, bạn hoàn toàn có thể gọi `expect` và ghi rõ trong phần thông báo đối số lý do bạn cho rằng sẽ không bao giờ có biến thể `Err`. Đây là một ví dụ:

```rust
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-08-unwrap-that-cant-fail/src/main.rs:here}}
```

Chúng ta tạo một thực thể `IpAddr` bằng cách phân tích cú pháp một chuỗi được mã hóa cứng. Ta có thể thấy rằng `127.0.0.1` là một địa chỉ IP hợp lệ, nên dùng `expect` ở đây là chấp nhận được. Tuy nhiên, việc chuỗi được mã hóa cứng và hợp lệ không làm thay đổi kiểu trả về của phương thức `parse`: Ta vẫn nhận được giá trị `Result`, và compiler vẫn buộc ta phải xử lý `Result` như thể biến thể `Err` có thể xảy ra, vì compiler không đủ thông minh để nhận ra rằng chuỗi này luôn là địa chỉ IP hợp lệ. Nếu chuỗi địa chỉ IP do người dùng cung cấp thay vì được mã hóa cứng trong chương trình, và vì thế _có_ khả năng gây lỗi, chắc chắn ta sẽ muốn xử lý `Result` theo cách vững chắc hơn. Việc nêu rõ giả định rằng địa chỉ IP này được mã hóa cứng sẽ nhắc ta thay `expect` bằng code xử lý lỗi tốt hơn nếu sau này cần lấy địa chỉ IP từ một nguồn khác.

### Hướng dẫn xử lý lỗi

Bạn nên để code panic khi có khả năng code rơi vào trạng thái không tốt. Trong ngữ cảnh này, _trạng thái không tốt_ là khi một giả định, cam kết, hợp đồng hoặc bất biến nào đó bị phá vỡ, chẳng hạn như khi code của bạn nhận được giá trị không hợp lệ, mâu thuẫn hoặc bị thiếu—đồng thời có thêm một hoặc nhiều điều sau:

- Trạng thái không tốt là điều bất ngờ, chứ không phải điều có thể thỉnh thoảng xảy ra, chẳng hạn như người dùng nhập dữ liệu sai định dạng.
- Code sau thời điểm này cần dựa vào giả định rằng trạng thái đó không xảy ra, thay vì kiểm tra vấn đề ở từng bước.
- Không có cách tốt để biểu diễn thông tin này bằng các kiểu bạn dùng. Chúng ta sẽ tìm hiểu một ví dụ về ý này trong mục [“Biểu diễn trạng thái và hành vi dưới dạng kiểu”][encoding]<!-- ignore --> ở Chương 18.

Nếu ai đó gọi code của bạn và truyền vào những giá trị vô lý, tốt nhất là trả về lỗi nếu có thể để người dùng thư viện tự quyết định cách xử lý trường hợp đó. Tuy nhiên, trong những trường hợp việc tiếp tục có thể gây mất an toàn hoặc nguy hiểm, lựa chọn tốt nhất có thể là gọi `panic!` và cảnh báo người dùng thư viện về lỗi trong code của họ để họ có thể sửa trong quá trình phát triển. Tương tự, `panic!` thường phù hợp nếu bạn gọi code bên ngoài nằm ngoài tầm kiểm soát của mình và code đó trả về trạng thái không hợp lệ mà bạn không có cách nào sửa.

Tuy nhiên, khi việc thất bại là điều có thể dự đoán trước, trả về `Result` sẽ phù hợp hơn là gọi `panic!`. Ví dụ như parser nhận dữ liệu sai định dạng hoặc yêu cầu HTTP trả về trạng thái cho biết bạn đã chạm giới hạn tần suất. Trong những trường hợp này, trả về `Result` cho biết việc thất bại là khả năng có thể xảy ra và code gọi hàm phải quyết định cách xử lý.

Khi code thực hiện một thao tác có thể khiến người dùng gặp rủi ro nếu được gọi bằng các giá trị không hợp lệ, trước tiên code cần xác minh các giá trị hợp lệ và panic nếu chúng không hợp lệ. Điều này chủ yếu nhằm đảm bảo an toàn: Cố gắng thao tác trên dữ liệu không hợp lệ có thể khiến code của bạn dễ bị khai thác lỗ hổng. Đây là lý do chính khiến thư viện chuẩn gọi `panic!` nếu bạn cố truy cập bộ nhớ vượt giới hạn: Cố truy cập vùng nhớ không thuộc cấu trúc dữ liệu hiện tại là một vấn đề bảo mật phổ biến. Các hàm thường có _hợp đồng_: hành vi của chúng chỉ được đảm bảo khi đầu vào đáp ứng những yêu cầu nhất định. Việc panic khi vi phạm hợp đồng là hợp lý vì vi phạm hợp đồng luôn cho thấy lỗi ở phía bên gọi, và đây không phải loại lỗi mà bạn muốn code gọi hàm phải xử lý tường minh. Thực tế, code gọi hàm không có cách hợp lý nào để khôi phục; _lập trình viên_ gọi hàm cần sửa code. Các hợp đồng của một hàm, đặc biệt khi việc vi phạm hợp đồng sẽ gây panic, cần được giải thích trong tài liệu API của hàm.

Tuy nhiên, việc thêm quá nhiều bước kiểm tra lỗi vào mọi hàm sẽ khiến code dài dòng và phiền phức. May mắn là bạn có thể dùng hệ thống kiểu của Rust (và do đó là việc kiểm tra kiểu do compiler thực hiện) để tự động thực hiện nhiều bước kiểm tra. Nếu hàm có một kiểu cụ thể làm tham số, bạn có thể tiếp tục logic của code mà biết rằng compiler đã đảm bảo bạn có giá trị hợp lệ. Ví dụ, nếu bạn có một kiểu thay vì `Option`, chương trình của bạn yêu cầu phải có _một thứ gì đó_ chứ không phải _không có gì_. Khi đó, code không phải xử lý hai trường hợp cho các biến thể `Some` và `None`: chỉ cần xử lý trường hợp chắc chắn có giá trị. Code cố truyền không có gì vào hàm của bạn thậm chí sẽ không biên dịch được, nên hàm không cần kiểm tra trường hợp đó trong runtime. Một ví dụ khác là sử dụng kiểu số nguyên không dấu như `u32`, nhờ đó đảm bảo tham số không bao giờ là số âm.

<!-- Các tiêu đề cũ. Đừng xóa vì liên kết có thể bị hỏng. -->

<a id="creating-custom-types-for-validation"></a>

### Kiểu tùy chỉnh để xác thực

Hãy tìm hiểu sâu hơn ý tưởng dùng hệ thống kiểu của Rust để đảm bảo ta có giá trị hợp lệ, bằng cách tạo một kiểu tùy chỉnh để xác thực. Hãy nhớ lại trò chơi đoán số ở Chương 2, trong đó code yêu cầu người dùng đoán một số từ 1 đến 100. Trước khi so sánh số người dùng đoán với số bí mật, ta chưa từng xác thực rằng số đó nằm trong khoảng này; ta chỉ xác thực rằng số đó là số dương. Trong trường hợp này, hậu quả không quá nghiêm trọng: Kết quả “Quá cao” hoặc “Quá thấp” vẫn chính xác. Nhưng sẽ hữu ích nếu hướng người dùng đến các dự đoán hợp lệ và có cách xử lý khác nhau khi họ đoán một số nằm ngoài phạm vi so với khi họ nhập, chẳng hạn, chữ cái.

Một cách làm là phân tích cú pháp số người dùng đoán thành `i32` thay vì chỉ dùng `u32`, để cho phép các số âm, rồi thêm bước kiểm tra xem số đó có nằm trong phạm vi hay không, như sau:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch09-error-handling/no-listing-09-guess-out-of-range/src/main.rs:here}}
```

</Listing>

Biểu thức `if` kiểm tra xem giá trị có nằm ngoài phạm vi không, thông báo cho người dùng biết vấn đề và gọi `continue` để bắt đầu lượt tiếp theo của vòng lặp và yêu cầu đoán lại. Sau biểu thức `if`, ta có thể tiếp tục so sánh `guess` với số bí mật, vì biết rằng `guess` nằm trong khoảng từ 1 đến 100.

Tuy nhiên, đây không phải là giải pháp lý tưởng: Nếu chương trình bắt buộc chỉ hoạt động với các giá trị từ 1 đến 100 và có nhiều hàm cần đáp ứng yêu cầu này, thì việc kiểm tra như vậy trong mọi hàm sẽ rất phiền phức (và có thể ảnh hưởng đến hiệu năng).

Thay vào đó, ta có thể tạo một kiểu mới trong một module riêng và đặt các bước xác thực trong một hàm tạo instance của kiểu đó, thay vì lặp lại các bước xác thực ở mọi nơi. Nhờ vậy, các hàm có thể an tâm sử dụng kiểu mới trong chữ ký của mình và tin tưởng vào các giá trị nhận được. Listing 9-13 minh họa một cách định nghĩa kiểu `Guess` chỉ tạo instance của `Guess` nếu hàm `new` nhận được giá trị từ 1 đến 100.

<Listing number="9-13" caption="A `Guess` type that will only continue with values between 1 and 100" file-name="src/guessing_game.rs">

```rust
{{#rustdoc_include ../listings/ch09-error-handling/listing-09-13/src/guessing_game.rs}}
```

</Listing>

Lưu ý rằng đoạn mã trong *src/guessing_game.rs* phụ thuộc vào việc thêm khai báo module `mod guessing_game;` trong *src/lib.rs*, nhưng chúng ta chưa trình bày ở đây. Trong tệp của module mới này, ta định nghĩa một struct có tên `Guess` với một trường tên là `value` để lưu một `i32`. Đây là nơi lưu trữ con số.

Tiếp theo, ta triển khai một hàm liên kết có tên `new` trên `Guess`, hàm này tạo các instance của giá trị `Guess`. Hàm `new` được định nghĩa với một tham số tên là `value` có kiểu `i32` và trả về một `Guess`. Phần thân của hàm `new` kiểm tra `value` để đảm bảo giá trị này nằm trong khoảng từ 1 đến 100. Nếu `value` không vượt qua phép kiểm tra này, ta gọi `panic!`. Lệnh gọi này sẽ cảnh báo lập trình viên đang viết mã gọi hàm rằng họ có một lỗi cần sửa, bởi vì tạo một `Guess` với `value` nằm ngoài khoảng này sẽ vi phạm điều kiện mà `Guess::new` dựa vào. Các trường hợp khiến `Guess::new` có thể panic nên được trình bày trong tài liệu API hướng đến người dùng; chúng ta sẽ tìm hiểu các quy ước tài liệu nêu rõ khả năng xảy ra `panic!` trong tài liệu API mà bạn sẽ tạo ở Chương 14. Nếu `value` vượt qua phép kiểm tra, ta tạo một `Guess` mới, đặt trường `value` của nó bằng tham số `value`, rồi trả về `Guess`.

Tiếp theo, ta triển khai một phương thức có tên `value` mượn `self`, không có tham số nào khác và trả về một `i32`. Loại phương thức này đôi khi được gọi là _getter_ vì mục đích của nó là lấy dữ liệu từ các trường và trả về dữ liệu đó. Phương thức công khai này cần thiết vì trường `value` của struct `Guess` là riêng tư. Điều quan trọng là trường `value` phải là riêng tư để mã sử dụng struct `Guess` không thể gán trực tiếp cho `value`: Mã bên ngoài module `guessing_game` _phải_ dùng hàm `Guess::new` để tạo một instance của `Guess`, nhờ đó đảm bảo không có cách nào để một `Guess` có `value` chưa được kiểm tra theo các điều kiện trong hàm `Guess::new`.

Sau đó, một hàm có tham số hoặc chỉ trả về các số từ 1 đến 100 có thể khai báo trong chữ ký rằng nó nhận hoặc trả về một `Guess` thay vì một `i32`, và không cần thực hiện thêm phép kiểm tra nào trong phần thân hàm.

## Tóm tắt

Các tính năng xử lý lỗi của Rust được thiết kế để giúp bạn viết mã đáng tin cậy hơn. Macro `panic!` báo hiệu rằng chương trình đang ở trong một trạng thái mà nó không thể xử lý, đồng thời cho phép bạn yêu cầu tiến trình dừng lại thay vì cố tiếp tục với các giá trị không hợp lệ hoặc không chính xác. Enum `Result` sử dụng hệ thống kiểu của Rust để cho biết các thao tác có thể thất bại theo cách mà mã của bạn có thể phục hồi. Bạn có thể dùng `Result` để thông báo cho mã gọi mã của bạn rằng nó cũng cần xử lý khả năng thành công hoặc thất bại. Sử dụng `panic!` và `Result` trong những tình huống thích hợp sẽ giúp mã của bạn đáng tin cậy hơn khi gặp phải những vấn đề không thể tránh khỏi.

Giờ đây, sau khi đã tìm hiểu những cách hữu ích mà thư viện chuẩn sử dụng generics với các enum `Option` và `Result`, chúng ta sẽ tìm hiểu cách generics hoạt động và cách bạn có thể sử dụng chúng trong mã của mình.

[encoding]: ch18-03-oo-design-patterns.html#encoding-states-and-behavior-as-types