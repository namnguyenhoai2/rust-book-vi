## Biến và tính khả biến

Như đã đề cập trong phần [“Lưu trữ giá trị bằng
biến”][storing-values-with-variables]<!-- ignore -->, theo mặc định,
các biến là bất biến. Đây là một trong nhiều cách Rust khuyến khích bạn viết
mã để tận dụng tính an toàn và khả năng đồng thời dễ dàng mà Rust mang lại.
Tuy nhiên, bạn vẫn có thể chọn làm cho các biến của mình có thể thay đổi.
Hãy cùng tìm hiểu cách thức và lý do Rust khuyến khích bạn ưu tiên tính bất
biến, cũng như lý do đôi khi bạn có thể muốn chọn cách khác.

Khi một biến là bất biến, một khi giá trị đã được gán cho một tên, bạn không
thể thay đổi giá trị đó. Để minh họa điều này, hãy tạo một dự án mới có tên
_variables_ trong thư mục _projects_ bằng cách sử dụng `cargo new variables`.

Sau đó, trong thư mục _variables_ mới tạo, hãy mở _src/main.rs_ và thay thế mã
trong đó bằng đoạn mã sau. Đoạn mã này hiện vẫn chưa biên dịch được:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-01-variables-are-immutable/src/main.rs}}
```

Lưu và chạy chương trình bằng `cargo run`. Bạn sẽ nhận được thông báo lỗi
liên quan đến tính bất biến, như trong kết quả sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-01-variables-are-immutable/output.txt}}
```

Ví dụ này cho thấy trình biên dịch giúp bạn tìm lỗi trong chương trình như thế
nào. Lỗi biên dịch có thể gây nản lòng, nhưng thực ra chúng chỉ có nghĩa là
chương trình của bạn chưa thực hiện an toàn điều bạn muốn; chúng _không_ có
nghĩa là bạn không phải là một lập trình viên giỏi! Ngay cả những Rustacean
giàu kinh nghiệm vẫn gặp lỗi biên dịch.

Bạn nhận được thông báo lỗi `` cannot assign twice to immutable variable `x` `` because you tried to assign a second value to the immutable `x` variable.

Điều quan trọng là phải có lỗi biên dịch khi chúng ta cố thay đổi một giá trị
được chỉ định là bất biến, bởi tình huống này có thể dẫn đến lỗi. Nếu một phần
mã giả định rằng giá trị sẽ không bao giờ thay đổi, nhưng một phần khác lại
thay đổi giá trị đó, thì phần mã đầu tiên có thể không hoạt động như thiết kế.
Sau đó, việc xác định nguyên nhân của loại lỗi này có thể rất khó, đặc biệt
khi đoạn mã thứ hai chỉ _đôi khi_ thay đổi giá trị. Trình biên dịch Rust đảm
bảo rằng khi bạn khai báo một giá trị sẽ không thay đổi, thì giá trị đó thực
sự sẽ không thay đổi, nên bạn không cần tự theo dõi điều này. Nhờ vậy, mã của
bạn sẽ dễ suy luận hơn.

Tuy nhiên, tính khả biến có thể rất hữu ích và giúp viết mã thuận tiện hơn.
Mặc dù các biến mặc định là bất biến, bạn có thể làm cho chúng có thể thay đổi
bằng cách thêm `mut` trước tên biến, như bạn đã làm trong [Chương
2][storing-values-with-variables]<!-- ignore -->. Việc thêm `mut` cũng thể hiện
ý định với những người đọc mã sau này, cho biết rằng các phần khác của mã sẽ
thay đổi giá trị của biến này.

Ví dụ, hãy thay đổi _src/main.rs_ thành đoạn mã sau:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-02-adding-mut/src/main.rs}}
```

Bây giờ, khi chạy chương trình, ta nhận được kết quả sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-02-adding-mut/output.txt}}
```

Chúng ta được phép thay đổi giá trị được gán cho `x` từ `5` thành `6` khi sử dụng
`mut`. Cuối cùng, việc có sử dụng tính khả biến hay không là tùy bạn và
phụ thuộc vào điều bạn cho là rõ ràng nhất trong tình huống cụ thể đó.

<!-- Old headings. Do not remove or links may break. -->
<a id="constants"></a>

### Khai báo hằng số

Giống như biến bất biến, _hằng số_ là các giá trị được gán cho một tên và
không được phép thay đổi, nhưng giữa hằng số và biến có một vài điểm khác
biệt.

Trước tiên, bạn không được phép sử dụng `mut` với hằng số. Hằng số không chỉ
mặc định là bất biến—chúng luôn bất biến. Bạn khai báo hằng số bằng từ khóa
`const` thay vì từ khóa `let`, và _phải_ chú thích kiểu của giá trị.
Chúng ta sẽ tìm hiểu về kiểu và chú thích kiểu trong phần tiếp theo,
[“Kiểu dữ liệu”][data-types]<!-- ignore -->, nên hiện tại bạn không cần lo
về chi tiết. Chỉ cần nhớ rằng bạn luôn phải chú thích kiểu.

Có thể khai báo hằng số trong bất kỳ phạm vi nào, kể cả phạm vi toàn cục. Vì
vậy, chúng hữu ích cho những giá trị mà nhiều phần trong mã cần biết.

Điểm khác biệt cuối cùng là hằng số chỉ có thể được gán một biểu thức hằng,
không phải kết quả của một giá trị chỉ có thể được tính toán trong runtime.

Dưới đây là ví dụ khai báo hằng số:

```rust
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
```

Tên của hằng số là `THREE_HOURS_IN_SECONDS`, và giá trị của nó được đặt bằng kết quả
của phép nhân 60 (số giây trong một phút) với 60 (số phút trong một giờ), rồi
với 3 (số giờ mà chúng ta muốn tính trong chương trình này). Quy ước đặt tên
hằng số của Rust là dùng toàn chữ hoa và dấu gạch dưới giữa các từ. Trình biên
dịch có thể tính toán một số phép toán giới hạn tại thời điểm biên dịch. Nhờ
đó, ta có thể viết giá trị này theo cách dễ hiểu và dễ xác minh hơn, thay vì
đặt hằng số bằng giá trị 10,800. Xem [phần về đánh giá hằng số trong tài liệu
tham khảo của Rust][const-eval] để biết thêm thông tin về những phép toán có
thể dùng khi khai báo hằng số.

Hằng số có hiệu lực trong suốt thời gian chương trình chạy, trong phạm vi nơi
chúng được khai báo. Đặc điểm này khiến hằng số hữu ích cho các giá trị trong
miền ứng dụng mà nhiều phần của chương trình có thể cần biết, chẳng hạn như số
điểm tối đa mà một người chơi có thể đạt được trong trò chơi hoặc tốc độ ánh
sáng.

Đặt tên các giá trị được mã hóa cứng và dùng trong toàn bộ chương trình dưới
dạng hằng số sẽ giúp truyền đạt ý nghĩa của những giá trị đó cho những người
sau này bảo trì mã. Việc này cũng giúp bạn chỉ cần thay đổi ở một nơi trong mã
nếu sau này cần cập nhật giá trị được mã hóa cứng.

### Che khuất

Như bạn đã thấy trong hướng dẫn trò chơi đoán số ở [Chương
2][comparing-the-guess-to-the-secret-number]<!-- ignore -->, bạn có thể khai
báo một biến mới có cùng tên với biến trước đó. Các Rustacean gọi hiện tượng
này là _che khuất (shadowing)_: biến thứ hai sẽ được trình biên dịch sử dụng
khi bạn dùng tên biến đó. Trên thực tế, biến thứ hai che đi biến thứ nhất và
nhận mọi chỗ sử dụng tên biến đó cho đến khi chính nó bị che khuất hoặc phạm
vi kết thúc. Ta có thể che khuất một biến bằng cách dùng lại tên biến đó và
lặp lại từ khóa `let` như sau:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-03-shadowing/src/main.rs}}
```

Trước tiên, chương trình này gán `x` giá trị `5`. Sau đó, chương trình tạo một biến mới
`x` bằng cách lặp lại `let x =`, lấy giá trị ban đầu rồi cộng thêm `1`, để
giá trị của `x` là `6`. Tiếp theo, bên trong phạm vi được tạo bằng dấu ngoặc nhọn,
câu lệnh `let` thứ ba cũng che khuất `x` và tạo một biến mới, nhân giá trị
trước đó với `2` để `x` có giá trị `12`. Khi phạm vi đó kết thúc, việc che
khuất bên trong cũng chấm dứt và `x` trở lại là `6`.
Khi chạy chương trình này, kết quả sẽ như sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-03-shadowing/output.txt}}
```

Che khuất khác với việc đánh dấu một biến là `mut`, bởi nếu vô tình cố gán lại
giá trị cho biến mà không dùng từ khóa `let`, chúng ta sẽ gặp lỗi tại thời điểm
biên dịch. Bằng cách dùng `let`, chúng ta có thể thực hiện một vài phép biến đổi
trên giá trị, nhưng biến sẽ bất biến sau khi các phép biến đổi đó hoàn tất.

Một điểm khác biệt nữa giữa `mut` và che khuất là vì về cơ bản chúng ta tạo
một biến mới khi dùng lại từ khóa `let`, ta có thể thay đổi kiểu của giá trị mà
vẫn dùng lại cùng tên. Ví dụ, giả sử chương trình yêu cầu người dùng nhập các
ký tự dấu cách để cho biết họ muốn có bao nhiêu dấu cách giữa một đoạn văn
bản, rồi chúng ta muốn lưu dữ liệu nhập đó dưới dạng số:

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-04-shadowing-can-change-types/src/main.rs:here}}
```

Biến `spaces` đầu tiên thuộc kiểu chuỗi, còn biến `spaces` thứ hai thuộc kiểu số.
Nhờ vậy, che khuất giúp chúng ta không phải nghĩ ra các tên khác nhau, chẳng
hạn như `spaces_str` và `spaces_num`; thay vào đó, ta có thể dùng lại tên đơn giản
hơn là `spaces`. Tuy nhiên, nếu thử dùng `mut` cho việc này như sau, ta sẽ gặp
lỗi tại thời điểm biên dịch:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-05-mut-cant-change-types/src/main.rs:here}}
```

Lỗi cho biết chúng ta không được phép thay đổi kiểu của một biến:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-05-mut-cant-change-types/output.txt}}
```

Giờ đây, sau khi đã tìm hiểu cách hoạt động của biến, hãy cùng xem xét thêm
những kiểu dữ liệu mà chúng có thể có.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.html#comparing-the-guess-to-the-secret-number
[data-types]: ch03-02-data-types.html#data-types
[storing-values-with-variables]: ch02-00-guessing-game-tutorial.html#storing-values-with-variables
[const-eval]: ../reference/const_eval.html