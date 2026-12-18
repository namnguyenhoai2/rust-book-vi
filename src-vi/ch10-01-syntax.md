## Kiểu dữ liệu generic

Chúng ta dùng generics để tạo các định nghĩa cho những mục như chữ ký hàm hoặc struct, rồi có thể dùng chúng với nhiều kiểu dữ liệu cụ thể khác nhau. Trước tiên, hãy xem cách định nghĩa hàm, struct, enum và method bằng generics. Sau đó, chúng ta sẽ thảo luận về ảnh hưởng của generics đến hiệu năng của mã.

### Trong định nghĩa hàm

Khi định nghĩa một hàm sử dụng generics, chúng ta đặt generics trong chữ ký hàm, tại vị trí thường dùng để chỉ định kiểu dữ liệu của các tham số và giá trị trả về. Cách này giúp mã linh hoạt hơn và cung cấp nhiều chức năng hơn cho những bên gọi hàm, đồng thời tránh trùng lặp mã.

Tiếp tục với hàm `largest` của chúng ta, Liệt kê 10-4 cho thấy hai hàm cùng tìm giá trị lớn nhất trong một slice. Sau đó, chúng ta sẽ kết hợp chúng thành một hàm duy nhất sử dụng generics.

<Listing number="10-4" file-name="src/main.rs" caption="Two functions that differ only in their names and in the types in their signatures">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-04/src/main.rs:here}}
```

</Listing>

Hàm `largest_i32` là hàm chúng ta đã tách ra trong Liệt kê 10-3 để tìm giá trị `i32` lớn nhất trong một slice. Hàm `largest_char` tìm giá trị `char` lớn nhất trong một slice. Phần thân hai hàm có cùng đoạn mã, vậy hãy loại bỏ phần trùng lặp bằng cách đưa một tham số kiểu generic vào một hàm duy nhất.

Để tham số hóa các kiểu trong một hàm mới duy nhất, chúng ta cần đặt tên cho tham số kiểu, tương tự như cách đặt tên cho các tham số giá trị của hàm. Bạn có thể dùng bất kỳ định danh nào làm tên tham số kiểu. Nhưng chúng ta sẽ dùng `T` vì theo quy ước, tên tham số kiểu trong Rust thường ngắn, thường chỉ gồm một chữ cái, và tuân theo quy ước đặt tên kiểu UpperCamelCase của Rust. Là chữ viết tắt của _type_, `T` là lựa chọn mặc định của hầu hết lập trình viên Rust.

Khi dùng một tham số trong phần thân hàm, chúng ta phải khai báo tên tham số đó trong chữ ký để trình biên dịch biết tên ấy có nghĩa gì. Tương tự, khi dùng tên tham số kiểu trong chữ ký hàm, chúng ta phải khai báo tên tham số kiểu trước khi sử dụng. Để định nghĩa hàm generic `largest`, chúng ta đặt các khai báo tên kiểu trong dấu ngoặc nhọn góc, `<>`, giữa tên hàm và danh sách tham số, như sau:

```rust,ignore
fn largest<T>(list: &[T]) -> &T {
```

Chúng ta đọc định nghĩa này là “Hàm `largest` generic trên một kiểu nào đó `T`.” Hàm này có một tham số tên là `list`, là một slice chứa các giá trị thuộc kiểu `T`. Hàm `largest` sẽ trả về một tham chiếu đến một giá trị cùng kiểu `T`.

Liệt kê 10-5 cho thấy định nghĩa hàm `largest` đã kết hợp, sử dụng kiểu dữ liệu generic trong chữ ký. Liệt kê này cũng cho thấy cách gọi hàm với một slice chứa các giá trị `i32` hoặc `char`. Lưu ý rằng mã này hiện vẫn chưa biên dịch được.

<Listing number="10-5" file-name="src/main.rs" caption="The `largest` function using generic type parameters; this doesn’t compile yet">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-05/src/main.rs}}
```

</Listing>

Nếu biên dịch mã này ngay bây giờ, chúng ta sẽ gặp lỗi sau:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-05/output.txt}}
```

Phần văn bản trợ giúp nhắc đến `std::cmp::PartialOrd`, đây là một trait; chúng ta sẽ tìm hiểu về trait trong phần tiếp theo. Hiện tại, hãy biết rằng lỗi này cho biết phần thân của `largest` sẽ không hoạt động với mọi kiểu có thể là `T`. Vì muốn so sánh các giá trị kiểu `T` trong phần thân hàm, chúng ta chỉ có thể dùng những kiểu có giá trị sắp xếp được. Để hỗ trợ việc so sánh, thư viện chuẩn có trait `std::cmp::PartialOrd` mà bạn có thể triển khai cho các kiểu (xem Phụ lục C để biết thêm về trait này). Để sửa Liệt kê 10-5, chúng ta có thể làm theo gợi ý trong phần văn bản trợ giúp và giới hạn các kiểu hợp lệ cho `T` chỉ còn những kiểu triển khai `PartialOrd`. Khi đó, liệt kê sẽ biên dịch được, vì thư viện chuẩn triển khai `PartialOrd` cho cả `i32` và `char`.

### Trong định nghĩa struct

Chúng ta cũng có thể định nghĩa struct sử dụng tham số kiểu generic trong một hoặc nhiều trường bằng cú pháp `<>`. Liệt kê 10-6 định nghĩa một struct `Point<T>` để lưu các giá trị tọa độ `x` và `y` thuộc bất kỳ kiểu nào.

<Listing number="10-6" file-name="src/main.rs" caption="A `Point<T>` struct that holds `x` and `y` values of type `T`">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-06/src/main.rs}}
```

</Listing>

Cú pháp dùng generics trong định nghĩa struct tương tự cú pháp dùng trong định nghĩa hàm. Trước tiên, chúng ta khai báo tên tham số kiểu bên trong dấu ngoặc nhọn góc, ngay sau tên struct. Sau đó, chúng ta dùng kiểu generic trong định nghĩa struct tại vị trí thường chỉ định kiểu dữ liệu cụ thể.

Lưu ý rằng vì chỉ dùng một kiểu generic để định nghĩa `Point<T>`, nên định nghĩa này cho biết struct `Point<T>` generic trên một kiểu nào đó `T`, và các trường `x` và `y` _đều_ có cùng kiểu đó, bất kể kiểu ấy là gì. Nếu tạo một instance của `Point<T>` có các giá trị thuộc những kiểu khác nhau, như trong Liệt kê 10-7, mã của chúng ta sẽ không biên dịch được.

<Listing number="10-7" file-name="src/main.rs" caption="The fields `x` and `y` must be the same type because both have the same generic data type `T`.">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-07/src/main.rs}}
```

</Listing>

Trong ví dụ này, khi gán giá trị số nguyên `5` cho `x`, chúng ta cho trình biên dịch biết rằng kiểu generic `T` sẽ là kiểu số nguyên đối với instance `Point<T>` này. Sau đó, khi chỉ định `4.0` cho `y`, vốn được định nghĩa có cùng kiểu với `x`, chúng ta sẽ gặp lỗi không khớp kiểu như sau:

```console
{{#include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-07/output.txt}}
```

Để định nghĩa một struct `Point` trong đó `x` và `y` đều là generic nhưng có thể thuộc các kiểu khác nhau, chúng ta có thể dùng nhiều tham số kiểu generic. Ví dụ, trong Liệt kê 10-8, chúng ta thay đổi định nghĩa `Point` để nó generic trên các kiểu `T` và `U`, trong đó `x` thuộc kiểu `T` và `y` thuộc kiểu `U`.

<Listing number="10-8" file-name="src/main.rs" caption="A `Point<T, U>` generic over two types so that `x` and `y` can be values of different types">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-08/src/main.rs}}
```

</Listing>

Giờ đây, tất cả các instance của `Point` được hiển thị đều hợp lệ! Bạn có thể dùng bao nhiêu tham số kiểu generic tùy ý trong một định nghĩa, nhưng dùng nhiều hơn một vài tham số sẽ khiến mã khó đọc. Nếu bạn thấy mình cần nhiều kiểu generic trong mã, điều đó có thể cho thấy mã cần được cấu trúc lại thành các phần nhỏ hơn.

### Trong định nghĩa enum

Tương tự như với struct, chúng ta có thể định nghĩa enum để các biến thể của chúng chứa kiểu dữ liệu generic. Hãy xem lại enum `Option<T>` mà thư viện chuẩn cung cấp và chúng ta đã dùng trong Chương 6:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Định nghĩa này hẳn đã dễ hiểu hơn với bạn. Như bạn thấy, enum `Option<T>` generic trên kiểu `T` và có hai biến thể: `Some`, chứa một giá trị kiểu `T`, và biến thể `None`, không chứa giá trị nào. Bằng cách dùng enum `Option<T>`, chúng ta có thể biểu đạt khái niệm trừu tượng về một giá trị tùy chọn; và vì `Option<T>` là generic, chúng ta có thể dùng khái niệm này bất kể kiểu của giá trị tùy chọn là gì.

Enum cũng có thể dùng nhiều kiểu generic. Định nghĩa enum `Result` mà chúng ta đã dùng trong Chương 9 là một ví dụ:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Enum `Result` generic trên hai kiểu, `T` và `E`, và có hai biến thể: `Ok`, chứa một giá trị kiểu `T`, và `Err`, chứa một giá trị kiểu `E`. Định nghĩa này giúp chúng ta thuận tiện sử dụng enum `Result` ở bất cứ nơi nào có một thao tác có thể thành công (trả về một giá trị thuộc kiểu nào đó `T`) hoặc thất bại (trả về một lỗi thuộc kiểu nào đó `E`). Thực tế, chúng ta đã dùng enum này để mở một tệp trong Liệt kê 9-3, trong đó `T` được xác định là kiểu `std::fs::File` khi mở tệp thành công, còn `E` được xác định là kiểu `std::io::Error` khi có sự cố trong quá trình mở tệp.

Khi nhận thấy trong mã có nhiều định nghĩa struct hoặc enum chỉ khác nhau ở kiểu dữ liệu mà chúng chứa, bạn có thể tránh trùng lặp bằng cách dùng kiểu generic.

### Trong định nghĩa method

Chúng ta có thể triển khai method trên struct và enum (như đã làm trong Chương 5), đồng thời dùng kiểu generic trong các định nghĩa đó. Liệt kê 10-9 cho thấy struct `Point<T>` mà chúng ta đã định nghĩa trong Liệt kê 10-6, cùng với method tên `x` được triển khai cho struct này.

<Listing number="10-9" file-name="src/main.rs" caption="Implementing a method named `x` on the `Point<T>` struct that will return a reference to the `x` field of type `T`">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-09/src/main.rs}}
```

</Listing>

Ở đây, chúng ta đã định nghĩa một method tên `x` trên `Point<T>`, method này trả về một tham chiếu đến dữ liệu trong trường `x`.

Lưu ý rằng chúng ta phải khai báo `T` ngay sau `impl` để có thể dùng `T` nhằm chỉ định rằng chúng ta đang triển khai method trên kiểu `Point<T>`. Khi khai báo `T` là một kiểu generic sau `impl`, Rust có thể nhận biết rằng kiểu nằm trong dấu ngoặc nhọn góc ở `Point` là kiểu generic chứ không phải kiểu cụ thể. Chúng ta có thể chọn tên khác cho tham số generic này thay vì dùng tên tham số generic đã khai báo trong định nghĩa struct, nhưng dùng cùng một tên là theo quy ước. Nếu viết một method bên trong `impl` có khai báo kiểu generic, method đó sẽ được định nghĩa cho mọi instance của kiểu này, bất kể kiểu cụ thể nào được dùng thay cho kiểu generic.

Chúng ta cũng có thể chỉ định các ràng buộc đối với kiểu generic khi định nghĩa các phương thức trên kiểu đó. Ví dụ, ta có thể chỉ triển khai phương thức cho các thực thể `Point<f32>`, thay vì cho các thực thể `Point<T>` có kiểu generic bất kỳ. Trong Listing 10-10, ta dùng kiểu cụ thể `f32`, nghĩa là không khai báo kiểu nào sau `impl`.

<Listing number="10-10" file-name="src/main.rs" caption="An `impl` block that only applies to a struct with a particular concrete type for the generic type parameter `T`">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-10/src/main.rs:here}}
```

</Listing>

Đoạn mã này có nghĩa là kiểu `Point<f32>` sẽ có phương thức `distance_from_origin`; các thực thể khác của `Point<T>` mà `T` không thuộc kiểu `f32` sẽ không có phương thức này. Phương thức đo khoảng cách từ điểm của chúng ta đến điểm có tọa độ (0.0, 0.0) và sử dụng các phép toán chỉ có ở kiểu dấu phẩy động.

Các tham số kiểu generic trong định nghĩa struct không phải lúc nào cũng giống với những tham số bạn dùng trong chữ ký phương thức của chính struct đó. Listing 10-11 dùng các kiểu generic `X1` và `Y1` cho struct `Point`, còn `X2` và `Y2` cho chữ ký phương thức `mixup`, để ví dụ rõ ràng hơn. Phương thức tạo một thực thể `Point` mới với giá trị `x` từ `self` `Point` (thuộc kiểu `X1`) và giá trị `y` từ `Point` được truyền vào (thuộc kiểu `Y2`).

<Listing number="10-11" file-name="src/main.rs" caption="A method that uses generic types that are different from its struct’s definition">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-11/src/main.rs}}
```

</Listing>

Trong `main`, ta đã định nghĩa một `Point` có một `i32` cho `x` (với giá trị `5`) và một `f64` cho `y` (với giá trị `10.4`). Biến `p2` là một struct `Point` có một lát chuỗi cho `x` (với giá trị `"Hello"`) và một `char` cho `y` (với giá trị `c`). Gọi `mixup` trên `p1` với đối số `p2` cho ta `p3`, trong đó sẽ có một `i32` cho `x` vì `x` được lấy từ `p1`. Biến `p3` sẽ có một `char` cho `y` vì `y` được lấy từ `p2`. Lời gọi macro `println!` sẽ in ra `p3.x = 5, p3.y = c`.

Mục đích của ví dụ này là minh họa trường hợp một số tham số generic được khai báo cùng với `impl`, còn một số khác được khai báo trong định nghĩa phương thức. Ở đây, các tham số generic `X1` và `Y1` được khai báo sau `impl` vì chúng đi kèm với định nghĩa struct. Các tham số generic `X2` và `Y2` được khai báo sau `fn mixup` vì chúng chỉ liên quan đến phương thức.

### Hiệu năng của mã sử dụng kiểu generic

Có thể bạn đang thắc mắc liệu việc dùng tham số kiểu generic có gây tốn chi phí khi chạy hay không. Tin tốt là các kiểu generic không khiến chương trình chạy chậm hơn so với khi dùng các kiểu cụ thể.

Rust làm được điều này bằng cách thực hiện quá trình đơn hình hóa (monomorphization) mã sử dụng generic ngay tại thời điểm biên dịch. _Đơn hình hóa_ là quá trình chuyển mã generic thành mã cụ thể bằng cách điền vào các kiểu cụ thể được dùng khi biên dịch. Trong quá trình này, trình biên dịch thực hiện ngược lại các bước mà ta đã dùng để tạo hàm generic trong Listing 10-5: trình biên dịch xem xét tất cả các vị trí gọi mã generic và tạo mã cho các kiểu cụ thể mà mã generic được gọi với chúng.

Hãy xem cách hoạt động của quá trình này bằng cách dùng enum generic `Option<T>` trong thư viện chuẩn:

```rust
let integer = Some(5);
let float = Some(5.0);
```

Khi Rust biên dịch đoạn mã này, nó thực hiện đơn hình hóa. Trong quá trình đó, trình biên dịch đọc các giá trị đã được dùng trong các thực thể `Option<T>` và xác định hai loại `Option<T>`: một loại là `i32`, còn loại kia là `f64`. Vì vậy, trình biên dịch mở rộng định nghĩa generic của `Option<T>` thành hai định nghĩa chuyên biệt cho `i32` và `f64`, thay thế định nghĩa generic bằng các định nghĩa cụ thể tương ứng.

Phiên bản mã đã được đơn hình hóa trông tương tự như sau (trình biên dịch dùng các tên khác với những tên chúng ta dùng ở đây để minh họa):

<Listing file-name="src/main.rs">

```rust
enum Option_i32 {
    Some(i32),
    None,
}

enum Option_f64 {
    Some(f64),
    None,
}

fn main() {
    let integer = Option_i32::Some(5);
    let float = Option_f64::Some(5.0);
}
```

</Listing>

`Option<T>` generic được thay bằng các định nghĩa cụ thể do trình biên dịch tạo ra. Vì Rust biên dịch mã generic thành mã chỉ rõ kiểu trong từng thực thể, nên việc dùng generic không gây tốn chi phí khi chạy. Khi chạy, mã hoạt động giống hệt như thể ta đã tự viết riêng từng định nghĩa. Quá trình đơn hình hóa giúp generic của Rust cực kỳ hiệu quả khi chạy.