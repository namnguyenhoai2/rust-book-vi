## Đưa các đường dẫn vào phạm vi bằng từ khóa `use`

Việc phải viết đầy đủ đường dẫn để gọi hàm có thể gây bất tiện và lặp lại.
Trong Ví dụ 7-7, dù chọn đường dẫn tuyệt đối hay tương đối đến hàm
`add_to_waitlist`, mỗi lần muốn gọi `add_to_waitlist`, chúng ta đều phải chỉ định
cả `front_of_house` và `hosting`. May thay, có một cách đơn giản hóa quy trình này: Chúng ta có thể tạo một lối tắt cho đường dẫn bằng từ khóa `use` một lần, rồi dùng tên ngắn hơn ở mọi nơi khác trong phạm vi.

Trong Ví dụ 7-11, chúng ta đưa module `crate::front_of_house::hosting` vào
phạm vi của hàm `eat_at_restaurant` để chỉ cần chỉ định
`hosting::add_to_waitlist` khi gọi hàm `add_to_waitlist` trong
`eat_at_restaurant`.

<Listing number="7-11" file-name="src/lib.rs" caption="Bringing a module into scope with `use`">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-11/src/lib.rs}}
```

</Listing>

Việc thêm `use` và một đường dẫn vào phạm vi tương tự như tạo một liên kết tượng trưng trong hệ thống tệp. Bằng cách thêm `use crate::front_of_house::hosting` vào thư mục gốc của crate,
`hosting` giờ đây là một tên hợp lệ trong phạm vi đó, như thể module `hosting` được định nghĩa ngay trong thư mục gốc của crate. Các đường dẫn được đưa vào phạm vi bằng `use` cũng tuân theo quy tắc quyền riêng tư như mọi đường dẫn khác.

Lưu ý rằng `use` chỉ tạo lối tắt trong phạm vi cụ thể nơi xuất hiện `use`. Ví dụ 7-12 chuyển hàm `eat_at_restaurant` vào một module con mới tên là `customer`, vốn có phạm vi khác với câu lệnh `use`, nên phần thân hàm sẽ không biên dịch được.

<Listing number="7-12" file-name="src/lib.rs" caption="A `use` statement only applies in the scope it’s in.">

```rust,noplayground,test_harness,does_not_compile,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-12/src/lib.rs}}
```

</Listing>

Lỗi biên dịch cho thấy lối tắt không còn áp dụng bên trong module
`customer`:

```console
{{#include ../listings/ch07-managing-growing-projects/listing-07-12/output.txt}}
```

Lưu ý rằng cũng có cảnh báo cho biết `use` không còn được dùng trong phạm vi của nó! Để khắc phục vấn đề này, hãy chuyển `use` vào bên trong module `customer`, hoặc tham chiếu đến lối tắt trong module cha bằng `super::hosting` bên trong module con
`customer`.

### Tạo các đường dẫn `use` theo quy ước

Trong Ví dụ 7-11, có thể bạn thắc mắc vì sao chúng ta chỉ định `use
crate::front_of_house::hosting` and then called `hosting::add_to_waitlist` trong
`eat_at_restaurant`, thay vì chỉ định đường dẫn `use` đầy đủ đến hàm
`add_to_waitlist` để đạt được kết quả tương tự, như trong Ví dụ 7-13.

<Listing number="7-13" file-name="src/lib.rs" caption="Bringing the `add_to_waitlist` function into scope with `use`, which is unidiomatic">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-13/src/lib.rs}}
```

</Listing>

Dù Ví dụ 7-11 và Ví dụ 7-13 đều thực hiện cùng một việc, Ví dụ 7-11 là cách theo quy ước để đưa một hàm vào phạm vi bằng `use`. Việc đưa module cha của hàm vào phạm vi bằng `use` có nghĩa là khi gọi hàm, chúng ta phải chỉ định module cha. Việc chỉ định module cha khi gọi hàm giúp làm rõ rằng hàm không được định nghĩa cục bộ, đồng thời vẫn giảm thiểu việc lặp lại toàn bộ đường dẫn. Không rõ `add_to_waitlist` được định nghĩa ở đâu trong mã ở Ví dụ 7-13.

Mặt khác, khi đưa struct, enum và các mục khác vào phạm vi bằng `use`, cách theo quy ước là chỉ định đường dẫn đầy đủ. Ví dụ 7-14 cho thấy cách theo quy ước để đưa struct `HashMap` của thư viện chuẩn vào phạm vi của một crate nhị phân.

<Listing number="7-14" file-name="src/main.rs" caption="Bringing `HashMap` into scope in an idiomatic way">

```rust
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-14/src/main.rs}}
```

</Listing>

Không có lý do đặc biệt nào cho quy ước này: Đây chỉ là quy ước đã hình thành, và mọi người đã quen với cách đọc và viết mã Rust như vậy.

Ngoại lệ của quy ước này là khi dùng các câu lệnh `use` để đưa hai mục trùng tên vào cùng phạm vi, vì Rust không cho phép điều đó. Ví dụ 7-15 cho thấy cách đưa hai kiểu `Result` có cùng tên nhưng thuộc các module cha khác nhau vào phạm vi, cũng như cách tham chiếu đến chúng.

<Listing number="7-15" file-name="src/lib.rs" caption="Bringing two types with the same name into the same scope requires using their parent modules.">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-15/src/lib.rs:here}}
```

</Listing>

Như bạn thấy, dùng các module cha giúp phân biệt hai kiểu `Result`. Nếu thay vào đó, chúng ta chỉ định `use std::fmt::Result` và `use std::io::Result`, sẽ có hai kiểu `Result` trong cùng phạm vi, và Rust sẽ không biết chúng ta muốn dùng kiểu nào khi viết `Result`.

### Đặt tên mới bằng từ khóa `as`

Có một cách khác để giải quyết vấn đề đưa hai kiểu trùng tên vào cùng phạm vi bằng `use`: Sau đường dẫn, chúng ta có thể chỉ định `as` rồi đặt tên cục bộ mới, hay _bí danh_, cho kiểu đó. Ví dụ 7-16 cho thấy một cách khác để viết mã trong Ví dụ 7-15 bằng cách đổi tên một trong hai kiểu `Result` qua `as`.

<Listing number="7-16" file-name="src/lib.rs" caption="Renaming a type when it’s brought into scope with the `as` keyword">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-16/src/lib.rs:here}}
```

</Listing>

Trong câu lệnh `use` thứ hai, chúng ta chọn tên mới `IoResult` cho kiểu `std::io::Result`, để không xung đột với `Result` từ `std::fmt` mà chúng ta cũng đã đưa vào phạm vi. Ví dụ 7-15 và Ví dụ 7-16 đều được xem là theo quy ước, vì vậy lựa chọn là tùy bạn!

### Tái xuất tên bằng `pub use`

Khi đưa một tên vào phạm vi bằng từ khóa `use`, tên đó là riêng tư đối với phạm vi mà chúng ta đã nhập vào. Để cho phép mã bên ngoài phạm vi đó tham chiếu đến tên ấy như thể nó được định nghĩa trong phạm vi đó, chúng ta có thể kết hợp `pub` với `use`. Kỹ thuật này được gọi là _tái xuất_ vì chúng ta vừa đưa một mục vào phạm vi, vừa cung cấp mục đó để người khác đưa vào phạm vi của họ.

Ví dụ 7-17 cho thấy mã trong Ví dụ 7-11, nhưng `use` trong module gốc được đổi thành `pub use`.

<Listing number="7-17" file-name="src/lib.rs" caption="Making a name available for any code to use from a new scope with `pub use`">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-17/src/lib.rs}}
```

</Listing>

Trước thay đổi này, mã bên ngoài phải gọi hàm `add_to_waitlist` bằng đường dẫn
`restaurant::front_of_house::hosting::add_to_waitlist()`, đồng thời cũng phải đánh dấu module `front_of_house` là `pub`. Giờ đây, khi chúng ta dùng `pub
use` has re-exported the `hosting` trong module gốc, mã bên ngoài có thể dùng đường dẫn `restaurant::hosting::add_to_waitlist()`.

Tái xuất hữu ích khi cấu trúc nội bộ của mã khác với cách các lập trình viên gọi mã của bạn hình dung về lĩnh vực đó. Ví dụ, trong phép ẩn dụ về nhà hàng này, những người điều hành nhà hàng nghĩ đến “khu vực phục vụ khách” và “khu vực hậu trường”. Nhưng khách đến nhà hàng có lẽ sẽ không nghĩ về các khu vực của nhà hàng theo cách đó. Với `pub
use`, chúng ta có thể viết mã theo một cấu trúc nhưng đưa ra cấu trúc khác để người khác sử dụng.
Nhờ đó, thư viện của chúng ta được tổ chức tốt cho cả lập trình viên làm việc trên thư viện lẫn lập trình viên gọi thư viện. Chúng ta sẽ xem thêm một ví dụ khác về `pub use` và ảnh hưởng của nó đến tài liệu crate trong mục [“Xuất API công khai tiện dụng”][ch14-pub-use]<!-- ignore --> ở Chương 14.

### Sử dụng các package bên ngoài

Trong Chương 2, chúng ta lập trình một dự án trò chơi đoán số, sử dụng package bên ngoài có tên `rand` để tạo số ngẫu nhiên. Để dùng `rand` trong dự án, chúng ta đã thêm dòng sau vào _Cargo.toml_:

<!-- When updating the version of `rand` used, also update the version of
`rand` used in these files so they all match:

* ch01-01-installation.md
* ch02-00-guessing-game-tutorial.md
* ch14-03-cargo-workspaces.md
-->

<Listing file-name="Cargo.toml">

```toml
{{#include ../listings/ch02-guessing-game-tutorial/listing-02-02/Cargo.toml:9:}}
```

</Listing>

Thêm `rand` làm dependency trong _Cargo.toml_ cho Cargo biết cần tải package `rand` cùng mọi dependency từ [crates.io](https://crates.io/), rồi cung cấp `rand` cho dự án của chúng ta.

Sau đó, để đưa các định nghĩa `rand` vào phạm vi của package, chúng ta đã thêm một dòng `use` bắt đầu bằng tên của crate, `rand`, rồi liệt kê các mục muốn đưa vào phạm vi. Hãy nhớ lại mục [“Tạo số ngẫu nhiên”][rand]<!-- ignore --> trong Chương 2, khi chúng ta đưa các mục trong module `rand::prelude` vào phạm vi và gọi hàm `rand::rng`:

```rust,ignore
{{#rustdoc_include ../listings/ch02-guessing-game-tutorial/listing-02-03/src/main.rs:ch07-04}}
```

Cộng đồng Rust đã cung cấp nhiều package tại
[crates.io](https://crates.io/), và việc đưa bất kỳ package nào vào package của bạn đều gồm các bước tương tự: liệt kê chúng trong tệp _Cargo.toml_ của package rồi dùng `use` để đưa các mục từ crate của chúng vào phạm vi.

Lưu ý rằng thư viện chuẩn `std` cũng là một crate bên ngoài package của chúng ta. Vì thư viện chuẩn được phân phối cùng ngôn ngữ Rust, chúng ta không cần sửa _Cargo.toml_ để thêm `std`. Nhưng chúng ta cần tham chiếu đến nó bằng `use` để đưa các mục từ đó vào phạm vi của package. Ví dụ, với `HashMap`, chúng ta sẽ dùng dòng sau:

```rust
use std::collections::HashMap;
```

Đây là đường dẫn tuyệt đối bắt đầu bằng `std`, tên của crate thư viện chuẩn.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-nested-paths-to-clean-up-large-use-lists"></a>

### Dùng đường dẫn lồng nhau để tinh gọn danh sách `use`

Nếu dùng nhiều mục được định nghĩa trong cùng một crate hoặc module, việc liệt kê từng mục trên một dòng riêng có thể chiếm nhiều khoảng trống theo chiều dọc trong tệp. Ví dụ, hai câu lệnh `use` trong trò chơi đoán số ở Ví dụ 2-4 đưa các mục từ `std` vào phạm vi:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/no-listing-01-use-std-unnested/src/main.rs:here}}
```

</Listing>

Thay vào đó, chúng ta có thể dùng các đường dẫn lồng nhau (nested paths) để đưa những mục đó vào phạm vi (scope) chỉ trên một dòng. Ta làm điều này bằng cách chỉ định phần chung của đường dẫn, theo sau là hai dấu hai chấm, rồi đặt danh sách các phần khác nhau của những đường dẫn trong dấu ngoặc nhọn, như minh họa trong Listing 7-18.

<Listing number="7-18" file-name="src/main.rs" caption="Specifying a nested path to bring multiple items with the same prefix into scope">

```rust,ignore
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-18/src/main.rs:here}}
```

</Listing>

Trong các chương trình lớn hơn, dùng đường dẫn lồng nhau để đưa nhiều mục từ cùng một crate hoặc module vào phạm vi có thể giảm đáng kể số câu lệnh `use` riêng biệt cần dùng!

Chúng ta có thể dùng đường dẫn lồng nhau ở bất kỳ cấp nào trong một đường dẫn; điều này hữu ích khi kết hợp hai câu lệnh `use` có chung một đường dẫn con. Ví dụ, Listing 7-19 cho thấy hai câu lệnh `use`: một câu lệnh đưa `std::io` vào phạm vi và một câu lệnh đưa `std::io::Write` vào phạm vi.

<Listing number="7-19" file-name="src/lib.rs" caption="Two `use` statements where one is a subpath of the other">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-19/src/lib.rs}}
```

</Listing>

Phần chung của hai đường dẫn này là `std::io`, và đó cũng là toàn bộ đường dẫn thứ nhất. Để gộp hai đường dẫn này thành một câu lệnh `use`, chúng ta có thể dùng `self` trong đường dẫn lồng nhau, như minh họa trong Listing 7-20.

<Listing number="7-20" file-name="src/lib.rs" caption="Combining the paths in Listing 7-19 into one `use` statement">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-20/src/lib.rs}}
```

</Listing>

Dòng này đưa `std::io` và `std::io::Write` vào phạm vi.

<!-- Old headings. Do not remove or links may break. -->

<a id="the-glob-operator"></a>

### Đưa các mục vào phạm vi bằng toán tử glob

Nếu muốn đưa _tất cả_ các mục công khai được định nghĩa trong một đường dẫn vào phạm vi, chúng ta có thể chỉ định đường dẫn đó, theo sau là toán tử glob `*`:

```rust
use std::collections::*;
```

Câu lệnh `use` này đưa tất cả các mục công khai được định nghĩa trong `std::collections` vào phạm vi hiện tại. Hãy cẩn thận khi dùng toán tử glob! Glob có thể khiến bạn khó xác định những tên nào đang nằm trong phạm vi và một tên được dùng trong chương trình của bạn được định nghĩa ở đâu. Ngoài ra, nếu dependency thay đổi các định nghĩa của nó, những gì bạn đã import cũng sẽ thay đổi. Điều này có thể dẫn đến lỗi compiler khi bạn nâng cấp dependency, chẳng hạn nếu dependency thêm một định nghĩa trùng tên với định nghĩa của bạn trong cùng phạm vi.

Toán tử glob thường được dùng khi kiểm thử để đưa mọi thứ đang được kiểm thử vào module `tests`; chúng ta sẽ nói về điều này trong phần [“Cách viết kiểm thử”][writing-tests]<!-- ignore --> ở Chương 11. Đôi khi, toán tử glob cũng được dùng như một phần của mẫu prelude: xem [tài liệu thư viện chuẩn](../std/prelude/index.html#other-preludes)<!-- ignore --> để biết thêm thông tin về mẫu này.

[ch14-pub-use]: ch14-02-publishing-to-crates-io.html#exporting-a-convenient-public-api
[rand]: ch02-00-guessing-game-tutorial.html#generating-a-random-number
[writing-tests]: ch11-01-writing-tests.html#how-to-write-tests