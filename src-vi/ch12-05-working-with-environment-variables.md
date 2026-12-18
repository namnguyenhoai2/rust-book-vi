## Làm việc với biến môi trường

Chúng ta sẽ cải tiến binary `minigrep` bằng cách bổ sung một tính năng: tùy chọn tìm kiếm không phân biệt chữ hoa chữ thường mà người dùng có thể bật thông qua biến môi trường. Chúng ta có thể biến tính năng này thành một tùy chọn dòng lệnh và yêu cầu người dùng nhập tùy chọn đó mỗi lần muốn áp dụng. Nhưng thay vào đó, nếu biến tính năng này thành một biến môi trường, chúng ta sẽ cho phép người dùng chỉ cần đặt biến môi trường một lần để mọi lượt tìm kiếm trong phiên terminal đó đều không phân biệt chữ hoa chữ thường.

<!-- Old headings. Do not remove or links may break. -->
<a id="writing-a-failing-test-for-the-case-insensitive-search-function"></a>

### Viết kiểm thử thất bại cho tìm kiếm không phân biệt chữ hoa chữ thường

Trước tiên, chúng ta thêm một hàm `search_case_insensitive` mới vào thư viện `minigrep`, hàm này sẽ được gọi khi biến môi trường có giá trị. Chúng ta sẽ tiếp tục làm theo quy trình TDD, vì vậy bước đầu tiên vẫn là viết một kiểm thử thất bại. Chúng ta sẽ thêm một kiểm thử mới cho hàm `search_case_insensitive` mới và đổi tên kiểm thử cũ từ `one_result` thành `case_sensitive` để làm rõ điểm khác nhau giữa hai kiểm thử, như trong Listing 12-20.

<Listing number="12-20" file-name="src/lib.rs" caption="Adding a new failing test for the case-insensitive function we’re about to add">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-20/src/lib.rs:here}}
```

</Listing>

Lưu ý rằng chúng ta cũng đã chỉnh sửa `contents` của kiểm thử cũ. Chúng ta đã thêm một dòng mới có nội dung `"Duct tape."`, trong đó có chữ _D_ viết hoa, nên dòng này không khớp với truy vấn `"duct"` khi tìm kiếm phân biệt chữ hoa chữ thường. Thay đổi kiểm thử cũ theo cách này giúp đảm bảo rằng chúng ta không vô tình làm hỏng chức năng tìm kiếm phân biệt chữ hoa chữ thường đã triển khai. Kiểm thử này phải vượt qua ngay bây giờ và tiếp tục vượt qua trong khi chúng ta làm việc với chức năng tìm kiếm không phân biệt chữ hoa chữ thường.

Kiểm thử mới cho tìm kiếm không phân biệt chữ hoa chữ thường dùng `"rUsT"` làm truy vấn. Trong hàm `search_case_insensitive` mà chúng ta sắp thêm, truy vấn `"rUsT"` sẽ khớp với dòng chứa `"Rust:"` có chữ _R_ viết hoa và khớp với dòng `"Trust me."` dù cả hai đều có cách viết hoa khác với truy vấn. Đây là kiểm thử thất bại của chúng ta; kiểm thử sẽ không biên dịch được vì chúng ta chưa định nghĩa hàm `search_case_insensitive`. Bạn có thể thêm một phần triển khai khung luôn trả về một vector rỗng, tương tự như cách chúng ta đã làm với hàm `search` trong Listing 12-16, để thấy kiểm thử biên dịch rồi thất bại.

### Triển khai hàm `search_case_insensitive`

Hàm `search_case_insensitive` trong Listing 12-21 gần như giống hệt hàm `search`. Điểm khác biệt duy nhất là chúng ta sẽ chuyển `query` và từng `line` thành chữ thường để dù các đối số đầu vào được viết hoa hay viết thường thế nào, chúng vẫn có cùng cách viết hoa khi chúng ta kiểm tra xem dòng có chứa truy vấn hay không.

<Listing number="12-21" file-name="src/lib.rs" caption="Defining the `search_case_insensitive` function to lowercase the query and the line before comparing them">

```rust,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-21/src/lib.rs:here}}
```

</Listing>

Trước tiên, chúng ta chuyển chuỗi `query` thành chữ thường và lưu vào một biến mới cùng tên, che khuất biến `query` ban đầu. Gọi `to_lowercase` trên truy vấn là cần thiết để dù truy vấn của người dùng là `"rust"`, `"RUST"`, `"Rust"` hay `"rUsT"`, chúng ta đều xử lý truy vấn như thể nó là `"rust"` và không phân biệt chữ hoa chữ thường. Mặc dù `to_lowercase` xử lý được Unicode cơ bản, nhưng kết quả sẽ không chính xác tuyệt đối. Nếu đang viết một ứng dụng thực tế, chúng ta sẽ cần làm thêm một chút ở đây. Tuy nhiên, phần này nói về biến môi trường chứ không phải Unicode, nên chúng ta sẽ dừng ở đây.

Lưu ý rằng `query` hiện là một `String` thay vì một string slice, vì gọi `to_lowercase` sẽ tạo dữ liệu mới thay vì tham chiếu đến dữ liệu hiện có. Ví dụ, giả sử truy vấn là `"rUsT"`: string slice đó không chứa chữ thường `u` hay `t` để chúng ta sử dụng, vì vậy chúng ta phải cấp phát một `String` mới chứa `"rust"`. Khi truyền `query` làm đối số cho phương thức `contains`, giờ đây chúng ta cần thêm dấu và vì chữ ký của `contains` được định nghĩa để nhận một string slice.

Tiếp theo, chúng ta gọi `to_lowercase` trên từng `line` để chuyển tất cả ký tự thành chữ thường. Giờ đây, khi đã chuyển `line` và `query` thành chữ thường, chúng ta sẽ tìm thấy kết quả khớp bất kể truy vấn được viết hoa hay viết thường thế nào.

Hãy xem phần triển khai này có vượt qua các kiểm thử không:

```console
{{#include ../listings/ch12-an-io-project/listing-12-21/output.txt}}
```

Tuyệt! Các kiểm thử đã vượt qua. Giờ hãy gọi hàm `search_case_insensitive` mới từ hàm `run`. Trước tiên, chúng ta sẽ thêm một tùy chọn cấu hình vào struct `Config` để chuyển đổi giữa tìm kiếm phân biệt và không phân biệt chữ hoa chữ thường. Việc thêm trường này sẽ gây ra lỗi compiler vì hiện chúng ta chưa khởi tạo trường này ở bất kỳ đâu:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-22/src/main.rs:here}}
```

Chúng ta đã thêm trường `ignore_case` có kiểu Boolean. Tiếp theo, chúng ta cần hàm `run` kiểm tra giá trị của trường `ignore_case` và dùng giá trị đó để quyết định gọi hàm `search` hay hàm `search_case_insensitive`, như trong Listing 12-22. Đoạn mã này vẫn chưa biên dịch được.

<Listing number="12-22" file-name="src/main.rs" caption="Calling either `search` or `search_case_insensitive` based on the value in `config.ignore_case`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-22/src/main.rs:there}}
```

</Listing>

Cuối cùng, chúng ta cần kiểm tra biến môi trường. Các hàm làm việc với biến môi trường nằm trong module `env` của thư viện chuẩn, module này đã nằm trong phạm vi sử dụng ở đầu tệp _src/main.rs_. Chúng ta sẽ dùng hàm `var` từ module `env` để kiểm tra xem biến môi trường có tên `IGNORE_CASE` đã được đặt giá trị nào chưa, như trong Listing 12-23.

<Listing number="12-23" file-name="src/main.rs" caption="Checking for any value in an environment variable named `IGNORE_CASE`">

```rust,ignore,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-23/src/main.rs:here}}
```

</Listing>

Ở đây, chúng ta tạo một biến mới, `ignore_case`. Để gán giá trị cho biến này, chúng ta gọi hàm `env::var` và truyền tên biến môi trường `IGNORE_CASE` cho hàm. Hàm `env::var` trả về một `Result`; nếu biến môi trường được đặt bất kỳ giá trị nào, kết quả sẽ là biến thể `Ok` thành công, chứa giá trị của biến môi trường. Nếu biến môi trường chưa được đặt, hàm sẽ trả về biến thể `Err`.

Chúng ta dùng phương thức `is_ok` trên `Result` để kiểm tra xem biến môi trường đã được đặt chưa. Nếu đã đặt, chương trình sẽ thực hiện tìm kiếm không phân biệt chữ hoa chữ thường. Nếu biến môi trường `IGNORE_CASE` chưa được đặt giá trị nào, `is_ok` sẽ trả về `false` và chương trình sẽ thực hiện tìm kiếm phân biệt chữ hoa chữ thường. Chúng ta không quan tâm đến _giá trị_ của biến môi trường, mà chỉ quan tâm biến đó đã được đặt hay chưa, vì vậy chúng ta kiểm tra `is_ok` thay vì dùng `unwrap`, `expect` hoặc bất kỳ phương thức nào khác mà chúng ta đã tìm hiểu trên `Result`.

Chúng ta truyền giá trị trong biến `ignore_case` vào thực thể `Config` để hàm `run` có thể đọc giá trị đó và quyết định gọi `search_case_insensitive` hay `search`, như chúng ta đã triển khai trong Listing 12-22.

Hãy thử xem! Trước tiên, chúng ta chạy chương trình khi chưa đặt biến môi trường, với truy vấn `to`, truy vấn này sẽ khớp với mọi dòng có chứa từ _to_ viết toàn bộ bằng chữ thường:

```console
{{#include ../listings/ch12-an-io-project/listing-12-23/output.txt}}
```

Có vẻ như chương trình vẫn hoạt động! Giờ hãy chạy chương trình với `IGNORE_CASE` được đặt thành `1`, nhưng vẫn dùng cùng truy vấn `to`:

```console
$ IGNORE_CASE=1 cargo run -- to poem.txt
```

Nếu bạn dùng PowerShell, bạn cần đặt biến môi trường và chạy chương trình bằng hai lệnh riêng:

```console
PS> $Env:IGNORE_CASE=1; cargo run -- to poem.txt
```

Thao tác này sẽ giữ nguyên giá trị của `IGNORE_CASE` trong phần còn lại của phiên shell. Bạn có thể xóa biến này bằng cmdlet `Remove-Item`:

```console
PS> Remove-Item Env:IGNORE_CASE
```

Chúng ta sẽ nhận được những dòng có chứa _to_ và có thể có chữ viết hoa:

<!-- manual-regeneration
cd listings/ch12-an-io-project/listing-12-23
IGNORE_CASE=1 cargo run -- to poem.txt
can't extract because of the environment variable
-->

```console
Are you nobody, too?
How dreary to be somebody!
To tell your name the livelong day
To an admiring bog!
```

Tuyệt vời, chúng ta cũng nhận được các dòng có chứa _To_! Giờ chương trình `minigrep` của chúng ta có thể tìm kiếm không phân biệt chữ hoa chữ thường, với chế độ này được điều khiển bằng biến môi trường. Giờ bạn đã biết cách quản lý các tùy chọn được thiết lập bằng đối số dòng lệnh hoặc biến môi trường.

Một số chương trình cho phép dùng _cả_ đối số lẫn biến môi trường để thiết lập cùng một cấu hình. Trong những trường hợp đó, chương trình sẽ quy định cái nào được ưu tiên. Để tự thực hành thêm, hãy thử điều khiển việc phân biệt chữ hoa chữ thường bằng đối số dòng lệnh hoặc biến môi trường. Hãy quyết định xem đối số dòng lệnh hay biến môi trường nên được ưu tiên nếu chương trình được chạy với một thiết lập tìm kiếm phân biệt chữ hoa chữ thường và một thiết lập bỏ qua khác biệt chữ hoa chữ thường.

Module `std::env` có nhiều tính năng hữu ích khác để làm việc với biến môi trường. Hãy xem tài liệu của module để biết các tính năng hiện có.