<!-- Tiêu đề cũ. Đừng xóa, nếu không liên kết có thể bị hỏng. -->
<a id="developing-the-librarys-functionality-with-test-driven-development"></a>

## Thêm chức năng bằng phương pháp phát triển hướng kiểm thử

Giờ đây, khi logic tìm kiếm trong _src/lib.rs_ đã được tách khỏi hàm `main`,
việc viết kiểm thử cho chức năng cốt lõi của mã nguồn trở nên dễ dàng hơn nhiều.
Chúng ta có thể gọi trực tiếp các hàm với nhiều đối số khác nhau và kiểm tra giá trị
trả về mà không cần gọi tệp nhị phân từ dòng lệnh.

Trong phần này, chúng ta sẽ thêm logic tìm kiếm vào chương trình `minigrep` bằng
quy trình phát triển hướng kiểm thử (test-driven development, TDD) với các bước sau:

1. Viết một kiểm thử thất bại rồi chạy để đảm bảo nó thất bại vì lý do bạn
   mong đợi.
2. Chỉ viết hoặc sửa vừa đủ mã để kiểm thử mới vượt qua.
3. Tái cấu trúc đoạn mã vừa thêm hoặc sửa, đồng thời đảm bảo các kiểm thử vẫn
   vượt qua.
4. Lặp lại từ bước 1!

Dù chỉ là một trong nhiều cách viết phần mềm, TDD có thể giúp định hướng thiết kế
mã. Viết kiểm thử trước khi viết mã để kiểm thử vượt qua giúp duy trì độ bao phủ
kiểm thử cao trong suốt quá trình.

Chúng ta sẽ dùng phương pháp phát triển hướng kiểm thử để triển khai chức năng
thực hiện tìm kiếm chuỗi truy vấn trong nội dung tệp và tạo danh sách các dòng
khớp với truy vấn. Chúng ta sẽ thêm chức năng này trong một hàm có tên
`search`.

### Viết kiểm thử thất bại

Trong _src/lib.rs_, chúng ta sẽ thêm một mô-đun `tests` có hàm kiểm thử, như đã làm trong
[Chương 11][ch11-anatomy]<!-- ignore -->. Hàm kiểm thử xác định hành vi mà chúng ta muốn
hàm `search` có: hàm nhận một truy vấn và văn bản cần tìm kiếm, rồi chỉ trả về
những dòng trong văn bản có chứa truy vấn. Danh sách 12-15 trình bày kiểm thử này.

<Listing number="12-15" file-name="src/lib.rs" caption="Creating a failing test for the `search` function for the functionality we wish we had">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-15/src/lib.rs:here}}
```

</Listing>

Kiểm thử này tìm chuỗi `"duct"`. Văn bản cần tìm kiếm gồm ba dòng, trong đó
chỉ có một dòng chứa `"duct"` (lưu ý rằng dấu gạch chéo ngược sau dấu ngoặc kép mở đầu
báo cho Rust biết không thêm ký tự xuống dòng vào đầu nội dung của string literal này).
Chúng ta khẳng định rằng giá trị trả về từ hàm `search` chỉ chứa dòng như mong đợi.

Nếu chạy kiểm thử này, hiện tại nó sẽ thất bại vì macro `unimplemented!` gây panic với
thông báo “not implemented”. Theo các nguyên tắc TDD, chúng ta sẽ thực hiện một
bước nhỏ: chỉ thêm lượng mã vừa đủ để khi gọi hàm, kiểm thử không bị panic.
Ta định nghĩa hàm `search` sao cho luôn trả về một vector rỗng, như minh họa trong
Danh sách 12-16. Khi đó, kiểm thử sẽ biên dịch và thất bại vì vector rỗng không
khớp với vector chứa dòng `"safe,
fast, productive."`.

<Listing number="12-16" file-name="src/lib.rs" caption="Defining just enough of the `search` function so that calling it won’t panic">

```rust,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-16/src/lib.rs:here}}
```

</Listing>

Giờ hãy cùng tìm hiểu vì sao cần định nghĩa rõ ràng lifetime `'a` trong
chữ ký của `search` và dùng lifetime đó với đối số `contents` cũng như
giá trị trả về. Hãy nhớ lại [Chương 10][ch10-lifetimes]<!-- ignore -->: các tham số lifetime
chỉ rõ lifetime của đối số nào gắn với lifetime của giá trị trả về. Trong trường
hợp này, chúng ta cho biết vector được trả về phải chứa các string slice tham
chiếu đến các lát cắt của đối số `contents` (thay vì đối số `query`).

Nói cách khác, chúng ta cho Rust biết dữ liệu do hàm `search` trả về sẽ tồn tại
lâu bằng dữ liệu được truyền vào hàm `search` trong đối số `contents`. Điều này
rất quan trọng! Dữ liệu mà một slice tham chiếu đến cần phải hợp lệ thì tham
chiếu mới hợp lệ; nếu compiler cho rằng chúng ta tạo string slice từ `query`
thay vì `contents`, nó sẽ kiểm tra tính an toàn không chính xác.

Nếu quên các chú thích lifetime và thử biên dịch hàm này, chúng ta sẽ gặp lỗi sau:

```console
{{#include ../listings/ch12-an-io-project/output-only-02-missing-lifetimes/output.txt}}
```

Rust không thể biết trong hai tham số, tham số nào cần dùng cho đầu ra, nên chúng
ta phải chỉ rõ điều đó. Lưu ý rằng phần trợ giúp gợi ý chỉ định cùng một tham số
lifetime cho mọi tham số và kiểu đầu ra, nhưng gợi ý này không đúng! Vì
`contents` là tham số chứa toàn bộ văn bản và chúng ta muốn trả về những phần của
văn bản khớp với truy vấn, nên ta biết chỉ có `contents` mới nên được gắn với giá
trị trả về bằng cú pháp lifetime.

Các ngôn ngữ lập trình khác không yêu cầu bạn gắn đối số với giá trị trả về
trong chữ ký, nhưng theo thời gian, bạn sẽ thấy cách làm này dễ hơn. Bạn có thể
so sánh ví dụ này với các ví dụ trong phần [“Xác thực tham chiếu bằng
lifetime”][validating-references-with-lifetimes]<!-- ignore --> ở Chương 10.

### Viết mã để kiểm thử vượt qua

Hiện tại, kiểm thử thất bại vì chúng ta luôn trả về một vector rỗng. Để khắc
phục điều đó và triển khai `search`, chương trình cần thực hiện các bước sau:

1. Lặp qua từng dòng trong nội dung.
2. Kiểm tra xem dòng đó có chứa chuỗi truy vấn hay không.
3. Nếu có, thêm dòng đó vào danh sách giá trị sẽ trả về.
4. Nếu không, không làm gì cả.
5. Trả về danh sách kết quả khớp.

Hãy cùng thực hiện từng bước, bắt đầu bằng việc lặp qua các dòng.

#### Lặp qua các dòng bằng phương thức `lines`

Rust có một phương thức hữu ích để lặp qua từng dòng của chuỗi, với tên gọi
thuận tiện là `lines`, hoạt động như minh họa trong Danh sách 12-17. Lưu ý rằng
đoạn mã này vẫn chưa biên dịch được.

<Listing number="12-17" file-name="src/lib.rs" caption="Iterating through each line in `contents`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-17/src/lib.rs:here}}
```

</Listing>

Phương thức `lines` trả về một iterator. Chúng ta sẽ tìm hiểu sâu về iterator ở
[Chương 13][ch13-iterators]<!-- ignore -->. Nhưng hãy nhớ rằng bạn đã thấy cách dùng
iterator này trong [Danh sách 3-5][ch3-iter]<!-- ignore -->, khi chúng ta dùng vòng lặp
`for` cùng với iterator để chạy một đoạn mã trên từng mục trong một tập hợp.

#### Tìm truy vấn trên từng dòng

Tiếp theo, chúng ta sẽ kiểm tra xem dòng hiện tại có chứa chuỗi truy vấn hay
không. May mắn là chuỗi có một phương thức hữu ích tên là `contains` để thực hiện
việc này! Thêm lời gọi phương thức `contains` vào hàm `search`, như minh họa
trong Danh sách 12-18. Lưu ý rằng đoạn mã này vẫn chưa biên dịch được.

<Listing number="12-18" file-name="src/lib.rs" caption="Adding functionality to see whether the line contains the string in `query`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-18/src/lib.rs:here}}
```

</Listing>

Hiện tại, chúng ta đang từng bước xây dựng chức năng. Để mã biên dịch được,
chúng ta cần trả về một giá trị từ thân hàm như đã nêu trong chữ ký hàm.

#### Lưu các dòng khớp

Để hoàn thiện hàm này, chúng ta cần một cách lưu các dòng khớp muốn trả về. Để
làm việc đó, chúng ta có thể tạo một vector mutable trước vòng lặp `for` và
gọi phương thức `push` để lưu một `line` vào vector. Sau vòng lặp
`for`, chúng ta trả về vector, như minh họa trong Danh sách 12-19.

<Listing number="12-19" file-name="src/lib.rs" caption="Storing the lines that match so that we can return them">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-19/src/lib.rs:here}}
```

</Listing>

Giờ đây, hàm `search` sẽ chỉ trả về những dòng có chứa `query`, và kiểm thử
của chúng ta sẽ vượt qua. Hãy chạy kiểm thử:

```console
{{#include ../listings/ch12-an-io-project/listing-12-19/output.txt}}
```

Kiểm thử đã vượt qua, vậy là chúng ta biết mã hoạt động!

Đến đây, chúng ta có thể cân nhắc các cơ hội tái cấu trúc phần triển khai hàm tìm
kiếm, đồng thời đảm bảo các kiểm thử vẫn vượt qua để duy trì chức năng hiện có.
Mã trong hàm tìm kiếm không quá tệ, nhưng chưa tận dụng một số tính năng hữu ích
của iterator. Chúng ta sẽ quay lại ví dụ này ở [Chương 13][ch13-iterators]<!-- ignore -->,
nơi sẽ tìm hiểu sâu về iterator và xem cách cải thiện đoạn mã.

Giờ đây, toàn bộ chương trình sẽ hoạt động! Hãy thử chạy chương trình, trước tiên
với một từ sẽ trả về chính xác một dòng trong bài thơ của Emily Dickinson:
_frog_.

```console
{{#include ../listings/ch12-an-io-project/no-listing-02-using-search-in-run/output.txt}}
```

Hay đấy! Giờ hãy thử một từ khớp với nhiều dòng, chẳng hạn như _body_:

```console
{{#include ../listings/ch12-an-io-project/output-only-03-multiple-matches/output.txt}}
```

Cuối cùng, hãy đảm bảo rằng chúng ta không nhận được dòng nào khi tìm một từ
không xuất hiện ở đâu trong bài thơ, chẳng hạn như _monomorphization_:

```console
{{#include ../listings/ch12-an-io-project/output-only-04-no-matches/output.txt}}
```

Tuyệt vời! Chúng ta đã xây dựng phiên bản thu nhỏ của một công cụ kinh điển và
học được nhiều điều về cách cấu trúc ứng dụng. Chúng ta cũng đã tìm hiểu đôi
chút về nhập và xuất tệp, lifetime, kiểm thử và phân tích cú pháp dòng lệnh.

Để hoàn thiện dự án này, chúng ta sẽ trình bày ngắn gọn cách làm việc với biến
môi trường và cách in ra standard error; cả hai đều hữu ích khi viết chương
trình dòng lệnh.

[validating-references-with-lifetimes]: ch10-03-lifetime-syntax.html#validating-references-with-lifetimes
[ch11-anatomy]: ch11-01-writing-tests.html#the-anatomy-of-a-test-function
[ch10-lifetimes]: ch10-03-lifetime-syntax.html
[ch3-iter]: ch03-05-control-flow.html#looping-through-a-collection-with-for
[ch13-iterators]: ch13-02-iterators.html