## Cách viết kiểm thử

_Các kiểm thử_ là những hàm Rust xác minh rằng mã không phải mã kiểm thử hoạt động như mong đợi. Phần thân của các hàm kiểm thử thường thực hiện ba việc sau:

- Thiết lập dữ liệu hoặc trạng thái cần thiết.
- Chạy đoạn mã bạn muốn kiểm thử.
- Xác nhận rằng kết quả đúng như mong đợi.

Hãy cùng tìm hiểu các tính năng Rust cung cấp riêng để viết những kiểm thử thực hiện các việc này, bao gồm thuộc tính `test`, một vài macro và thuộc tính `should_panic`.

<!-- Old headings. Do not remove or links may break. -->

<a id="the-anatomy-of-a-test-function"></a>

### Cấu trúc các hàm kiểm thử

Ở dạng đơn giản nhất, một kiểm thử trong Rust là một hàm được gắn thuộc tính `test`. Thuộc tính là siêu dữ liệu về các phần của mã Rust; một ví dụ là thuộc tính `derive` mà chúng ta đã dùng với các struct ở Chương 5. Để biến một hàm thành hàm kiểm thử, hãy thêm `#[test]` vào dòng ngay trước `fn`. Khi chạy kiểm thử bằng lệnh `cargo test`, Rust sẽ xây dựng một tệp nhị phân chạy kiểm thử, thực thi các hàm được gắn thuộc tính và báo cáo từng hàm kiểm thử thành công hay thất bại.

Mỗi khi tạo một dự án thư viện mới bằng Cargo, Cargo sẽ tự động tạo một module kiểm thử có chứa một hàm kiểm thử. Module này cung cấp cho bạn một mẫu để viết kiểm thử, giúp bạn không phải tra cứu cấu trúc và cú pháp chính xác mỗi khi bắt đầu một dự án mới. Bạn có thể thêm bao nhiêu hàm kiểm thử và module kiểm thử tùy thích!

Trước khi kiểm thử bất kỳ mã nào, chúng ta sẽ tìm hiểu một số khía cạnh về cách kiểm thử hoạt động bằng cách thử nghiệm với kiểm thử mẫu. Sau đó, chúng ta sẽ viết một số kiểm thử thực tế gọi đến đoạn mã đã viết và xác nhận rằng đoạn mã hoạt động chính xác.

Hãy tạo một dự án thư viện mới tên là `adder` để cộng hai số:

```console
$ cargo new adder --lib
     Created library `adder` project
$ cd adder
```

Nội dung của tệp _src/lib.rs_ trong thư viện `adder` sẽ giống như Listing 11-1.

<Listing number="11-1" file-name="src/lib.rs" caption="The code generated automatically by `cargo new`">

<!-- manual-regeneration
cd listings/ch11-writing-automated-tests
rm -rf listing-11-01
cargo new listing-11-01 --lib --name adder
cd listing-11-01
echo "$ cargo test" > output.txt
RUSTFLAGS="-A unused_variables -A dead_code" RUST_TEST_THREADS=1 cargo test >> output.txt 2>&1
git diff output.txt # commit any relevant changes; discard irrelevant ones
cd ../../..
-->

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-01/src/lib.rs}}
```

</Listing>

Tệp bắt đầu bằng một hàm `add` mẫu để chúng ta có thứ cần kiểm thử.

Trước tiên, hãy chỉ tập trung vào hàm `it_works`. Lưu ý chú thích `#[test]`: Thuộc tính này cho biết đây là hàm kiểm thử, để trình chạy kiểm thử biết cần xử lý hàm này như một kiểm thử. Chúng ta cũng có thể có các hàm không phải hàm kiểm thử trong module `tests` để hỗ trợ thiết lập các tình huống hoặc thực hiện những thao tác thường dùng. Vì vậy, chúng ta luôn cần chỉ rõ hàm nào là hàm kiểm thử.

Phần thân của hàm mẫu dùng macro `assert_eq!` để xác nhận rằng `result`, biến chứa kết quả gọi `add` với hai đối số 2 và 2, bằng 4. Phép xác nhận này là một ví dụ về định dạng của một kiểm thử điển hình. Hãy chạy thử để xem kiểm thử này có thành công không.

Lệnh `cargo test` chạy tất cả các kiểm thử trong dự án, như minh họa trong Listing 11-2.

<Listing number="11-2" caption="The output from running the automatically generated test">

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-01/output.txt}}
```

</Listing>

Cargo đã biên dịch và chạy kiểm thử. Chúng ta thấy dòng `running 1 test`. Dòng tiếp theo hiển thị tên của hàm kiểm thử được tạo, tên là `tests::it_works`, cùng kết quả chạy kiểm thử đó là `ok`. Tóm tắt tổng thể `test
result: ok.` means that all the tests passed, and the portion that reads `1
passed; 0 failed` cho biết tổng số kiểm thử thành công hoặc thất bại.

Bạn có thể đánh dấu một kiểm thử là bị bỏ qua để nó không chạy trong một lần cụ thể; chúng ta sẽ tìm hiểu điều này ở phần [“Bỏ qua kiểm thử trừ khi được yêu cầu cụ thể”][ignoring]<!-- ignore --> trong chương này. Vì chưa bỏ qua kiểm thử nào ở đây nên phần tóm tắt hiển thị `0 ignored`. Chúng ta cũng có thể truyền một đối số cho lệnh `cargo test` để chỉ chạy những kiểm thử có tên khớp với một chuỗi; cách này được gọi là _lọc_, và chúng ta sẽ tìm hiểu về nó trong phần [“Chạy một nhóm kiểm thử theo tên”][subset]<!-- ignore -->. Ở đây, chúng ta chưa lọc các kiểm thử được chạy, nên phần cuối của tóm tắt hiển thị `0 filtered out`.

Số liệu thống kê `0 measured` dành cho các kiểm thử benchmark dùng để đo hiệu năng. Tại thời điểm viết nội dung này, kiểm thử benchmark chỉ khả dụng trên Rust nightly. Tìm hiểu thêm trong [tài liệu về kiểm thử benchmark][bench].

Phần tiếp theo của kết quả kiểm thử, bắt đầu từ `Doc-tests adder`, hiển thị kết quả của các kiểm thử tài liệu, nếu có. Chúng ta chưa có kiểm thử tài liệu nào, nhưng Rust có thể biên dịch mọi ví dụ mã xuất hiện trong tài liệu API. Tính năng này giúp tài liệu và mã luôn đồng bộ! Chúng ta sẽ thảo luận cách viết kiểm thử tài liệu trong phần [“Chú thích tài liệu dưới dạng kiểm thử”][doc-comments]<!-- ignore --> ở Chương 14. Còn bây giờ, chúng ta sẽ bỏ qua kết quả `Doc-tests`.

Hãy bắt đầu tùy chỉnh kiểm thử theo nhu cầu của mình. Trước tiên, đổi tên hàm `it_works` thành một tên khác, chẳng hạn như `exploration`, như sau:

<span class="filename">Filename: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-01-changing-test-name/src/lib.rs}}
```

Sau đó, chạy lại `cargo test`. Kết quả giờ hiển thị `exploration` thay vì `it_works`:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-01-changing-test-name/output.txt}}
```

Bây giờ, chúng ta sẽ thêm một kiểm thử khác, nhưng lần này sẽ tạo một kiểm thử thất bại! Kiểm thử thất bại khi có điều gì đó trong hàm kiểm thử gây panic. Mỗi kiểm thử chạy trong một thread mới; khi thread chính nhận thấy một thread kiểm thử đã dừng, kiểm thử đó sẽ được đánh dấu là thất bại. Ở Chương 9, chúng ta đã tìm hiểu cách đơn giản nhất để gây panic là gọi macro `panic!`. Hãy thêm kiểm thử mới dưới dạng một hàm có tên `another`, để tệp _src/lib.rs_ của bạn trông giống Listing 11-3.

<Listing number="11-3" file-name="src/lib.rs" caption="Adding a second test that will fail because we call the `panic!` macro">

```rust,panics,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-03/src/lib.rs}}
```

</Listing>

Chạy lại các kiểm thử bằng `cargo test`. Kết quả sẽ giống Listing 11-4, cho thấy kiểm thử `exploration` thành công còn `another` thất bại.

<Listing number="11-4" caption="Test results when one test passes and one test fails">

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-03/output.txt}}
```

</Listing>

<!-- manual-regeneration
rg panicked listings/ch11-writing-automated-tests/listing-11-03/output.txt
check the line number of the panic matches the line number in the following paragraph
 -->

Thay vì `ok`, dòng `test tests::another` hiển thị `FAILED`. Có hai phần mới xuất hiện giữa kết quả của từng kiểm thử và phần tóm tắt: Phần đầu tiên hiển thị lý do chi tiết cho từng kiểm thử thất bại. Trong trường hợp này, thông tin chi tiết cho biết `tests::another` thất bại vì gây panic với thông báo `Make
this test fail` ở dòng 17 trong tệp _src/lib.rs_. Phần tiếp theo chỉ liệt kê tên của tất cả các kiểm thử thất bại, rất hữu ích khi có nhiều kiểm thử và phần kết quả thất bại có nhiều thông tin chi tiết. Chúng ta có thể dùng tên của một kiểm thử thất bại để chỉ chạy riêng kiểm thử đó, giúp gỡ lỗi dễ dàng hơn; chúng ta sẽ tìm hiểu thêm về các cách chạy kiểm thử trong phần [“Kiểm soát cách chạy kiểm thử”][controlling-how-tests-are-run]<!-- ignore -->.

Dòng tóm tắt xuất hiện ở cuối: Nhìn chung, kết quả kiểm thử của chúng ta là `FAILED`. Có một kiểm thử thành công và một kiểm thử thất bại.

Giờ bạn đã thấy kết quả kiểm thử trông như thế nào trong những tình huống khác nhau, hãy cùng tìm hiểu một số macro hữu ích khác ngoài `panic!` khi viết kiểm thử.

<!-- Old headings. Do not remove or links may break. -->

<a id="checking-results-with-the-assert-macro"></a>

### Kiểm tra kết quả bằng `assert!`

Macro `assert!` thuộc thư viện chuẩn rất hữu ích khi bạn muốn đảm bảo một điều kiện nào đó trong kiểm thử được đánh giá là `true`. Chúng ta truyền cho macro `assert!` một đối số có giá trị là Boolean. Nếu giá trị là `true`, sẽ không có gì xảy ra và kiểm thử thành công. Nếu giá trị là `false`, macro `assert!` gọi `panic!` để làm kiểm thử thất bại. Dùng macro `assert!` giúp chúng ta kiểm tra xem mã có hoạt động như dự định hay không.

Ở Chương 5, Listing 5-15, chúng ta đã dùng một struct `Rectangle` và một phương thức `can_hold`; chúng được trình bày lại trong Listing 11-5. Hãy đặt đoạn mã này vào tệp _src/lib.rs_, sau đó viết một số kiểm thử cho nó bằng macro `assert!`.

<Listing number="11-5" file-name="src/lib.rs" caption="The `Rectangle` struct and its `can_hold` method from Chapter 5">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-05/src/lib.rs}}
```

</Listing>

Phương thức `can_hold` trả về một giá trị Boolean, nên đây là trường hợp sử dụng hoàn hảo cho macro `assert!`. Trong Listing 11-6, chúng ta viết một kiểm thử gọi phương thức `can_hold` bằng cách tạo một instance `Rectangle` có chiều rộng là 8 và chiều cao là 7, rồi xác nhận rằng nó có thể chứa một instance `Rectangle` khác có chiều rộng là 5 và chiều cao là 1.

<Listing number="11-6" file-name="src/lib.rs" caption="A test for `can_hold` that checks whether a larger rectangle can indeed hold a smaller rectangle">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-06/src/lib.rs:here}}
```

</Listing>

Lưu ý dòng `use super::*;` bên trong module `tests`. Module `tests` là một module thông thường, tuân theo các quy tắc về phạm vi hiển thị thông thường mà chúng ta đã tìm hiểu ở Chương 7, trong phần [“Đường dẫn để tham chiếu đến một phần tử trong cây module”][paths-for-referring-to-an-item-in-the-module-tree]<!-- ignore -->. Vì module `tests` là module bên trong, chúng ta cần đưa mã cần kiểm thử trong module bên ngoài vào phạm vi của module bên trong. Ở đây, chúng ta dùng cú pháp glob, nên mọi thứ được định nghĩa trong module bên ngoài đều khả dụng trong module `tests` này.

Chúng ta đã đặt tên cho bài kiểm thử là `larger_can_hold_smaller`, và đã tạo hai instance `Rectangle` cần thiết. Sau đó, chúng ta gọi macro `assert!` và truyền vào kết quả của lời gọi `larger.can_hold(&smaller)`. Biểu thức này được cho là trả về `true`, vì vậy bài kiểm thử của chúng ta sẽ vượt qua. Hãy cùng xem nào!

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-06/output.txt}}
```

Bài kiểm thử đã vượt qua! Hãy thêm một bài kiểm thử khác, lần này xác nhận rằng hình chữ nhật nhỏ hơn không thể chứa hình chữ nhật lớn hơn:

<span class="filename">Tên tệp: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-02-adding-another-rectangle-test/src/lib.rs:here}}
```

Vì kết quả đúng của hàm `can_hold` trong trường hợp này là `false`, chúng ta cần phủ định kết quả đó trước khi truyền vào macro `assert!`. Như vậy, bài kiểm thử của chúng ta sẽ vượt qua nếu `can_hold` trả về `false`:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-02-adding-another-rectangle-test/output.txt}}
```

Hai bài kiểm thử đều vượt qua! Bây giờ hãy xem kết quả kiểm thử thay đổi thế nào khi chúng ta đưa lỗi vào mã. Chúng ta sẽ sửa phần triển khai phương thức `can_hold` bằng cách thay dấu lớn hơn (`>`) bằng dấu nhỏ hơn (`<`) khi so sánh chiều rộng:

```rust,not_desired_behavior,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-03-introducing-a-bug/src/lib.rs:here}}
```

Chạy kiểm thử lúc này sẽ cho kết quả sau:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-03-introducing-a-bug/output.txt}}
```

Các bài kiểm thử đã phát hiện ra lỗi! Vì `larger.width` là `8` và `smaller.width` là `5`, phép so sánh chiều rộng trong `can_hold` giờ trả về `false`: 8 không nhỏ hơn 5.

<!-- Các tiêu đề cũ. Đừng xóa, nếu không các liên kết có thể bị hỏng. -->

<a id="testing-equality-with-the-assert_eq-and-assert_ne-macros"></a>

### Kiểm thử tính bằng nhau với `assert_eq!` và `assert_ne!`

Một cách phổ biến để xác minh chức năng là kiểm thử tính bằng nhau giữa kết quả của mã đang được kiểm thử và giá trị mà bạn mong đợi mã trả về. Bạn có thể làm việc này bằng cách sử dụng macro `assert!` và truyền cho nó một biểu thức dùng toán tử `==`. Tuy nhiên, đây là kiểu kiểm thử rất phổ biến, nên thư viện chuẩn cung cấp một cặp macro—`assert_eq!` và `assert_ne!`—để thực hiện kiểm thử này thuận tiện hơn. Hai macro này lần lượt so sánh hai đối số để xác định chúng bằng nhau hay không bằng nhau. Chúng cũng sẽ in ra hai giá trị nếu xác nhận thất bại, giúp bạn dễ thấy _vì sao_ bài kiểm thử thất bại. Ngược lại, macro `assert!` chỉ cho biết nó nhận được giá trị `false` cho biểu thức `==`, mà không in ra các giá trị dẫn đến kết quả `false`.

Trong Listing 11-7, chúng ta viết một hàm tên là `add_two` để cộng `2` vào tham số của hàm, rồi kiểm thử hàm này bằng macro `assert_eq!`.

<Listing number="11-7" file-name="src/lib.rs" caption="Testing the function `add_two` using the `assert_eq!` macro">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-07/src/lib.rs}}
```

</Listing>

Hãy kiểm tra xem bài kiểm thử có vượt qua không!

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-07/output.txt}}
```

Chúng ta tạo một biến tên là `result` để lưu kết quả của lời gọi `add_two(2)`. Sau đó, chúng ta truyền `result` và `4` làm đối số cho macro `assert_eq!`. Dòng kết quả của bài kiểm thử là `test tests::it_adds_two
... ok`, and the `ok` cho biết bài kiểm thử đã vượt qua!

Hãy đưa một lỗi vào mã để xem `assert_eq!` trông như thế nào khi bài kiểm thử thất bại. Thay đổi phần triển khai hàm `add_two` để thay vào đó cộng `3`:

```rust,not_desired_behavior,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-04-bug-in-add-two/src/lib.rs:here}}
```

Chạy lại các bài kiểm thử:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-04-bug-in-add-two/output.txt}}
```

Bài kiểm thử đã phát hiện ra lỗi! Bài kiểm thử `tests::it_adds_two` thất bại, và thông báo cho biết xác nhận nào đã thất bại là `left == right`, cũng như các giá trị `left` và `right`. Thông báo này giúp chúng ta bắt đầu gỡ lỗi: Đối số `left`, nơi chúng ta lưu kết quả của lời gọi `add_two(2)`, có giá trị là `5`, còn đối số `right` có giá trị là `4`. Bạn có thể hình dung điều này sẽ đặc biệt hữu ích khi chúng ta có nhiều bài kiểm thử.

Lưu ý rằng trong một số ngôn ngữ và test framework, các tham số của hàm xác nhận bằng nhau được gọi là `expected` và `actual`, và thứ tự chỉ định đối số rất quan trọng. Tuy nhiên, trong Rust, chúng được gọi là `left` và `right`, và thứ tự chỉ định giá trị mà chúng ta mong đợi với giá trị mà mã tạo ra không quan trọng. Chúng ta có thể viết xác nhận trong bài kiểm thử này thành `assert_eq!(4, result)`, và thông báo lỗi nhận được vẫn như nhau, hiển thị `` assertion `left == right` failed ``.

Macro `assert_ne!` sẽ vượt qua nếu hai giá trị chúng ta truyền vào không bằng nhau và sẽ thất bại nếu chúng bằng nhau. Macro này hữu ích nhất trong những trường hợp chúng ta không chắc giá trị _sẽ_ là gì, nhưng biết chắc giá trị _không nên_ là gì. Ví dụ, nếu chúng ta đang kiểm thử một hàm chắc chắn sẽ thay đổi đầu vào theo cách nào đó, nhưng cách thay đổi phụ thuộc vào ngày trong tuần chúng ta chạy bài kiểm thử, điều tốt nhất để xác nhận có thể là đầu ra của hàm không bằng đầu vào.

Bên dưới, các macro `assert_eq!` và `assert_ne!` lần lượt dùng các toán tử `==` và `!=`. Khi các xác nhận thất bại, những macro này in các đối số bằng định dạng debug, nghĩa là các giá trị được so sánh phải cài đặt các trait `PartialEq` và `Debug`. Tất cả kiểu nguyên thủy và hầu hết các kiểu trong thư viện chuẩn đều cài đặt những trait này. Với struct và enum do bạn tự định nghĩa, bạn cần cài đặt `PartialEq` để xác nhận các kiểu đó bằng nhau. Bạn cũng cần cài đặt `Debug` để in các giá trị khi xác nhận thất bại. Vì cả hai trait đều là trait có thể derive, như đã đề cập trong Listing 5-12 ở Chapter 5, việc này thường đơn giản như thêm annotation `#[derive(PartialEq, Debug)]` vào định nghĩa struct hoặc enum. Xem Appendix C, [“Các trait có thể derive,”][derivable-traits]<!-- ignore --> để biết thêm chi tiết về các trait này và những trait có thể derive khác.

### Thêm thông báo lỗi tùy chỉnh

Bạn cũng có thể thêm thông báo tùy chỉnh để in cùng thông báo lỗi bằng cách truyền các đối số tùy chọn cho các macro `assert!`, `assert_eq!` và `assert_ne!`. Mọi đối số được chỉ định sau các đối số bắt buộc sẽ được chuyển tiếp cho macro `format!` (được thảo luận trong [“Nối chuỗi bằng `+` hoặc
`format!`”][concatenating]<!--
ignore --> ở Chapter 8), nên bạn có thể truyền một chuỗi định dạng chứa các placeholder `{}` cùng những giá trị tương ứng. Thông báo tùy chỉnh hữu ích để ghi lại ý nghĩa của một xác nhận; khi bài kiểm thử thất bại, bạn sẽ hiểu rõ hơn vấn đề nằm ở đâu trong mã.

Ví dụ, giả sử chúng ta có một hàm chào mọi người bằng tên và muốn kiểm thử xem tên truyền vào hàm có xuất hiện trong đầu ra hay không:

<span class="filename">Tên tệp: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-05-greeter/src/lib.rs}}
```

Các yêu cầu cho chương trình này vẫn chưa được thống nhất, và chúng ta khá chắc phần văn bản `Hello` ở đầu lời chào sẽ thay đổi. Chúng ta quyết định không muốn phải cập nhật bài kiểm thử mỗi khi yêu cầu thay đổi, nên thay vì kiểm tra xem kết quả trả về từ hàm `greeting` có bằng chính xác giá trị mong đợi hay không, chúng ta chỉ xác nhận rằng đầu ra có chứa văn bản của tham số đầu vào.

Bây giờ hãy đưa một lỗi vào mã bằng cách sửa `greeting` để loại trừ `name`, nhằm xem lỗi kiểm thử mặc định trông như thế nào:

```rust,not_desired_behavior,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-06-greeter-with-bug/src/lib.rs:here}}
```

Chạy bài kiểm thử này sẽ cho kết quả sau:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-06-greeter-with-bug/output.txt}}
```

Kết quả này chỉ cho biết xác nhận thất bại và dòng chứa xác nhận. Thông báo lỗi hữu ích hơn sẽ in ra giá trị từ hàm `greeting`. Hãy thêm thông báo lỗi tùy chỉnh gồm một chuỗi định dạng với placeholder được điền bằng giá trị thực tế mà chúng ta nhận được từ hàm `greeting`:

```rust,ignore
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-07-custom-failure-message/src/lib.rs:here}}
```

Bây giờ, khi chạy bài kiểm thử, chúng ta sẽ nhận được thông báo lỗi đầy đủ thông tin hơn:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-07-custom-failure-message/output.txt}}
```

Chúng ta có thể thấy giá trị thực tế nhận được trong kết quả kiểm thử, nhờ đó sẽ dễ gỡ lỗi để tìm hiểu điều gì đã xảy ra thay vì điều chúng ta mong đợi sẽ xảy ra.

### Kiểm tra panic với `should_panic`

Ngoài việc kiểm tra giá trị trả về, điều quan trọng là phải kiểm tra xem mã có xử lý các tình huống lỗi như mong đợi hay không. Ví dụ, hãy xem xét kiểu `Guess` mà chúng ta đã tạo trong Chapter 9, Listing 9-13. Các mã khác sử dụng `Guess` dựa vào cam kết rằng các instance `Guess` chỉ chứa giá trị từ 1 đến 100. Chúng ta có thể viết một bài kiểm thử để đảm bảo rằng việc cố tạo instance `Guess` bằng giá trị nằm ngoài phạm vi đó sẽ gây panic.

Chúng ta thực hiện việc này bằng cách thêm attribute `should_panic` vào hàm kiểm thử. Bài kiểm thử sẽ vượt qua nếu mã bên trong hàm gây panic; bài kiểm thử sẽ thất bại nếu mã bên trong hàm không gây panic.

Listing 11-8 cho thấy một bài kiểm thử xác nhận các tình huống lỗi của `Guess::new` xảy ra đúng như mong đợi.

<Listing number="11-8" file-name="src/lib.rs" caption="Testing that a condition will cause a `panic!`">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-08/src/lib.rs}}
```

</Listing>

Chúng ta đặt attribute `#[should_panic]` sau attribute `#[test]` và trước hàm kiểm thử mà nó áp dụng. Hãy xem kết quả khi bài kiểm thử này vượt qua:

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-08/output.txt}}
```

Trông ổn rồi! Bây giờ hãy đưa một lỗi vào mã bằng cách xóa điều kiện khiến hàm `new` gây panic nếu giá trị lớn hơn 100:

```rust,not_desired_behavior,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-08-guess-with-bug/src/lib.rs:here}}
```

Khi chạy bài kiểm thử trong Listing 11-8, nó sẽ thất bại:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-08-guess-with-bug/output.txt}}
```

Trong trường hợp này, chúng ta không nhận được thông báo hữu ích lắm, nhưng khi xem hàm test, ta thấy hàm được chú thích bằng `#[should_panic]`. Lỗi nhận được có nghĩa là đoạn mã trong hàm test không gây ra panic.

Các test sử dụng `should_panic` có thể không chính xác. Một test `should_panic` vẫn sẽ vượt qua ngay cả khi test panic vì một lý do khác với lý do chúng ta mong đợi. Để làm cho các test `should_panic` chính xác hơn, ta có thể thêm tham số `expected` tùy chọn vào attribute `should_panic`. Test harness sẽ đảm bảo thông báo lỗi chứa văn bản đã cung cấp. Ví dụ, hãy xem đoạn mã đã chỉnh sửa cho `Guess` trong Listing 11-9, trong đó hàm `new` panic với các thông báo khác nhau tùy thuộc vào việc giá trị quá nhỏ hay quá lớn.

<Listing number="11-9" file-name="src/lib.rs" caption="Testing for a `panic!` with a panic message containing a specified substring">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-09/src/lib.rs:here}}
```

</Listing>

Test này sẽ vượt qua vì giá trị chúng ta đặt trong tham số `expected` của attribute `should_panic` là một chuỗi con của thông báo mà hàm `Guess::new` panic. Ta có thể chỉ định toàn bộ thông báo panic mà mình mong đợi; trong trường hợp này, thông báo đó sẽ là `Guess value must be less than or equal to
100, got 200`. Bạn chọn chỉ định nội dung nào tùy thuộc vào mức độ thông báo panic là duy nhất hay thay đổi, cũng như mức độ chính xác bạn muốn test đạt được. Trong trường hợp này, một chuỗi con của thông báo panic là đủ để đảm bảo rằng đoạn mã trong hàm test thực thi trường hợp `else if value > 100`.

Để xem điều gì xảy ra khi một test `should_panic` có thông báo `expected` không vượt qua, hãy thử tạo lỗi trong mã một lần nữa bằng cách hoán đổi phần thân của các khối `if value < 1` và `else if value > 100`:

```rust,ignore,not_desired_behavior
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-09-guess-with-panic-msg-bug/src/lib.rs:here}}
```

Lần này, khi chạy test `should_panic`, test sẽ thất bại:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-09-guess-with-panic-msg-bug/output.txt}}
```

Thông báo lỗi cho biết test này đúng là đã panic như chúng ta mong đợi, nhưng thông báo panic không chứa chuỗi mong đợi `less than or equal
to 100`. The panic message that we did get in this case was `Guess value must
be greater than or equal to 1, got 200`. Giờ thì chúng ta có thể bắt đầu tìm xem lỗi nằm ở đâu!

### Sử dụng `Result<T, E>` trong Test

Cho đến nay, tất cả test của chúng ta đều panic khi thất bại. Ta cũng có thể viết các test sử dụng `Result<T, E>`! Đây là test trong Listing 11-1 được viết lại để sử dụng `Result<T,
E>` and return an `Err` thay vì panic:

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-10-result-in-tests/src/lib.rs:here}}
```

Hàm `it_works` hiện có kiểu trả về `Result<(), String>`. Trong phần thân hàm, thay vì gọi macro `assert_eq!`, ta trả về `Ok(())` khi test vượt qua và trả về một `Err` chứa `String` khi test thất bại.

Viết test để chúng trả về `Result<T, E>` cho phép bạn sử dụng toán tử dấu hỏi trong phần thân test. Đây có thể là cách tiện lợi để viết các test cần thất bại nếu bất kỳ thao tác nào bên trong trả về một biến thể `Err`.

Bạn không thể dùng annotation `#[should_panic]` cho các test sử dụng biến thể `Result<T,
E>`. To assert that an operation returns an `, _đừng_ dùng toán tử dấu hỏi trên giá trị `Result<T, E>`. Thay vào đó, hãy dùng `assert!(value.is_err())`.

Giờ đây khi đã biết một số cách viết test, hãy cùng tìm hiểu điều gì xảy ra khi chạy test và khám phá các tùy chọn khác nhau mà ta có thể dùng với `cargo
test`.

[concatenating]: ch08-02-strings.html#concatenating-with--or-format
[bench]: ../unstable-book/library-features/test.html
[ignoring]: ch11-02-running-tests.html#ignoring-tests-unless-specifically-requested
[subset]: ch11-02-running-tests.html#running-a-subset-of-tests-by-name
[controlling-how-tests-are-run]: ch11-02-running-tests.html#controlling-how-tests-are-run
[derivable-traits]: appendix-03-derivable-traits.html
[doc-comments]: ch14-02-publishing-to-crates-io.html#documentation-comments-as-tests
[paths-for-referring-to-an-item-in-the-module-tree]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html