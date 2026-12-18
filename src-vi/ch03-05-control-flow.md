## Luồng điều khiển

Khả năng chạy một đoạn mã tùy thuộc vào việc một điều kiện có `true` hay không, và khả năng chạy lặp đi lặp lại một đoạn mã trong khi một điều kiện `true` là những khối xây dựng cơ bản trong hầu hết các ngôn ngữ lập trình. Các cấu trúc phổ biến nhất cho phép bạn kiểm soát luồng thực thi mã Rust là biểu thức `if` và các vòng lặp.

### Biểu thức `if`

Biểu thức `if` cho phép bạn phân nhánh mã dựa trên các điều kiện. Bạn đưa ra một điều kiện rồi nêu: “Nếu điều kiện này được đáp ứng, hãy chạy khối mã này. Nếu điều kiện không được đáp ứng, đừng chạy khối mã này.”

Tạo một project mới tên là _branches_ trong thư mục _projects_ để tìm hiểu biểu thức `if`. Trong tệp _src/main.rs_, nhập nội dung sau:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-26-if-true/src/main.rs}}
```

Tất cả biểu thức `if` đều bắt đầu bằng từ khóa `if`, theo sau là một điều kiện. Trong trường hợp này, điều kiện kiểm tra xem biến `number` có giá trị nhỏ hơn 5 hay không. Chúng ta đặt khối mã cần thực thi nếu điều kiện là `true` ngay sau điều kiện, bên trong dấu ngoặc nhọn. Các khối mã gắn với những điều kiện trong biểu thức `if` đôi khi được gọi là _nhánh_, giống như các nhánh trong biểu thức `match` mà chúng ta đã thảo luận ở phần [“So sánh giá trị dự đoán với số bí mật”][comparing-the-guess-to-the-secret-number]<!--
ignore --> trong Chương 2.

Bạn cũng có thể thêm biểu thức `else`, như chúng ta đã làm ở đây, để cung cấp cho chương trình một khối mã thay thế cần thực thi nếu điều kiện được đánh giá là `false`. Nếu không cung cấp biểu thức `else` và điều kiện là `false`, chương trình sẽ bỏ qua khối `if` rồi chuyển sang đoạn mã tiếp theo.

Thử chạy đoạn mã này; bạn sẽ thấy kết quả sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-26-if-true/output.txt}}
```

Hãy thử thay đổi giá trị của `number` thành một giá trị khiến điều kiện là `false` để xem điều gì xảy ra:

```rust,ignore
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-27-if-false/src/main.rs:here}}
```

Chạy lại chương trình rồi xem kết quả:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-27-if-false/output.txt}}
```

Cũng cần lưu ý rằng điều kiện trong đoạn mã này _phải_ là một `bool`. Nếu điều kiện không phải là một `bool`, chúng ta sẽ gặp lỗi. Ví dụ, hãy thử chạy đoạn mã sau:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-28-if-condition-must-be-bool/src/main.rs}}
```

Lần này, điều kiện `if` được đánh giá thành giá trị `3`, và Rust báo lỗi:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-28-if-condition-must-be-bool/output.txt}}
```

Lỗi cho biết Rust mong đợi một `bool` nhưng lại nhận được một số nguyên. Không giống như các ngôn ngữ như Ruby và JavaScript, Rust sẽ không tự động chuyển đổi các kiểu không phải Boolean thành Boolean. Bạn phải ghi rõ ràng và luôn cung cấp cho `if` một giá trị Boolean làm điều kiện. Ví dụ, nếu muốn khối mã `if` chỉ chạy khi một số không bằng `0`, chúng ta có thể đổi biểu thức `if` thành như sau:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-29-if-not-equal-0/src/main.rs}}
```

Chạy đoạn mã này sẽ in ra `number was something other than zero`.

#### Xử lý nhiều điều kiện với `else if`

Bạn có thể sử dụng nhiều điều kiện bằng cách kết hợp `if` và `else` trong biểu thức `else if`. Ví dụ:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-30-else-if/src/main.rs}}
```

Chương trình này có bốn luồng thực thi có thể xảy ra. Sau khi chạy chương trình, bạn sẽ thấy kết quả sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-30-else-if/output.txt}}
```

Khi chương trình chạy, nó lần lượt kiểm tra từng biểu thức `if` và thực thi khối đầu tiên có điều kiện được đánh giá là `true`. Lưu ý rằng dù 6 chia hết cho 2, chúng ta vẫn không thấy kết quả `number is divisible by 2`, cũng như không thấy dòng chữ `number is not divisible by 4, 3, or 2` từ khối `else`. Đó là vì Rust chỉ thực thi khối ứng với điều kiện `true` đầu tiên; một khi tìm được điều kiện thỏa mãn, nó sẽ không kiểm tra các điều kiện còn lại.

Dùng quá nhiều biểu thức `else if` có thể khiến mã trở nên rối rắm, vì vậy nếu có nhiều hơn một biểu thức, bạn có thể muốn tái cấu trúc mã. Chương 6 giới thiệu một cấu trúc phân nhánh mạnh mẽ của Rust có tên là `match` dành cho những trường hợp này.

#### Dùng `if` trong câu lệnh `let`

Vì `if` là một biểu thức, chúng ta có thể dùng nó ở vế phải của câu lệnh `let` để gán kết quả cho một biến, như trong Liệt kê 3-2.

<Listing number="3-2" file-name="src/main.rs" caption="Assigning the result of an `if` expression to a variable">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-02/src/main.rs}}
```

</Listing>

Biến `number` sẽ được gán một giá trị tùy theo kết quả của biểu thức `if`. Chạy đoạn mã này để xem điều gì xảy ra:

```console
{{#include ../listings/ch03-common-programming-concepts/listing-03-02/output.txt}}
```

Hãy nhớ rằng các khối mã được đánh giá thành biểu thức cuối cùng bên trong chúng, và các số đứng riêng cũng là biểu thức. Trong trường hợp này, giá trị của toàn bộ biểu thức `if` phụ thuộc vào khối mã nào được thực thi. Điều đó có nghĩa là các giá trị có thể trở thành kết quả của mỗi nhánh trong `if` phải có cùng kiểu; trong Liệt kê 3-2, kết quả của cả nhánh `if` lẫn nhánh `else` đều là số nguyên `i32`. Nếu kiểu không khớp nhau, như trong ví dụ sau, chúng ta sẽ gặp lỗi:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-31-arms-must-return-same-type/src/main.rs}}
```

Khi thử biên dịch đoạn mã này, chúng ta sẽ gặp lỗi. Kiểu giá trị của các nhánh `if` và `else` không tương thích, và Rust chỉ rõ vị trí cần tìm lỗi trong chương trình:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-31-arms-must-return-same-type/output.txt}}
```

Biểu thức trong khối `if` được đánh giá thành một số nguyên, còn biểu thức trong khối `else` được đánh giá thành một chuỗi. Cách này không thể hoạt động vì các biến phải có một kiểu duy nhất, và Rust cần biết chắc chắn kiểu của biến `number` tại thời điểm biên dịch. Việc biết kiểu của `number` cho phép trình biên dịch xác minh rằng kiểu đó hợp lệ ở mọi nơi chúng ta sử dụng `number`. Rust sẽ không thể làm được điều đó nếu kiểu của `number` chỉ được xác định khi chạy chương trình; trình biên dịch sẽ phức tạp hơn và đưa ra ít bảo đảm hơn về mã nếu phải theo dõi nhiều kiểu giả định cho mỗi biến.

### Lặp lại bằng vòng lặp

Việc thực thi một khối mã nhiều lần thường rất hữu ích. Để làm điều này, Rust cung cấp một số _vòng lặp_. Vòng lặp sẽ chạy đến hết phần thân rồi lập tức quay lại đầu vòng lặp. Để thử nghiệm với vòng lặp, hãy tạo một project mới tên là _loops_.

Rust có ba loại vòng lặp: `loop`, `while` và `for`. Hãy thử từng loại.

#### Lặp lại mã bằng `loop`

Từ khóa `loop` yêu cầu Rust thực thi một khối mã liên tục, mãi mãi hoặc cho đến khi bạn yêu cầu nó dừng lại.

Ví dụ, hãy sửa tệp _src/main.rs_ trong thư mục _loops_ để có nội dung như sau:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-32-loop/src/main.rs}}
```

Khi chạy chương trình này, chúng ta sẽ thấy `again!` được in liên tục cho đến khi tự tay dừng chương trình. Hầu hết các terminal đều hỗ trợ phím tắt <kbd>ctrl</kbd>-<kbd>C</kbd> để ngắt một chương trình bị mắc kẹt trong vòng lặp vô hạn. Hãy thử xem:

<!-- manual-regeneration
cd listings/ch03-common-programming-concepts/no-listing-32-loop
cargo run
CTRL-C
-->

```console
$ cargo run
   Compiling loops v0.1.0 (file:///projects/loops)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running `target/debug/loops`
again!
again!
again!
again!
^Cagain!
```

Ký hiệu `^C` thể hiện vị trí bạn nhấn <kbd>ctrl</kbd>-<kbd>C</kbd>.

Tùy thời điểm vòng lặp nhận được tín hiệu ngắt, bạn có thể thấy hoặc không thấy từ `again!` được in ra sau `^C`.

May mắn là Rust cũng cung cấp cách thoát khỏi vòng lặp bằng mã. Bạn có thể đặt từ khóa `break` bên trong vòng lặp để cho chương trình biết khi nào cần dừng thực thi vòng lặp. Hãy nhớ rằng chúng ta đã làm điều này trong trò chơi đoán số ở phần [“Thoát sau khi đoán đúng”][quitting-after-a-correct-guess]<!-- ignore
--> trong Chương 2 để thoát khỏi chương trình khi người dùng thắng trò chơi bằng cách đoán đúng số.

Trong trò chơi đoán số, chúng ta cũng dùng `continue`. Khi dùng trong vòng lặp, từ khóa này yêu cầu chương trình bỏ qua phần mã còn lại trong lượt lặp hiện tại và chuyển sang lượt lặp tiếp theo.

#### Trả về giá trị từ vòng lặp

Một trong những cách sử dụng `loop` là thử lại một thao tác mà bạn biết có thể thất bại, chẳng hạn như kiểm tra xem một thread đã hoàn thành công việc hay chưa. Bạn cũng có thể cần đưa kết quả của thao tác đó ra khỏi vòng lặp để phần còn lại của mã sử dụng. Để làm điều này, bạn có thể thêm giá trị muốn trả về sau biểu thức `break` dùng để dừng vòng lặp; giá trị đó sẽ được trả về từ vòng lặp để bạn có thể sử dụng, như sau:

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-33-return-value-from-loop/src/main.rs}}
```

Trước vòng lặp, chúng ta khai báo một biến có tên `counter` và khởi tạo biến này bằng
`0`. Sau đó, chúng ta khai báo một biến có tên `result` để lưu giá trị được trả về từ
vòng lặp. Ở mỗi lần lặp, chúng ta thêm `1` vào biến `counter`,
rồi kiểm tra xem `counter` có bằng `10` hay không. Nếu đúng, chúng ta dùng từ khóa
`break` cùng với giá trị `counter * 2`. Sau vòng lặp, chúng ta dùng dấu chấm phẩy để kết thúc câu lệnh gán giá trị cho `result`. Cuối cùng, chúng ta
in giá trị trong `result`, trong trường hợp này là `20`.

Bạn cũng có thể dùng `return` từ bên trong một vòng lặp. Trong khi `break` chỉ thoát khỏi vòng lặp hiện tại,
`return` luôn thoát khỏi hàm hiện tại.

<!-- Old headings. Do not remove or links may break. -->
<a id="loop-labels-to-disambiguate-between-multiple-loops"></a>

#### Phân biệt các vòng lặp bằng nhãn

Nếu bạn có các vòng lặp lồng nhau, `break` và `continue` sẽ áp dụng cho vòng lặp trong cùng
tại thời điểm đó. Bạn có thể tùy chọn chỉ định _nhãn vòng lặp_ cho một vòng lặp,
sau đó dùng nhãn này với `break` hoặc `continue` để chỉ định rằng các từ khóa đó
áp dụng cho vòng lặp được gắn nhãn thay vì vòng lặp trong cùng. Nhãn vòng lặp phải bắt đầu
bằng một dấu nháy đơn. Sau đây là ví dụ với hai vòng lặp lồng nhau:

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-32-5-loop-labels/src/main.rs}}
```

Vòng lặp ngoài có nhãn `'counting_up`, và sẽ đếm tăng từ 0 đến 2.
Vòng lặp trong không có nhãn sẽ đếm giảm từ 10 xuống 9. Lệnh `break` đầu tiên
không chỉ định nhãn sẽ chỉ thoát khỏi vòng lặp trong. Câu lệnh `break
'counting_up;` sẽ thoát khỏi vòng lặp ngoài. Đoạn mã này in ra:

```console
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-32-5-loop-labels/output.txt}}
```

<!-- Old headings. Do not remove or links may break. -->
<a id="conditional-loops-with-while"></a>

#### Đơn giản hóa vòng lặp có điều kiện bằng while

Một chương trình thường cần đánh giá một điều kiện bên trong vòng lặp. Khi
điều kiện là `true`, vòng lặp tiếp tục chạy. Khi điều kiện không còn là `true`,
chương trình gọi `break` để dừng vòng lặp. Có thể triển khai hành vi
như vậy bằng cách kết hợp `loop`, `if`, `else`, và `break`; nếu muốn, bạn có thể
thử làm điều đó ngay trong một chương trình. Tuy nhiên, mẫu này phổ biến đến mức
Rust có sẵn một cấu trúc ngôn ngữ dành cho nó, gọi là vòng lặp `while`. Trong
Listing 3-3, chúng ta dùng `while` để lặp chương trình ba lần, mỗi lần đếm giảm
một đơn vị, rồi sau vòng lặp, in một thông báo và thoát.

<Listing number="3-3" file-name="src/main.rs" caption="Using a `while` loop to run code while a condition evaluates to `true`">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-03/src/main.rs}}
```

</Listing>

Cấu trúc này giúp loại bỏ nhiều cấp lồng nhau cần thiết nếu bạn dùng
`loop`, `if`, `else`, và `break`, đồng thời khiến mã rõ ràng hơn. Khi điều kiện
được đánh giá là `true`, mã sẽ chạy; nếu không, vòng lặp sẽ kết thúc.

#### Lặp qua một tập hợp bằng `for`

Bạn có thể chọn dùng cấu trúc `while` để lặp qua các phần tử của một
tập hợp, chẳng hạn như mảng. Ví dụ, vòng lặp trong Listing 3-4 in từng
phần tử trong mảng `a`.

<Listing number="3-4" file-name="src/main.rs" caption="Looping through each element of a collection using a `while` loop">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-04/src/main.rs}}
```

</Listing>

Ở đây, mã sẽ lần lượt duyệt qua các phần tử trong mảng. Nó bắt đầu ở chỉ số
`0`, rồi lặp cho đến khi đạt chỉ số cuối cùng trong mảng (tức là
khi `index < 5` không còn là `true`). Chạy đoạn mã này sẽ in ra mọi
phần tử trong mảng:

```console
{{#include ../listings/ch03-common-programming-concepts/listing-03-04/output.txt}}
```

Cả năm giá trị trong mảng đều xuất hiện trên terminal như mong đợi. Dù `index`
sẽ đạt đến giá trị `5` vào một thời điểm nào đó, vòng lặp sẽ dừng trước khi cố
lấy giá trị thứ sáu từ mảng.

Tuy nhiên, cách này dễ phát sinh lỗi; chương trình có thể bị panic nếu
giá trị chỉ số hoặc điều kiện kiểm tra không chính xác. Ví dụ, nếu bạn thay đổi
khai báo mảng `a` thành mảng có bốn phần tử nhưng quên cập nhật
điều kiện thành `while index < 4`, mã sẽ bị panic. Cách này cũng chậm, vì
compiler thêm mã runtime để kiểm tra điều kiện xem chỉ số có nằm trong giới hạn
của mảng ở mỗi lần lặp hay không.

Một cách ngắn gọn hơn là dùng vòng lặp `for` và thực thi một đoạn mã
cho từng phần tử trong tập hợp. Vòng lặp `for` có dạng như đoạn mã trong Listing 3-5.

<Listing number="3-5" file-name="src/main.rs" caption="Looping through each element of a collection using a `for` loop">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-05/src/main.rs}}
```

</Listing>

Khi chạy đoạn mã này, chúng ta sẽ thấy kết quả giống như trong Listing 3-4. Quan trọng hơn,
giờ đây chúng ta đã tăng độ an toàn của mã và loại bỏ nguy cơ phát sinh lỗi do
vượt quá cuối mảng hoặc không duyệt đủ xa khiến bỏ sót một số phần tử. Mã máy được tạo từ các vòng lặp
`for` cũng có thể hiệu quả hơn, vì không cần so sánh chỉ số
với độ dài của mảng ở mỗi lần lặp.

Khi dùng vòng lặp `for`, bạn không cần nhớ thay đổi bất kỳ đoạn mã nào khác nếu
thay đổi số lượng giá trị trong mảng, như bạn phải làm với phương pháp
dùng trong Listing 3-4.

Tính an toàn và ngắn gọn của các vòng lặp `for` khiến chúng trở thành cấu trúc vòng lặp
được dùng phổ biến nhất trong Rust. Ngay cả trong những tình huống bạn muốn chạy một đoạn mã
một số lần nhất định, như ví dụ đếm ngược dùng vòng lặp `while` trong Listing 3-3,
hầu hết Rustacean vẫn sẽ dùng vòng lặp `for`. Cách thực hiện là dùng
`Range`, do thư viện chuẩn cung cấp, để tạo ra tất cả các số theo thứ tự, bắt đầu
từ một số và kết thúc trước một số khác.

Sau đây là cách viết ví dụ đếm ngược bằng vòng lặp `for` và một phương thức khác
mà chúng ta chưa đề cập đến: `rev`, dùng để đảo ngược khoảng:

<span class="filename">Tên tệp: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-34-for-range/src/main.rs}}
```

Đoạn mã này trông gọn hơn một chút, đúng không?

## Tóm tắt

Bạn đã hoàn thành! Đây là một chương khá dài: Bạn đã tìm hiểu về biến, kiểu dữ liệu vô hướng
và kiểu dữ liệu tổ hợp, hàm, chú thích, biểu thức `if`, và vòng lặp! Để
luyện tập các khái niệm được trình bày trong chương này, hãy thử viết chương trình để
thực hiện những việc sau:

- Chuyển đổi nhiệt độ giữa Fahrenheit và Celsius.
- Tạo số Fibonacci thứ *n*.
- In lời bài hát mừng Giáng sinh “The Twelve Days of Christmas”,
  tận dụng các đoạn lặp lại trong bài hát.

Khi sẵn sàng chuyển sang phần tiếp theo, chúng ta sẽ tìm hiểu về một khái niệm trong Rust mà _không_
thường xuất hiện trong các ngôn ngữ lập trình khác: quyền sở hữu.

[comparing-the-guess-to-the-secret-number]: ch02-00-guessing-game-tutorial.html#comparing-the-guess-to-the-secret-number
[quitting-after-a-correct-guess]: ch02-00-guessing-game-tutorial.html#quitting-after-a-correct-guess