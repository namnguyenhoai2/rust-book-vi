## Kiểm soát cách chạy các bài kiểm thử

Cũng như `cargo run` biên dịch mã của bạn rồi chạy tệp nhị phân thu được,
`cargo test` biên dịch mã của bạn ở chế độ kiểm thử rồi chạy tệp nhị phân kiểm thử
thu được. Theo mặc định, tệp nhị phân do `cargo test` tạo ra sẽ chạy
tất cả bài kiểm thử song song và thu thập đầu ra được tạo trong quá trình chạy,
ngăn đầu ra hiển thị để bạn dễ đọc hơn phần đầu ra liên quan đến kết quả kiểm thử.
Tuy nhiên, bạn có thể chỉ định các tùy chọn dòng lệnh để thay đổi hành vi mặc định này.

Một số tùy chọn dòng lệnh được truyền cho `cargo test`, còn một số được truyền cho tệp nhị phân kiểm thử thu được. Để phân tách hai loại đối số này, bạn liệt kê các đối số
được truyền cho `cargo test`, tiếp theo là dấu phân cách `--`, rồi đến các đối số được truyền cho
tệp nhị phân kiểm thử. Chạy `cargo test --help` sẽ hiển thị các tùy chọn bạn có thể dùng
với `cargo test`, còn chạy `cargo test -- --help` sẽ hiển thị các tùy chọn bạn
có thể dùng sau dấu phân cách. Các tùy chọn này cũng được ghi lại trong [phần “Tests”
của _The `rustc` Book_][tests].

[tests]: https://doc.rust-lang.org/rustc/tests/index.html

### Chạy kiểm thử song song hoặc lần lượt

Khi chạy nhiều bài kiểm thử, theo mặc định, chúng sẽ chạy song song bằng các thread,
nghĩa là hoàn tất nhanh hơn và bạn nhận được phản hồi sớm hơn. Vì
các bài kiểm thử chạy cùng lúc, bạn phải đảm bảo chúng không phụ thuộc vào nhau
hoặc vào bất kỳ trạng thái dùng chung nào, bao gồm môi trường dùng chung,
chẳng hạn như thư mục làm việc hiện tại hoặc các biến môi trường.

Ví dụ, giả sử mỗi bài kiểm thử chạy một đoạn mã tạo một tệp trên đĩa
có tên _test-output.txt_ và ghi một số dữ liệu vào tệp đó. Sau đó, mỗi bài kiểm thử
đọc dữ liệu trong tệp và xác nhận rằng tệp chứa một giá trị cụ thể, khác nhau ở mỗi bài kiểm thử.
Vì các bài kiểm thử chạy cùng lúc, một bài có thể ghi đè tệp trong khoảng thời gian
bài khác đang ghi và đọc tệp. Khi đó, bài kiểm thử thứ hai sẽ thất bại, không phải vì
mã không chính xác mà vì các bài kiểm thử đã ảnh hưởng lẫn nhau khi chạy song song.
Một giải pháp là đảm bảo mỗi bài kiểm thử ghi vào một tệp khác nhau; giải pháp khác
là chạy các bài kiểm thử lần lượt.

Nếu không muốn chạy các bài kiểm thử song song hoặc muốn kiểm soát chi tiết hơn
số thread được dùng, bạn có thể truyền cờ `--test-threads`
và số thread muốn dùng cho tệp nhị phân kiểm thử. Hãy xem ví dụ sau:

```console
$ cargo test -- --test-threads=1
```

Chúng ta đặt số thread kiểm thử thành `1`, để chương trình không sử dụng
tính song song. Chạy kiểm thử bằng một thread sẽ mất nhiều thời gian hơn chạy
song song, nhưng các bài kiểm thử sẽ không ảnh hưởng lẫn nhau nếu chúng dùng chung trạng thái.

### Hiển thị đầu ra của hàm

Theo mặc định, nếu một bài kiểm thử thành công, thư viện kiểm thử của Rust sẽ thu thập mọi nội dung được in ra
đầu ra chuẩn. Ví dụ, nếu gọi `println!` trong một bài kiểm thử và bài kiểm thử
thành công, chúng ta sẽ không thấy đầu ra `println!` trong terminal; chúng ta chỉ thấy
dòng cho biết bài kiểm thử đã thành công. Nếu một bài kiểm thử thất bại, chúng ta sẽ thấy mọi nội dung được
in ra đầu ra chuẩn cùng với phần còn lại của thông báo lỗi.

Ví dụ, Listing 11-10 có một hàm đơn giản in giá trị tham số rồi trả về 10,
cùng với một bài kiểm thử thành công và một bài kiểm thử thất bại.

<Listing number="11-10" file-name="src/lib.rs" caption="Tests for a function that calls `println!`">

```rust,panics,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-10/src/lib.rs}}
```

</Listing>

Khi chạy các bài kiểm thử này với `cargo test`, chúng ta sẽ thấy đầu ra sau:

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-10/output.txt}}
```

Lưu ý rằng trong đầu ra này, chúng ta không thấy `I got the value 4`, được in ra khi bài kiểm thử
thành công chạy. Đầu ra đó đã được thu thập. Đầu ra từ bài kiểm thử thất bại, `I got the value 8`,
xuất hiện trong phần tóm tắt kết quả kiểm thử, phần này cũng cho biết nguyên nhân bài kiểm thử thất bại.

Nếu muốn thấy các giá trị được in ra cả khi bài kiểm thử thành công, chúng ta có thể yêu cầu Rust
hiển thị đầu ra của các bài kiểm thử thành công bằng `--show-output`:

```console
$ cargo test -- --show-output
```

Khi chạy lại các bài kiểm thử trong Listing 11-10 với cờ `--show-output`, chúng ta
sẽ thấy đầu ra sau:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-01-show-output/output.txt}}
```

### Chạy một nhóm bài kiểm thử theo tên

Đôi khi, chạy toàn bộ bộ kiểm thử có thể mất nhiều thời gian. Nếu đang làm việc trên
một phần cụ thể của mã, bạn có thể chỉ muốn chạy các bài kiểm thử liên quan đến phần mã đó.
Bạn có thể chọn bài kiểm thử cần chạy bằng cách truyền cho `cargo test` tên
hoặc các tên của bài kiểm thử muốn chạy làm đối số.

Để minh họa cách chạy một nhóm bài kiểm thử, trước tiên chúng ta sẽ tạo ba bài kiểm thử cho
hàm `add_two`, như trong Listing 11-11, rồi chọn bài nào cần chạy.

<Listing number="11-11" file-name="src/lib.rs" caption="Three tests with three different names">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-11/src/lib.rs}}
```

</Listing>

Nếu chạy các bài kiểm thử mà không truyền đối số nào, như đã thấy trước đó, tất cả
các bài kiểm thử sẽ chạy song song:

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-11/output.txt}}
```

#### Chạy từng bài kiểm thử

Chúng ta có thể truyền tên của bất kỳ hàm kiểm thử nào cho `cargo test` để chỉ chạy bài kiểm thử đó:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-02-single-test/output.txt}}
```

Chỉ bài kiểm thử có tên `one_hundred` được chạy; hai bài kiểm thử còn lại không khớp
với tên đó. Đầu ra kiểm thử cho biết còn các bài kiểm thử khác chưa chạy bằng cách hiển thị
`2 filtered out` ở cuối.

Chúng ta không thể chỉ định tên của nhiều bài kiểm thử theo cách này; chỉ giá trị đầu tiên
được truyền cho `cargo test` mới được dùng. Tuy nhiên, vẫn có cách để chạy nhiều bài kiểm thử.

#### Lọc để chạy nhiều bài kiểm thử

Chúng ta có thể chỉ định một phần tên bài kiểm thử, và mọi bài kiểm thử có tên khớp
với giá trị đó sẽ được chạy. Ví dụ, vì tên của hai bài kiểm thử có chứa `add`, chúng ta có thể
chạy hai bài đó bằng cách chạy `cargo test add`:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-03-multiple-tests/output.txt}}
```

Lệnh này đã chạy tất cả bài kiểm thử có `add` trong tên và lọc bỏ bài kiểm thử
có tên `one_hundred`. Cũng lưu ý rằng module chứa một bài kiểm thử sẽ trở thành
một phần trong tên bài kiểm thử, vì vậy chúng ta có thể chạy tất cả bài kiểm thử trong một module bằng cách lọc
theo tên module.

<!-- Tiêu đề cũ. Không xóa, nếu không liên kết có thể bị hỏng. -->

<a id="ignoring-some-tests-unless-specifically-requested"></a>

### Bỏ qua kiểm thử trừ khi được yêu cầu cụ thể

Đôi khi, việc chạy một vài bài kiểm thử cụ thể có thể tốn rất nhiều thời gian, vì vậy bạn
có thể muốn loại chúng khỏi hầu hết các lần chạy `cargo test`. Thay vì
liệt kê các đối số là tất cả bài kiểm thử bạn muốn chạy, bạn có thể chú thích
các bài kiểm thử tốn thời gian bằng thuộc tính `ignore` để loại trừ chúng, như
sau:

<span class="filename">Filename: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-11-ignore-a-test/src/lib.rs:here}}
```

Sau `#[test]`, chúng ta thêm dòng `#[ignore]` vào bài kiểm thử muốn loại trừ.
Giờ đây, khi chạy các bài kiểm thử, `it_works` sẽ chạy, còn `expensive_test` thì không:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-11-ignore-a-test/output.txt}}
```

Hàm `expensive_test` được liệt kê là `ignored`. Nếu chỉ muốn chạy
các bài kiểm thử bị bỏ qua, chúng ta có thể dùng `cargo test -- --ignored`:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-04-running-ignored/output.txt}}
```

Bằng cách kiểm soát bài kiểm thử nào được chạy, bạn có thể đảm bảo kết quả `cargo test`
được trả về nhanh chóng. Khi đến lúc cần kiểm tra kết quả của các bài kiểm thử `ignored`
và bạn có thời gian chờ kết quả, thay vào đó, bạn có thể chạy `cargo test -- --ignored`. Nếu muốn chạy tất cả bài kiểm thử,
dù chúng có bị bỏ qua hay không, bạn có thể chạy `cargo test -- --include-ignored`.