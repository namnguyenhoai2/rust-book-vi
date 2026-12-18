## Tổ chức kiểm thử

Như đã đề cập ở đầu chương, kiểm thử là một lĩnh vực phức tạp, và mỗi người có thể dùng thuật ngữ cũng như cách tổ chức khác nhau. Cộng đồng Rust chia kiểm thử thành hai nhóm chính: kiểm thử đơn vị và kiểm thử tích hợp. _Kiểm thử đơn vị_ có phạm vi nhỏ và tập trung hơn, mỗi lần kiểm tra một module riêng biệt, đồng thời có thể kiểm tra các interface riêng tư. _Kiểm thử tích hợp_ hoàn toàn nằm bên ngoài thư viện của bạn và sử dụng mã của bạn giống như bất kỳ mã bên ngoài nào khác, chỉ dùng interface công khai và có thể kiểm tra nhiều module trong mỗi bài kiểm thử.

Việc viết cả hai loại kiểm thử đều quan trọng để đảm bảo các phần trong thư viện hoạt động đúng như mong đợi, cả khi hoạt động riêng lẻ lẫn khi kết hợp với nhau.

### Kiểm thử đơn vị

Mục đích của kiểm thử đơn vị là kiểm tra từng đơn vị mã một cách độc lập với phần còn lại của mã, để nhanh chóng xác định đoạn mã nào hoạt động đúng hoặc không đúng như mong đợi. Bạn sẽ đặt kiểm thử đơn vị trong thư mục _src_, ở từng tệp chứa mã mà chúng kiểm tra. Theo quy ước, bạn tạo một module tên là `tests` trong mỗi tệp để chứa các hàm kiểm thử và đánh dấu module bằng `cfg(test)`.

#### Module `tests` và `#[cfg(test)]`

Chú giải `#[cfg(test)]` trên module `tests` cho Rust biết chỉ biên dịch và chạy mã kiểm thử khi bạn chạy `cargo test`, chứ không phải khi chạy `cargo
build`. Việc này giúp tiết kiệm thời gian biên dịch khi bạn chỉ muốn build thư viện và tiết kiệm dung lượng trong artifact biên dịch cuối cùng vì các bài kiểm thử không được đưa vào đó. Bạn sẽ thấy rằng do kiểm thử tích hợp nằm trong một thư mục khác nên không cần chú giải `#[cfg(test)]`. Tuy nhiên, vì kiểm thử đơn vị nằm trong cùng các tệp với mã nên bạn sẽ dùng `#[cfg(test)]` để chỉ định rằng chúng không nên được đưa vào kết quả biên dịch.

Hãy nhớ lại rằng khi chúng ta tạo dự án `adder` mới ở phần đầu tiên của chương này, Cargo đã tạo đoạn mã sau:

<span class="filename">Tệp: src/lib.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-01/src/lib.rs}}
```

Trong module `tests` được tự động tạo, thuộc tính `cfg` là viết tắt của _configuration_ (cấu hình) và cho Rust biết rằng mục tiếp theo chỉ nên được đưa vào khi đáp ứng một tùy chọn cấu hình nhất định. Trong trường hợp này, tùy chọn cấu hình là `test`, được Rust cung cấp để biên dịch và chạy kiểm thử. Khi dùng thuộc tính `cfg`, Cargo chỉ biên dịch mã kiểm thử nếu chúng ta chủ động chạy kiểm thử bằng `cargo test`. Điều này bao gồm mọi hàm trợ giúp có thể nằm trong module này, ngoài các hàm được đánh dấu bằng `#[test]`.

<!-- Các tiêu đề cũ. Đừng xóa vì liên kết có thể bị hỏng. -->

<a id="testing-private-functions"></a>

#### Kiểm thử hàm riêng tư

Trong cộng đồng kiểm thử có nhiều ý kiến trái chiều về việc có nên kiểm thử trực tiếp các hàm riêng tư hay không; các ngôn ngữ khác khiến việc kiểm thử hàm riêng tư trở nên khó khăn hoặc không thể thực hiện. Dù bạn theo trường phái kiểm thử nào, quy tắc về tính riêng tư của Rust vẫn cho phép bạn kiểm thử các hàm riêng tư. Hãy xem xét mã trong Ví dụ 11-12, có hàm riêng tư `internal_adder`.

<Listing number="11-12" file-name="src/lib.rs" caption="Testing a private function">

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-12/src/lib.rs}}
```

</Listing>

Lưu ý rằng hàm `internal_adder` không được đánh dấu là `pub`. Các bài kiểm thử chỉ là mã Rust, và module `tests` cũng chỉ là một module khác. Như đã thảo luận trong mục [“Đường dẫn để tham chiếu đến một mục trong cây module”][paths]<!-- ignore -->, các mục trong module con có thể sử dụng các mục trong module tổ tiên. Trong bài kiểm thử này, chúng ta đưa tất cả các mục thuộc module cha của `tests` vào phạm vi hiện tại bằng `use super::*`, rồi bài kiểm thử có thể gọi `internal_adder`. Nếu bạn cho rằng không nên kiểm thử các hàm riêng tư thì Rust cũng không có gì buộc bạn phải làm vậy.

### Kiểm thử tích hợp

Trong Rust, kiểm thử tích hợp hoàn toàn nằm bên ngoài thư viện của bạn. Chúng sử dụng thư viện giống như bất kỳ đoạn mã nào khác, nghĩa là chúng chỉ có thể gọi các hàm thuộc API công khai của thư viện. Mục đích của chúng là kiểm tra xem nhiều phần trong thư viện có hoạt động cùng nhau chính xác hay không. Các đơn vị mã hoạt động đúng khi đứng riêng vẫn có thể gặp vấn đề khi tích hợp, vì vậy việc kiểm tra độ bao phủ của mã đã tích hợp cũng rất quan trọng. Để tạo kiểm thử tích hợp, trước tiên bạn cần có một thư mục _tests_.

#### Thư mục _tests_

Chúng ta tạo thư mục _tests_ ở cấp cao nhất của thư mục dự án, ngang hàng với _src_. Cargo biết cần tìm các tệp kiểm thử tích hợp trong thư mục này. Sau đó, chúng ta có thể tạo bao nhiêu tệp kiểm thử tùy ý, và Cargo sẽ biên dịch từng tệp thành một crate riêng.

Hãy tạo một bài kiểm thử tích hợp. Giữ nguyên mã trong Ví dụ 11-12 ở tệp _src/lib.rs_, tạo thư mục _tests_ rồi tạo tệp mới tên là _tests/integration_test.rs_. Cấu trúc thư mục của bạn sẽ trông như sau:

```text
adder
├── Cargo.lock
├── Cargo.toml
├── src
│   └── lib.rs
└── tests
    └── integration_test.rs
```

Nhập mã trong Ví dụ 11-13 vào tệp _tests/integration_test.rs_.

<Listing number="11-13" file-name="tests/integration_test.rs" caption="An integration test of a function in the `adder` crate">

```rust,ignore
{{#rustdoc_include ../listings/ch11-writing-automated-tests/listing-11-13/tests/integration_test.rs}}
```

</Listing>

Mỗi tệp trong thư mục _tests_ là một crate riêng, vì vậy chúng ta cần đưa thư viện vào phạm vi của từng crate kiểm thử. Vì lý do đó, chúng ta thêm `use
adder::add_two;` ở đầu mã, điều mà chúng ta không cần làm trong kiểm thử đơn vị.

Chúng ta không cần đánh dấu mã nào trong _tests/integration_test.rs_ bằng `#[cfg(test)]`. Cargo xử lý riêng thư mục _tests_ và chỉ biên dịch các tệp trong thư mục này khi chúng ta chạy `cargo test`. Hãy chạy `cargo test` ngay:

```console
{{#include ../listings/ch11-writing-automated-tests/listing-11-13/output.txt}}
```

Ba phần đầu ra bao gồm kiểm thử đơn vị, kiểm thử tích hợp và kiểm thử tài liệu. Lưu ý rằng nếu bất kỳ bài kiểm thử nào trong một phần thất bại, các phần tiếp theo sẽ không chạy. Ví dụ, nếu kiểm thử đơn vị thất bại, sẽ không có đầu ra nào cho kiểm thử tích hợp và kiểm thử tài liệu, vì các kiểm thử đó chỉ chạy khi tất cả kiểm thử đơn vị đều đạt.

Phần đầu tiên dành cho kiểm thử đơn vị giống như những gì chúng ta đã thấy: mỗi kiểm thử đơn vị có một dòng (có một kiểm thử tên là `internal` mà chúng ta đã thêm trong Ví dụ 11-12), sau đó là dòng tổng kết kiểm thử đơn vị.

Phần kiểm thử tích hợp bắt đầu bằng dòng `Running
tests/integration_test.rs`. Tiếp theo là một dòng cho mỗi hàm kiểm thử trong bài kiểm thử tích hợp đó, rồi đến dòng tổng kết kết quả kiểm thử tích hợp ngay trước khi phần `Doc-tests adder` bắt đầu.

Mỗi tệp kiểm thử tích hợp có một phần riêng, vì vậy nếu chúng ta thêm nhiều tệp hơn vào thư mục _tests_ thì sẽ có thêm nhiều phần kiểm thử tích hợp.

Chúng ta vẫn có thể chạy một hàm kiểm thử tích hợp cụ thể bằng cách truyền tên hàm đó làm đối số cho `cargo test`. Để chạy tất cả kiểm thử trong một tệp kiểm thử tích hợp cụ thể, hãy dùng đối số `--test` của `cargo test`, rồi đến tên tệp:

```console
{{#include ../listings/ch11-writing-automated-tests/output-only-05-single-integration/output.txt}}
```

Lệnh này chỉ chạy các kiểm thử trong tệp _tests/integration_test.rs_.

#### Module con trong kiểm thử tích hợp

Khi thêm nhiều kiểm thử tích hợp, bạn có thể muốn tạo thêm tệp trong thư mục _tests_ để giúp sắp xếp chúng; chẳng hạn, bạn có thể nhóm các hàm kiểm thử theo chức năng mà chúng kiểm tra. Như đã đề cập, mỗi tệp trong thư mục _tests_ được biên dịch thành một crate riêng, điều này hữu ích khi tạo các phạm vi riêng biệt để mô phỏng sát hơn cách người dùng cuối sử dụng crate của bạn. Tuy nhiên, như bạn đã học ở Chương 7 về cách tách mã thành các module và tệp, điều này có nghĩa là các tệp trong thư mục _tests_ không hoạt động giống như các tệp trong _src_.

Sự khác biệt trong cách hoạt động của các tệp trong thư mục _tests_ thể hiện rõ nhất khi bạn có một nhóm hàm trợ giúp cần dùng trong nhiều tệp kiểm thử tích hợp và cố làm theo các bước trong mục [“Tách module thành các tệp riêng biệt”][separating-modules-into-files]<!-- ignore --> ở Chương 7 để chuyển chúng vào một module dùng chung. Ví dụ, nếu tạo _tests/common.rs_ và đặt vào đó một hàm tên là `setup`, chúng ta có thể thêm một đoạn mã vào `setup` để gọi từ nhiều hàm kiểm thử trong nhiều tệp kiểm thử:

<span class="filename">Tệp: tests/common.rs</span>

```rust,noplayground
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-12-shared-test-code-problem/tests/common.rs}}
```

Khi chạy lại các kiểm thử, chúng ta sẽ thấy một phần mới trong đầu ra kiểm thử dành cho tệp _common.rs_, mặc dù tệp này không chứa hàm kiểm thử nào và chúng ta cũng không gọi hàm `setup` ở đâu cả:

```console
{{#include ../listings/ch11-writing-automated-tests/no-listing-12-shared-test-code-problem/output.txt}}
```

Việc `common` xuất hiện trong kết quả kiểm thử cùng với `running 0 tests` hiển thị bên cạnh không phải điều chúng ta muốn. Chúng ta chỉ muốn chia sẻ một ít mã với các tệp kiểm thử tích hợp khác. Để tránh cho `common` xuất hiện trong đầu ra kiểm thử, thay vì tạo _tests/common.rs_, chúng ta sẽ tạo _tests/common/mod.rs_. Thư mục dự án lúc này trông như sau:

```text
├── Cargo.lock
├── Cargo.toml
├── src
│   └── lib.rs
└── tests
    ├── common
    │   └── mod.rs
    └── integration_test.rs
```

Đây là quy ước đặt tên cũ mà Rust vẫn hiểu, như đã đề cập trong mục [“Đường dẫn tệp thay thế”][alt-paths]<!-- ignore --> ở Chương 7. Đặt tên tệp theo cách này cho Rust biết không xem module `common` là một tệp kiểm thử tích hợp. Khi chuyển mã của hàm `setup` vào _tests/common/mod.rs_ và xóa tệp _tests/common.rs_, phần tương ứng sẽ không còn xuất hiện trong đầu ra kiểm thử. Các tệp trong thư mục con của thư mục _tests_ không được biên dịch thành crate riêng và cũng không có phần riêng trong đầu ra kiểm thử.

Sau khi tạo _tests/common/mod.rs_, chúng ta có thể dùng tệp này như một module trong bất kỳ tệp kiểm thử tích hợp nào. Sau đây là ví dụ gọi hàm `setup` từ bài kiểm thử `it_adds_two` trong _tests/integration_test.rs_:

<span class="filename">Tệp: tests/integration_test.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch11-writing-automated-tests/no-listing-13-fix-shared-test-code-problem/tests/integration_test.rs}}
```

Lưu ý rằng khai báo `mod common;` giống với khai báo module
mà chúng ta đã minh họa trong Listing 7-21. Sau đó, trong hàm kiểm thử, chúng ta có thể gọi hàm
`common::setup()`.

#### Kiểm thử tích hợp cho binary crate

Nếu dự án của chúng ta là một binary crate chỉ chứa tệp _src/main.rs_ và
không có tệp _src/lib.rs_, chúng ta không thể tạo kiểm thử tích hợp trong thư mục
_tests_ rồi đưa các hàm được định nghĩa trong tệp _src/main.rs_ vào phạm vi
bằng câu lệnh `use`. Chỉ library crate mới cung cấp các hàm mà những
crate khác có thể sử dụng; binary crate được thiết kế để tự chạy.

Đây là một trong những lý do khiến các dự án Rust cung cấp binary có tệp
_src/main.rs_ đơn giản, gọi đến logic nằm trong tệp
_src/lib.rs_. Với cấu trúc đó, kiểm thử tích hợp _có thể_ kiểm thử
library crate bằng `use` để cung cấp các chức năng quan trọng. Nếu
các chức năng quan trọng hoạt động tốt, lượng mã nhỏ trong tệp _src/main.rs_
cũng sẽ hoạt động tốt, và không cần kiểm thử lượng mã nhỏ đó.

## Tóm tắt

Các tính năng kiểm thử của Rust cho phép chỉ định cách mã nên hoạt động để
đảm bảo mã tiếp tục hoạt động như mong đợi, ngay cả khi bạn thay đổi nó. Kiểm thử đơn vị
kiểm tra riêng từng phần của thư viện và có thể kiểm thử các chi tiết triển khai riêng tư. Kiểm thử tích hợp xác nhận nhiều phần của thư viện hoạt động cùng nhau chính xác, đồng thời sử dụng API công khai của thư viện để kiểm thử mã theo cách mà mã bên ngoài sẽ sử dụng. Mặc dù hệ thống kiểu và các quy tắc về quyền sở hữu của Rust giúp ngăn ngừa một số loại lỗi, kiểm thử vẫn rất quan trọng để giảm các lỗi logic liên quan đến cách mã được kỳ vọng sẽ hoạt động.

Hãy kết hợp những kiến thức bạn đã học trong chương này và các chương trước để bắt tay vào một dự án!

[paths]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
[separating-modules-into-files]: ch07-05-separating-modules-into-different-files.html
[alt-paths]: ch07-05-separating-modules-into-different-files.html#alternate-file-paths