## Hàm

Hàm xuất hiện phổ biến trong mã Rust. Bạn đã thấy một trong những hàm quan trọng nhất của ngôn ngữ này: hàm `main`, là điểm vào của nhiều chương trình. Bạn cũng đã thấy từ khóa `fn`, cho phép bạn khai báo các hàm mới.

Mã Rust dùng _snake case_ làm quy ước đặt tên hàm và biến, trong đó tất cả các chữ cái đều viết thường và các từ được ngăn cách bằng dấu gạch dưới.
Sau đây là một chương trình có định nghĩa hàm mẫu:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-16-functions/src/main.rs}}
```

Chúng ta định nghĩa một hàm trong Rust bằng cách nhập `fn`, theo sau là tên hàm và một cặp dấu ngoặc đơn. Dấu ngoặc nhọn cho trình biên dịch biết phần thân hàm bắt đầu và kết thúc ở đâu.

Chúng ta có thể gọi bất kỳ hàm nào đã định nghĩa bằng cách nhập tên hàm theo sau là một cặp dấu ngoặc đơn. Vì `another_function` được định nghĩa trong chương trình nên có thể được gọi từ bên trong hàm `main`. Lưu ý rằng chúng ta định nghĩa `another_function` _sau_ hàm `main` trong mã nguồn; chúng ta cũng có thể định nghĩa hàm này ở phía trước. Rust không quan tâm bạn định nghĩa hàm ở đâu, chỉ cần hàm được định nghĩa trong một phạm vi mà bên gọi có thể nhìn thấy.

Hãy bắt đầu một dự án binary mới có tên _functions_ để tìm hiểu thêm về hàm. Đặt ví dụ `another_function` vào _src/main.rs_ và chạy chương trình. Bạn sẽ thấy kết quả sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-16-functions/output.txt}}
```

Các dòng được thực thi theo thứ tự xuất hiện trong hàm `main`.
Trước tiên, thông báo “Hello, world!” được in ra, sau đó `another_function` được gọi và thông báo của hàm này được in ra.

### Tham số

Chúng ta có thể định nghĩa các hàm có _tham số_, tức là những biến đặc biệt nằm trong chữ ký của hàm. Khi một hàm có tham số, bạn có thể cung cấp các giá trị cụ thể cho những tham số đó. Về mặt kỹ thuật, các giá trị cụ thể này được gọi là _đối số_, nhưng trong giao tiếp thông thường, mọi người thường dùng từ _tham số_ và _đối số_ thay thế cho nhau để chỉ các biến trong định nghĩa hàm hoặc các giá trị cụ thể được truyền vào khi gọi hàm.

Trong phiên bản `another_function` này, chúng ta thêm một tham số:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-17-functions-with-parameters/src/main.rs}}
```

Hãy thử chạy chương trình này; bạn sẽ nhận được kết quả sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-17-functions-with-parameters/output.txt}}
```

Khai báo của `another_function` có một tham số tên là `x`. Kiểu của `x` được chỉ định là `i32`. Khi truyền `5` vào `another_function`, macro `println!` đặt `5` vào vị trí của cặp dấu ngoặc nhọn chứa `x` trong chuỗi định dạng.

Trong chữ ký hàm, bạn _phải_ khai báo kiểu của từng tham số. Đây là một quyết định có chủ ý trong thiết kế của Rust: Việc yêu cầu chú thích kiểu trong định nghĩa hàm có nghĩa là trình biên dịch hầu như không cần bạn dùng chúng ở những nơi khác trong mã để xác định kiểu bạn muốn. Trình biên dịch cũng có thể đưa ra thông báo lỗi hữu ích hơn nếu biết hàm mong đợi những kiểu nào.

Khi định nghĩa nhiều tham số, hãy phân tách các khai báo tham số bằng dấu phẩy, như sau:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-18-functions-with-multiple-parameters/src/main.rs}}
```

Ví dụ này tạo một hàm có tên `print_labeled_measurement` với hai tham số. Tham số thứ nhất có tên là `value` và có kiểu `i32`. Tham số thứ hai có tên là `unit_label` và có kiểu `char`. Sau đó, hàm in ra văn bản chứa cả `value` và `unit_label`.

Hãy thử chạy mã này. Thay chương trình hiện có trong tệp _src/main.rs_ của dự án _functions_ bằng ví dụ trên, rồi chạy bằng `cargo
run`:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-18-functions-with-multiple-parameters/output.txt}}
```

Vì chúng ta gọi hàm với `5` làm giá trị cho `value` và `'h'` làm giá trị cho `unit_label`, nên kết quả của chương trình có chứa các giá trị đó.

### Câu lệnh và biểu thức

Phần thân hàm gồm một chuỗi các câu lệnh, có thể kết thúc bằng một biểu thức. Cho đến nay, các hàm chúng ta đã tìm hiểu chưa có biểu thức ở cuối, nhưng bạn đã thấy biểu thức nằm trong một câu lệnh. Vì Rust là ngôn ngữ dựa trên biểu thức, đây là điểm khác biệt quan trọng cần hiểu. Các ngôn ngữ khác không có sự phân biệt tương tự, vì vậy hãy cùng tìm hiểu câu lệnh và biểu thức là gì, cũng như sự khác biệt giữa chúng ảnh hưởng thế nào đến phần thân hàm.

- _Câu lệnh_ là chỉ thị thực hiện một hành động nào đó và không trả về giá trị.
- _Biểu thức_ được đánh giá thành một giá trị kết quả.

Hãy xem một vài ví dụ.

Thực ra, chúng ta đã dùng câu lệnh và biểu thức rồi. Tạo một biến và gán giá trị cho biến đó bằng từ khóa `let` là một câu lệnh. Trong Listing 3-1, `let y = 6;` là một câu lệnh.

<Listing number="3-1" file-name="src/main.rs" caption="A `main` function declaration containing one statement">

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/listing-03-01/src/main.rs}}
```

</Listing>

Định nghĩa hàm cũng là câu lệnh; toàn bộ ví dụ phía trên tự nó là một câu lệnh. (Tuy nhiên, như chúng ta sẽ thấy ngay sau đây, gọi hàm không phải là câu lệnh.)

Câu lệnh không trả về giá trị. Vì vậy, bạn không thể gán câu lệnh `let` cho một biến khác như đoạn mã sau đây cố thực hiện; bạn sẽ nhận được lỗi:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-19-statements-vs-expressions/src/main.rs}}
```

Khi chạy chương trình này, bạn sẽ nhận được lỗi như sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-19-statements-vs-expressions/output.txt}}
```

Câu lệnh `let y = 6` không trả về giá trị, nên không có gì để `x` nhận. Điều này khác với những gì xảy ra trong các ngôn ngữ khác như C và Ruby, nơi phép gán trả về giá trị được gán. Trong những ngôn ngữ đó, bạn có thể viết `x = y = 6` và cả `x` lẫn `y` đều có giá trị `6`; trong Rust thì không như vậy.

Biểu thức được đánh giá thành một giá trị và chiếm phần lớn phần còn lại của mã bạn sẽ viết bằng Rust. Hãy xét một phép toán, chẳng hạn `5 + 6`, đây là biểu thức được đánh giá thành giá trị `11`. Biểu thức có thể nằm trong câu lệnh: Trong Listing 3-1, `6` trong câu lệnh `let y = 6;` là một biểu thức được đánh giá thành giá trị `6`. Gọi hàm là một biểu thức. Gọi macro là một biểu thức. Một khối phạm vi mới được tạo bằng dấu ngoặc nhọn cũng là một biểu thức, ví dụ:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-20-blocks-are-expressions/src/main.rs}}
```

Biểu thức này:

```rust,ignore
{
    let x = 3;
    x + 1
}
```

là một khối, trong trường hợp này được đánh giá thành `4`. Giá trị đó được gán cho `y` như một phần của câu lệnh `let`. Lưu ý dòng `x + 1` không có dấu chấm phẩy ở cuối, khác với hầu hết các dòng bạn đã thấy cho đến nay. Biểu thức không có dấu chấm phẩy ở cuối. Nếu thêm dấu chấm phẩy vào cuối một biểu thức, bạn sẽ biến nó thành câu lệnh và khi đó nó sẽ không trả về giá trị. Hãy ghi nhớ điều này khi tìm hiểu tiếp về giá trị trả về của hàm và biểu thức.

### Hàm có giá trị trả về

Hàm có thể trả về giá trị cho mã gọi hàm. Chúng ta không đặt tên cho giá trị trả về, nhưng phải khai báo kiểu của nó sau dấu mũi tên (`->`). Trong Rust, giá trị trả về của hàm đồng nghĩa với giá trị của biểu thức cuối cùng trong khối thân hàm. Bạn có thể trả về sớm từ một hàm bằng cách dùng từ khóa `return` và chỉ định một giá trị, nhưng hầu hết các hàm đều ngầm trả về biểu thức cuối cùng. Sau đây là ví dụ về một hàm trả về giá trị:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-21-function-return-values/src/main.rs}}
```

Trong hàm `five` không có lời gọi hàm, macro hay thậm chí câu lệnh `let` nào—chỉ có số `5`. Đây là một hàm Rust hoàn toàn hợp lệ. Lưu ý rằng kiểu trả về của hàm cũng được chỉ định là `-> i32`. Hãy thử chạy mã này; kết quả sẽ như sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-21-function-return-values/output.txt}}
```

`5` trong `five` là giá trị trả về của hàm, vì vậy kiểu trả về là `i32`. Hãy tìm hiểu kỹ hơn về điều này. Có hai điểm quan trọng:
Thứ nhất, dòng `let x = five();` cho thấy chúng ta đang dùng giá trị trả về của một hàm để khởi tạo biến. Vì hàm `five` trả về một giá trị `5`, dòng đó tương đương với đoạn sau:

```rust
let x = 5;
```

Thứ hai, hàm `five` không có tham số và khai báo kiểu của giá trị trả về, nhưng phần thân hàm chỉ có một `5` đơn lẻ, không có dấu chấm phẩy, vì đó là biểu thức có giá trị mà chúng ta muốn trả về.

Hãy xem một ví dụ khác:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-22-function-parameter-and-return/src/main.rs}}
```

Chạy mã này sẽ in ra `The value of x is: 6`. Nhưng điều gì sẽ xảy ra nếu chúng ta đặt dấu chấm phẩy ở cuối dòng có chứa `x + 1`, biến nó từ biểu thức thành câu lệnh?

<span class="filename">Filename: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch03-common-programming-concepts/no-listing-23-statements-dont-return-values/src/main.rs}}
```

Biên dịch mã này sẽ gây ra lỗi như sau:

```console
{{#include ../listings/ch03-common-programming-concepts/no-listing-23-statements-dont-return-values/output.txt}}
```

Thông báo lỗi chính, `mismatched types`, cho thấy vấn đề cốt lõi trong đoạn mã này. Phần định nghĩa hàm `plus_one` cho biết hàm sẽ trả về một `i32`, nhưng các câu lệnh không đánh giá thành một giá trị, điều này được biểu thị bằng `()`, kiểu unit. Vì vậy, không có gì được trả về, trái với phần định nghĩa hàm và dẫn đến lỗi. Trong kết quả này, Rust đưa ra một gợi ý có thể giúp khắc phục vấn đề: xóa dấu chấm phẩy để sửa lỗi.