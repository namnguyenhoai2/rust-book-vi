## Định nghĩa một enum

Trong khi struct cho bạn cách nhóm các trường và dữ liệu có liên quan với nhau, chẳng hạn như `Rectangle` cùng với `width` và `height`, enum cho bạn cách biểu thị rằng một giá trị thuộc một tập hợp các giá trị có thể có. Ví dụ, ta có thể muốn nói rằng `Rectangle` là một trong những hình dạng có thể có, cùng với `Circle` và `Triangle`. Để làm điều này, Rust cho phép ta mã hóa các khả năng này dưới dạng enum.

Hãy xem một tình huống mà ta có thể muốn biểu đạt bằng code và tìm hiểu vì sao enum hữu ích cũng như phù hợp hơn struct trong trường hợp này. Giả sử ta cần làm việc với địa chỉ IP. Hiện nay, có hai tiêu chuẩn chính được sử dụng cho địa chỉ IP: phiên bản bốn và phiên bản sáu. Vì đây là những khả năng duy nhất mà chương trình của ta sẽ gặp phải đối với một địa chỉ IP, ta có thể _liệt kê_ tất cả các biến thể có thể có; đây cũng là nguồn gốc tên gọi của kiểu liệt kê.

Bất kỳ địa chỉ IP nào cũng có thể là địa chỉ phiên bản bốn hoặc phiên bản sáu, nhưng không thể đồng thời là cả hai. Đặc điểm này của địa chỉ IP khiến cấu trúc dữ liệu enum trở nên phù hợp, vì một giá trị enum chỉ có thể là một trong các biến thể của nó. Địa chỉ phiên bản bốn và phiên bản sáu về bản chất vẫn đều là địa chỉ IP, vì vậy chúng nên được xem là cùng một kiểu khi code xử lý các tình huống áp dụng cho mọi loại địa chỉ IP.

Ta có thể biểu đạt khái niệm này trong code bằng cách định nghĩa một enum `IpAddrKind` và liệt kê các loại địa chỉ IP có thể có: `V4` và `V6`. Đây là các biến thể của enum:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-01-defining-enums/src/main.rs:def}}
```

`IpAddrKind` giờ đây là một kiểu dữ liệu tùy chỉnh mà ta có thể sử dụng ở những nơi khác trong code.

### Giá trị enum

Ta có thể tạo các thực thể thuộc từng biến thể trong hai biến thể của `IpAddrKind` như sau:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-01-defining-enums/src/main.rs:instance}}
```

Lưu ý rằng các biến thể của enum nằm trong namespace của tên định danh enum, và ta dùng dấu hai chấm kép để phân tách chúng. Điều này hữu ích vì giờ đây cả hai giá trị `IpAddrKind::V4` và `IpAddrKind::V6` đều cùng kiểu: `IpAddrKind`. Sau đó, chẳng hạn, ta có thể định nghĩa một hàm nhận bất kỳ `IpAddrKind` nào:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-01-defining-enums/src/main.rs:fn}}
```

Và ta có thể gọi hàm này với một trong hai biến thể:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-01-defining-enums/src/main.rs:fn_call}}
```

Việc sử dụng enum còn có nhiều lợi ích hơn nữa. Xét kỹ hơn về kiểu địa chỉ IP, hiện tại ta chưa có cách lưu trữ _dữ liệu_ địa chỉ IP thực tế; ta chỉ biết nó thuộc _loại_ nào. Sau khi vừa tìm hiểu về struct trong Chương 5, có thể bạn sẽ muốn giải quyết vấn đề này bằng struct như minh họa trong Listing 6-1.

<Listing number="6-1" caption="Storing the data and `IpAddrKind` variant of an IP address using a `struct`">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-01/src/main.rs:here}}
```

</Listing>

Ở đây, ta đã định nghĩa một struct `IpAddr` có hai trường: trường `kind` thuộc kiểu `IpAddrKind` (enum mà ta đã định nghĩa trước đó) và trường `address` thuộc kiểu `String`. Ta có hai thực thể của struct này. Thực thể đầu tiên là `home`, có giá trị `IpAddrKind::V4` trong trường `kind` cùng với dữ liệu địa chỉ tương ứng là `127.0.0.1`. Thực thể thứ hai là `loopback`. Nó có biến thể còn lại của `IpAddrKind` làm giá trị cho trường `kind`, tức `V6`, và có địa chỉ `::1` tương ứng. Ta đã dùng struct để nhóm các giá trị `kind` và `address` lại với nhau, nhờ đó biến thể được gắn với giá trị tương ứng.

Tuy nhiên, biểu diễn cùng khái niệm chỉ bằng enum sẽ ngắn gọn hơn: Thay vì đặt enum bên trong struct, ta có thể đưa dữ liệu trực tiếp vào từng biến thể enum. Định nghĩa mới này của enum `IpAddr` cho biết cả hai biến thể `V4` và `V6` đều có các giá trị `String` đi kèm:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-02-enum-with-data/src/main.rs:here}}
```

Ta gắn dữ liệu trực tiếp vào từng biến thể của enum, vì vậy không cần thêm struct. Ở đây, ta cũng dễ dàng thấy thêm một chi tiết khác về cách enum hoạt động: Tên của mỗi biến thể enum mà ta định nghĩa cũng trở thành một hàm tạo nên một thực thể của enum. Tức là, `IpAddr::V4()` là một lời gọi hàm nhận đối số `String` và trả về một thực thể thuộc kiểu `IpAddr`. Khi định nghĩa enum, ta tự động nhận được hàm tạo này.

Dùng enum thay vì struct còn có một lợi ích khác: Mỗi biến thể có thể có các kiểu và lượng dữ liệu đi kèm khác nhau. Địa chỉ IP phiên bản bốn luôn có bốn thành phần số với giá trị từ 0 đến 255. Nếu muốn lưu địa chỉ `V4` dưới dạng bốn giá trị `u8`, nhưng vẫn biểu diễn địa chỉ `V6` dưới dạng một giá trị `String`, ta không thể làm được điều đó bằng struct. Enum xử lý trường hợp này một cách dễ dàng:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-03-variants-with-different-data/src/main.rs:here}}
```

Ta đã trình bày một số cách khác nhau để định nghĩa cấu trúc dữ liệu lưu địa chỉ IP phiên bản bốn và phiên bản sáu. Tuy nhiên, việc muốn lưu địa chỉ IP và mã hóa loại địa chỉ phổ biến đến mức [thư viện chuẩn đã có định nghĩa để ta sử dụng!][IpAddr]<!-- ignore --> Hãy xem thư viện chuẩn định nghĩa `IpAddr` như thế nào. Thư viện có chính enum và các biến thể mà ta đã định nghĩa và sử dụng, nhưng nhúng dữ liệu địa chỉ vào bên trong các biến thể dưới dạng hai struct khác nhau, được định nghĩa riêng cho từng biến thể:

```rust
struct Ipv4Addr {
    // --snip--
}

struct Ipv6Addr {
    // --snip--
}

enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}
```

Đoạn code này minh họa rằng bạn có thể đưa bất kỳ loại dữ liệu nào vào bên trong một biến thể enum, chẳng hạn như chuỗi, kiểu số hoặc struct. Bạn thậm chí có thể đưa một enum khác vào! Ngoài ra, các kiểu trong thư viện chuẩn thường không phức tạp hơn nhiều so với những gì bạn có thể tự nghĩ ra.

Lưu ý rằng dù thư viện chuẩn có định nghĩa `IpAddr`, ta vẫn có thể tạo và sử dụng định nghĩa của riêng mình mà không xảy ra xung đột, vì ta chưa đưa định nghĩa của thư viện chuẩn vào phạm vi hiện tại. Ta sẽ tìm hiểu thêm về cách đưa các kiểu vào phạm vi trong Chương 7.

Hãy xem một ví dụ enum khác trong Listing 6-2: enum này có nhiều kiểu dữ liệu khác nhau được nhúng trong các biến thể.

<Listing number="6-2" caption="A `Message` enum whose variants each store different amounts and types of values">

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/listing-06-02/src/main.rs:here}}
```

</Listing>

Enum này có bốn biến thể với các kiểu dữ liệu khác nhau:

- `Quit`: Không có dữ liệu đi kèm
- `Move`: Có các trường được đặt tên, giống như struct
- `Write`: Chứa một `String`
- `ChangeColor`: Chứa ba giá trị `i32`

Định nghĩa một enum với các biến thể như trong Listing 6-2 cũng tương tự như định nghĩa nhiều kiểu struct khác nhau, ngoại trừ việc enum không dùng từ khóa `struct` và tất cả các biến thể được nhóm lại dưới kiểu `Message`. Các struct sau đây có thể chứa cùng dữ liệu với các biến thể enum vừa nêu:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-04-structs-similar-to-message-enum/src/main.rs:here}}
```

Nhưng nếu dùng các struct riêng biệt, mỗi struct có kiểu riêng, ta sẽ khó định nghĩa một hàm nhận bất kỳ loại thông điệp nào trong số này hơn so với khi dùng enum `Message` được định nghĩa trong Listing 6-2, vốn chỉ là một kiểu duy nhất.

Enum và struct còn có một điểm tương đồng nữa: Cũng như có thể định nghĩa các phương thức trên struct bằng `impl`, ta cũng có thể định nghĩa phương thức trên enum. Đây là phương thức tên `call` mà ta có thể định nghĩa trên enum `Message`:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-05-methods-on-enums/src/main.rs:here}}
```

Phần thân của phương thức sẽ dùng `self` để lấy giá trị mà ta gọi phương thức trên đó. Trong ví dụ này, ta đã tạo một biến `m` có giá trị `Message::Write(String::from("hello"))`; đó cũng là giá trị của `self` trong phần thân phương thức `call` khi `m.call()` chạy.

Hãy cùng xem một enum khác trong thư viện chuẩn, rất phổ biến và hữu ích: `Option`.

<!-- Old headings. Do not remove or links may break. -->

<a id="the-option-enum-and-its-advantages-over-null-values"></a>

### Enum `Option`

Phần này tìm hiểu một trường hợp thực tế về `Option`, một enum khác do thư viện chuẩn định nghĩa. Kiểu `Option` biểu diễn tình huống rất phổ biến trong đó một giá trị có thể có hoặc không có.

Ví dụ, nếu bạn yêu cầu phần tử đầu tiên trong một danh sách không rỗng, bạn sẽ nhận được một giá trị. Nếu yêu cầu phần tử đầu tiên trong một danh sách rỗng, bạn sẽ không nhận được gì. Biểu đạt khái niệm này bằng hệ thống kiểu có nghĩa là compiler có thể kiểm tra xem bạn đã xử lý tất cả các trường hợp cần xử lý hay chưa; chức năng này có thể ngăn ngừa những lỗi cực kỳ phổ biến trong các ngôn ngữ lập trình khác.

Thiết kế ngôn ngữ lập trình thường được nhìn nhận qua các tính năng được đưa vào, nhưng những tính năng bị loại trừ cũng rất quan trọng. Rust không có tính năng null như nhiều ngôn ngữ khác. _Null_ là một giá trị biểu thị rằng không có giá trị nào ở đó. Trong các ngôn ngữ có null, biến luôn có thể ở một trong hai trạng thái: null hoặc không null.

Trong bài thuyết trình năm 2009 “Tham chiếu null: Sai lầm trị giá hàng tỷ đô la”, Tony Hoare, người phát minh ra null, đã nói:

> Tôi gọi đó là sai lầm trị giá hàng tỷ đô la của mình. Khi ấy, tôi đang thiết kế hệ thống kiểu toàn diện đầu tiên cho tham chiếu trong một ngôn ngữ hướng đối tượng. Mục tiêu của tôi là đảm bảo mọi thao tác sử dụng tham chiếu đều tuyệt đối an toàn, với việc kiểm tra được compiler tự động thực hiện. Nhưng tôi không cưỡng lại được sự cám dỗ đưa tham chiếu null vào, đơn giản vì nó quá dễ triển khai. Điều này đã dẫn đến vô số lỗi, lỗ hổng bảo mật và sự cố hệ thống, có lẽ đã gây ra tổn thất và thiệt hại lên đến một tỷ đô la trong suốt bốn mươi năm qua.

Vấn đề với các giá trị null là nếu bạn cố dùng một giá trị null như một giá trị không-null, bạn sẽ gặp một loại lỗi nào đó. Vì thuộc tính null hoặc không-null này xuất hiện ở khắp nơi, nên rất dễ mắc lỗi kiểu này.

Tuy nhiên, khái niệm mà null muốn biểu đạt vẫn hữu ích: Null là một giá trị hiện không hợp lệ hoặc không tồn tại vì lý do nào đó.

Vấn đề thực ra không nằm ở khái niệm mà ở cách triển khai cụ thể. Vì vậy, Rust không có null, nhưng có một enum có thể biểu diễn khái niệm một giá trị hiện diện hoặc vắng mặt. Enum này là `Option<T>`, và được [thư viện chuẩn định nghĩa][option]<!-- ignore -->
như sau:

```rust
enum Option<T> {
    None,
    Some(T),
}
```

Enum `Option<T>` hữu ích đến mức nó còn được đưa vào prelude; bạn không cần đưa nó vào phạm vi một cách tường minh. Các biến thể của nó cũng được đưa vào prelude: Bạn có thể dùng trực tiếp `Some` và `None` mà không cần tiền tố `Option::`. Enum `Option<T>` vẫn chỉ là một enum thông thường, và `Some(T)` cùng `None` vẫn là các biến thể của kiểu `Option<T>`.

Cú pháp `<T>` là một tính năng của Rust mà chúng ta chưa đề cập đến. Đây là một tham số kiểu generic, và chúng ta sẽ tìm hiểu kỹ hơn về generic trong Chương 10. Hiện tại, bạn chỉ cần biết rằng `<T>` có nghĩa là biến thể `Some` của enum `Option` có thể chứa một phần dữ liệu thuộc bất kỳ kiểu nào, và mỗi kiểu cụ thể được dùng thay cho `T` sẽ khiến kiểu `Option<T>` tổng thể trở thành một kiểu khác. Sau đây là một số ví dụ dùng các giá trị `Option` để chứa kiểu số và kiểu char:

```rust
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-06-option-examples/src/main.rs:here}}
```

Kiểu của `some_number` là `Option<i32>`. Kiểu của `some_char` là
`Option<char>`, một kiểu khác. Rust có thể suy luận các kiểu này vì chúng ta đã chỉ định một giá trị bên trong biến thể `Some`. Với `absent_number`, Rust yêu cầu chúng ta chú thích kiểu `Option` tổng thể: Trình biên dịch không thể suy luận kiểu mà biến thể `Some` tương ứng sẽ chứa chỉ bằng cách xem một giá trị `None`. Ở đây, chúng ta cho Rust biết rằng `absent_number` có kiểu `Option<i32>`.

Khi có một giá trị `Some`, chúng ta biết rằng có một giá trị hiện diện, và giá trị đó được chứa bên trong `Some`. Khi có một giá trị `None`, theo một nghĩa nào đó, nó cũng có nghĩa như null: Chúng ta không có giá trị hợp lệ. Vậy tại sao dùng `Option<T>` lại tốt hơn dùng null?

Nói ngắn gọn, vì `Option<T>` và `T` (trong đó `T` có thể là bất kỳ kiểu nào) là các kiểu khác nhau, trình biên dịch sẽ không cho phép chúng ta dùng một giá trị `Option<T>` như thể chắc chắn đó là một giá trị hợp lệ. Ví dụ, đoạn mã này sẽ không biên dịch được vì nó đang cố cộng một `i8` với một `Option<i8>`:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch06-enums-and-pattern-matching/no-listing-07-cant-use-option-directly/src/main.rs:here}}
```

Nếu chạy đoạn mã này, chúng ta sẽ nhận được một thông báo lỗi như sau:

```console
{{#include ../listings/ch06-enums-and-pattern-matching/no-listing-07-cant-use-option-directly/output.txt}}
```

Khá dữ dội! Thực chất, thông báo lỗi này có nghĩa là Rust không biết cách cộng một `i8` với một `Option<i8>`, vì chúng là các kiểu khác nhau. Khi có một giá trị thuộc kiểu như `i8` trong Rust, trình biên dịch sẽ đảm bảo rằng chúng ta luôn có một giá trị hợp lệ. Chúng ta có thể yên tâm tiếp tục mà không cần kiểm tra null trước khi dùng giá trị đó. Chỉ khi có một `Option<i8>` (hoặc bất kỳ kiểu giá trị nào khác mà chúng ta đang làm việc) thì chúng ta mới cần lo lắng về khả năng không có giá trị, và trình biên dịch sẽ đảm bảo chúng ta xử lý trường hợp đó trước khi dùng giá trị.

Nói cách khác, bạn phải chuyển đổi một `Option<T>` thành một `T` trước khi có thể thực hiện các thao tác `T` với nó. Nhìn chung, điều này giúp phát hiện một trong những vấn đề thường gặp nhất với null: cho rằng một thứ không phải null trong khi thực tế lại là null.

Loại bỏ nguy cơ nhầm lẫn rằng một giá trị là không-null giúp bạn tự tin hơn vào mã của mình. Để có một giá trị có thể là null, bạn phải chủ động chọn điều đó bằng cách đặt kiểu của giá trị ấy thành `Option<T>`. Sau đó, khi dùng giá trị đó, bạn phải xử lý tường minh trường hợp giá trị là null. Ở mọi nơi mà giá trị có kiểu không phải `Option<T>`, bạn _có thể_ yên tâm cho rằng giá trị đó không phải null. Đây là một quyết định thiết kế có chủ đích của Rust nhằm hạn chế việc null xuất hiện tràn lan và tăng độ an toàn của mã Rust.

Vậy làm thế nào để lấy giá trị `T` ra khỏi một biến thể `Some` khi bạn có một giá trị kiểu `Option<T>`, để có thể dùng giá trị đó? Enum `Option<T>` có rất nhiều phương thức hữu ích trong nhiều tình huống; bạn có thể xem chúng trong [tài liệu của enum][docs]<!-- ignore -->. Làm quen với các phương thức của `Option<T>` sẽ rất hữu ích trong quá trình tìm hiểu Rust.

Nhìn chung, để dùng một giá trị `Option<T>`, bạn cần có mã xử lý từng biến thể. Bạn cần một đoạn mã chỉ chạy khi có giá trị `Some(T)`, và đoạn mã này được phép dùng giá trị bên trong `T`. Bạn cần một đoạn mã khác chỉ chạy khi có giá trị `None`, và đoạn mã đó không có sẵn giá trị `T`. Biểu thức `match` là một cấu trúc điều khiển luồng thực hiện đúng việc này khi được dùng với enum: Nó chạy những đoạn mã khác nhau tùy theo biến thể của enum, và đoạn mã đó có thể dùng dữ liệu bên trong giá trị tương ứng.

[IpAddr]: ../std/net/enum.IpAddr.html
[option]: ../std/option/enum.Option.html
[docs]: ../std/option/enum.Option.html