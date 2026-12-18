## Trait nâng cao

Chúng ta đã tìm hiểu về trait trong phần [“Định nghĩa hành vi dùng chung với
Trait”][traits]<!-- ignore --> ở Chương 10, nhưng chưa bàn đến những chi tiết
nâng cao hơn. Giờ đây, khi đã hiểu thêm về Rust, chúng ta có thể đi sâu vào
những chi tiết nhỏ.

<!-- Old headings. Do not remove or links may break. -->

<a id="specifying-placeholder-types-in-trait-definitions-with-associated-types"></a>
<a id="associated-types"></a>

### Định nghĩa Trait với Kiểu kết hợp

_Kiểu kết hợp_ (associated type) liên kết một kiểu giữ chỗ với một trait, để
các định nghĩa phương thức của trait có thể sử dụng những kiểu giữ chỗ này trong
chữ ký của chúng. Bên triển khai trait sẽ chỉ định kiểu cụ thể được dùng thay
cho kiểu giữ chỗ trong lần triển khai đó. Nhờ vậy, chúng ta có thể định nghĩa
một trait sử dụng một số kiểu mà không cần biết chính xác những kiểu đó là gì
cho đến khi trait được triển khai.

Chúng ta đã mô tả hầu hết các tính năng nâng cao trong chương này là những tính
năng hiếm khi cần dùng. Kiểu kết hợp nằm ở khoảng giữa: Chúng ít được dùng hơn
các tính năng được giải thích trong phần còn lại của cuốn sách, nhưng được dùng
nhiều hơn nhiều tính năng khác được bàn đến trong chương này.

Một ví dụ về trait có kiểu kết hợp là trait `Iterator` do thư viện chuẩn cung cấp.
Kiểu kết hợp này có tên là `Item` và đại diện cho kiểu của các giá trị mà kiểu
triển khai trait `Iterator` đang duyệt qua. Định nghĩa của trait `Iterator` như được
trình bày trong Liệt kê 20-13.

<Listing number="20-13" caption="The definition of the `Iterator` trait that has an associated type `Item`">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-13/src/lib.rs}}
```

</Listing>

Kiểu `Item` là một kiểu giữ chỗ, còn định nghĩa phương thức `next` cho thấy
phương thức này sẽ trả về các giá trị có kiểu `Option<Self::Item>`. Các bên triển khai trait
`Iterator` sẽ chỉ định kiểu cụ thể cho `Item`, và phương thức `next`
sẽ trả về một `Option` chứa một giá trị thuộc kiểu cụ thể đó.

Kiểu kết hợp có thể trông giống với generic, vì generic cho phép chúng ta định
nghĩa một hàm mà không cần chỉ định hàm đó có thể xử lý những kiểu nào. Để xem
sự khác biệt giữa hai khái niệm này, chúng ta sẽ xem cách triển khai trait
`Iterator` cho một kiểu có tên là `Counter`, trong đó chỉ định kiểu
`Item` là `u32`:

<Listing file-name="src/lib.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-22-iterator-on-counter/src/lib.rs:ch19}}
```

</Listing>

Cú pháp này có vẻ tương tự như generic. Vậy tại sao không định nghĩa trait
`Iterator` bằng generic như trong Liệt kê 20-14?

<Listing number="20-14" caption="A hypothetical definition of the `Iterator` trait using generics">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-14/src/lib.rs}}
```

</Listing>

Điểm khác biệt là khi dùng generic như trong Liệt kê 20-14, chúng ta phải chú
thích kiểu trong từng lần triển khai; vì chúng ta cũng có thể triển khai
`Iterator<String> for Counter` hoặc bất kỳ kiểu nào khác, nên có thể có nhiều lần triển khai
`Iterator` cho `Counter`. Nói cách khác, khi một trait có tham số generic, trait
đó có thể được triển khai nhiều lần cho cùng một kiểu, mỗi lần thay đổi các kiểu
cụ thể của tham số kiểu generic. Khi dùng phương thức `next` trên
`Counter`, chúng ta sẽ phải cung cấp chú thích kiểu để cho biết muốn dùng lần triển
khai `Iterator` nào.

Với kiểu kết hợp, chúng ta không cần chú thích kiểu, vì không thể triển khai một
trait nhiều lần cho cùng một kiểu. Trong Liệt kê 20-13, với định nghĩa dùng kiểu
kết hợp, chúng ta chỉ có thể chọn kiểu của `Item` một lần vì chỉ có thể có một
`impl Iterator for Counter`. Chúng ta không cần chỉ định rằng mình muốn một iterator gồm các giá trị
`u32` ở mọi nơi gọi `next` trên `Counter`.

Kiểu kết hợp cũng trở thành một phần trong hợp đồng của trait: Các bên triển
khai trait phải cung cấp một kiểu thay cho kiểu kết hợp giữ chỗ. Kiểu kết hợp
thường có tên mô tả cách sử dụng kiểu đó, và nên ghi lại kiểu kết hợp trong tài
liệu API.

<!-- Old headings. Do not remove or links may break. -->

<a id="default-generic-type-parameters-and-operator-overloading"></a>

### Dùng Tham số Generic Mặc định và Nạp chồng Toán tử

Khi dùng tham số kiểu generic, chúng ta có thể chỉ định một kiểu cụ thể mặc
định cho kiểu generic. Nhờ vậy, các bên triển khai trait không cần chỉ định kiểu
cụ thể nếu kiểu mặc định phù hợp. Bạn chỉ định kiểu mặc định khi khai báo một
kiểu generic bằng cú pháp `<PlaceholderType=ConcreteType>`.

Một tình huống rất phù hợp để dùng kỹ thuật này là _nạp chồng toán tử_, tức là
tùy chỉnh hành vi của một toán tử (chẳng hạn `+`) trong những trường hợp cụ thể.

Rust không cho phép bạn tạo toán tử riêng hoặc nạp chồng tùy ý các toán tử.
Tuy nhiên, bạn có thể nạp chồng các phép toán và trait tương ứng được liệt kê
trong `std::ops` bằng cách triển khai các trait gắn với toán tử đó. Ví dụ, trong Liệt kê
20-15, chúng ta nạp chồng toán tử `+` để cộng hai thực thể `Point` với nhau.
Chúng ta thực hiện việc này bằng cách triển khai trait `Add` cho một struct
`Point`.

<Listing number="20-15" file-name="src/main.rs" caption="Implementing the `Add` trait to overload the `+` operator for `Point` instances">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-15/src/main.rs}}
```

</Listing>

Phương thức `add` cộng các giá trị `x` của hai thực thể `Point` và các
giá trị `y` của hai thực thể `Point` để tạo một `Point` mới. Trait
`Add` có một kiểu kết hợp tên là `Output`, xác định kiểu được trả về từ phương
thức `add`.

Kiểu generic mặc định trong đoạn mã này nằm trong trait `Add`. Dưới đây là định
nghĩa của trait:

```rust
trait Add<Rhs=Self> {
    type Output;

    fn add(self, rhs: Rhs) -> Self::Output;
}
```

Đoạn mã này nhìn chung hẳn đã quen thuộc: một trait có một phương thức và một
kiểu kết hợp. Phần mới là `Rhs=Self`: cú pháp này được gọi là _tham số kiểu mặc định_.
Tham số kiểu generic `Rhs` (viết tắt của “right-hand side”, tức “vế phải”) xác định kiểu
của tham số `rhs` trong phương thức `add`. Nếu không chỉ định kiểu cụ thể cho
`Rhs` khi triển khai trait `Add`, kiểu của `Rhs` sẽ mặc định là
`Self`, tức kiểu mà chúng ta đang triển khai `Add` cho nó.

Khi triển khai `Add` cho `Point`, chúng ta dùng giá trị mặc định cho `Rhs` vì
muốn cộng hai thực thể `Point`. Hãy cùng xem một ví dụ triển khai trait
`Add` trong đó chúng ta muốn tùy chỉnh kiểu `Rhs` thay vì dùng giá trị mặc định.

Chúng ta có hai struct, `Millimeters` và `Meters`, chứa các giá trị theo những đơn
vị khác nhau. Việc bọc một kiểu hiện có trong một struct khác là cách gọi gọn của
_mẫu newtype_, được mô tả chi tiết hơn trong phần [“Triển khai Trait Bên ngoài
bằng Mẫu Newtype”][newtype]<!-- ignore -->. Chúng ta muốn cộng các giá trị tính
bằng milimét với các giá trị tính bằng mét và để phần triển khai `Add` thực
hiện phép chuyển đổi chính xác. Chúng ta có thể triển khai `Add` cho
`Millimeters` với `Meters` làm `Rhs`, như trong Liệt kê 20-16.

<Listing number="20-16" file-name="src/lib.rs" caption="Implementing the `Add` trait on `Millimeters` to add `Millimeters` and `Meters`">

```rust,noplayground
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-16/src/lib.rs}}
```

</Listing>

Để cộng `Millimeters` và `Meters`, chúng ta chỉ định `impl Add<Meters>` để đặt giá trị cho
tham số kiểu `Rhs`, thay vì dùng giá trị mặc định `Self`.

Bạn sẽ dùng kiểu mặc định theo hai cách chính:

1. Mở rộng một kiểu mà không làm hỏng mã hiện có
2. Cho phép tùy chỉnh trong những trường hợp cụ thể mà hầu hết người dùng không cần đến

Trait `Add` của thư viện chuẩn là một ví dụ cho mục đích thứ hai:
Thông thường, bạn sẽ cộng hai giá trị cùng kiểu, nhưng trait `Add` cho phép
tùy chỉnh nhiều hơn thế. Dùng tham số kiểu mặc định trong định nghĩa trait
`Add` có nghĩa là phần lớn thời gian bạn không cần chỉ định tham số bổ sung.
Nói cách khác, không cần viết thêm một chút mã khuôn mẫu khi triển khai, nhờ đó
trait dễ sử dụng hơn.

Mục đích thứ nhất cũng tương tự mục đích thứ hai nhưng theo chiều ngược lại:
Nếu muốn thêm một tham số kiểu vào một trait hiện có, bạn có thể đặt giá trị
mặc định cho tham số đó để mở rộng chức năng của trait mà không làm hỏng mã
triển khai hiện có.

<!-- Old headings. Do not remove or links may break. -->

<a id="fully-qualified-syntax-for-disambiguation-calling-methods-with-the-same-name"></a>
<a id="disambiguating-between-methods-with-the-same-name"></a>

### Phân biệt giữa các Phương thức Trùng tên

Rust không ngăn trait có phương thức trùng tên với phương thức của một trait
khác, cũng không ngăn bạn triển khai cả hai trait cho cùng một kiểu. Bạn cũng
có thể triển khai trực tiếp trên kiểu một phương thức có cùng tên với phương
thức của các trait.

Khi gọi các phương thức trùng tên, bạn cần cho Rust biết mình muốn dùng phương
thức nào. Hãy xem mã trong Liệt kê 20-17, trong đó chúng ta định nghĩa hai
trait, `Pilot` và `Wizard`, cả hai đều có phương thức tên là
`fly`. Sau đó, chúng ta triển khai cả hai trait cho kiểu `Human`, vốn đã có một
phương thức tên `fly` được triển khai trực tiếp. Mỗi phương thức `fly` thực hiện
một việc khác nhau.

<Listing number="20-17" file-name="src/main.rs" caption="Two traits are defined to have a `fly` method and are implemented on the `Human` type, and a `fly` method is implemented on `Human` directly.">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-17/src/main.rs:here}}
```

</Listing>

Khi gọi `fly` trên một thực thể của `Human`, trình biên dịch mặc định gọi
phương thức được triển khai trực tiếp trên kiểu, như trong Liệt kê 20-18.

<Listing number="20-18" file-name="src/main.rs" caption="Calling `fly` on an instance of `Human`">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-18/src/main.rs:here}}
```

</Listing>

Chạy đoạn mã này sẽ in ra `*waving arms furiously*`, cho thấy Rust đã gọi trực tiếp phương thức `fly` được triển khai trên `Human`.

Để gọi các phương thức `fly` từ trait `Pilot` hoặc trait `Wizard`, chúng ta cần dùng cú pháp tường minh hơn để chỉ rõ phương thức `fly` mà mình muốn gọi.
Listing 20-19 minh họa cú pháp này.

<Listing number="20-19" file-name="src/main.rs" caption="Specifying which trait’s `fly` method we want to call">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-19/src/main.rs:here}}
```

</Listing>

Việc đặt tên trait trước tên phương thức giúp Rust xác định rõ chúng ta muốn gọi cách triển khai nào của `fly`. Chúng ta cũng có thể viết `Human::fly(&person)`, tương đương với `person.fly()` mà chúng ta đã dùng trong Listing 20-19, nhưng cách này dài hơn một chút nếu không cần phân biệt.

Chạy đoạn mã này sẽ in ra:

```console
{{#include ../listings/ch20-advanced-features/listing-20-19/output.txt}}
```

Vì phương thức `fly` nhận tham số `self`, nếu có hai _kiểu_ cùng triển khai một _trait_, Rust có thể xác định cách triển khai trait nào cần dùng dựa trên kiểu của `self`.

Tuy nhiên, các hàm liên kết không phải là phương thức không có tham số `self`.
Khi có nhiều kiểu hoặc trait định nghĩa các hàm không phải phương thức trùng tên, Rust không phải lúc nào cũng biết bạn muốn kiểu nào, trừ khi bạn dùng cú pháp đầy đủ định danh. Ví dụ, trong Listing 20-20, chúng ta tạo một trait cho một trung tâm cứu hộ động vật muốn đặt tên tất cả chó con là Spot. Chúng ta tạo một trait `Animal` với hàm liên kết không phải phương thức `baby_name`. Trait `Animal` được triển khai cho struct `Dog`, đồng thời chúng ta cũng cung cấp trực tiếp một hàm liên kết không phải phương thức `baby_name` cho struct này.

<Listing number="20-20" file-name="src/main.rs" caption="A trait with an associated function and a type with an associated function of the same name that also implements the trait">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-20/src/main.rs}}
```

</Listing>

Chúng ta triển khai mã đặt tên Spot cho tất cả chó con trong hàm liên kết `baby_name` được định nghĩa trên `Dog`. Kiểu `Dog` cũng triển khai trait `Animal`, mô tả các đặc điểm chung của mọi loài động vật. Chó con được gọi là puppies, điều này được thể hiện trong phần triển khai trait `Animal` cho `Dog` trong hàm `baby_name` liên kết với trait `Animal`.

Trong `main`, chúng ta gọi hàm `Dog::baby_name`, hàm này gọi trực tiếp hàm liên kết được định nghĩa trên `Dog`. Đoạn mã này in ra:

```console
{{#include ../listings/ch20-advanced-features/listing-20-20/output.txt}}
```

Kết quả này không như chúng ta mong muốn. Chúng ta muốn gọi hàm `baby_name` thuộc trait `Animal` mà chúng ta đã triển khai cho `Dog`, để đoạn mã in ra `A baby dog is called a puppy`. Cách chỉ định tên trait mà chúng ta đã dùng trong Listing 20-19 không giúp ích trong trường hợp này; nếu đổi `main` thành đoạn mã trong Listing 20-21, chúng ta sẽ gặp lỗi biên dịch.

<Listing number="20-21" file-name="src/main.rs" caption="Attempting to call the `baby_name` function from the `Animal` trait, but Rust doesn’t know which implementation to use">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-21/src/main.rs:here}}
```

</Listing>

Vì `Animal::baby_name` không có tham số `self`, và có thể có những kiểu khác triển khai trait `Animal`, Rust không thể xác định cách triển khai nào của `Animal::baby_name` mà chúng ta muốn dùng. Chúng ta sẽ nhận được lỗi trình biên dịch sau:

```console
{{#include ../listings/ch20-advanced-features/listing-20-21/output.txt}}
```

Để phân biệt và cho Rust biết rằng chúng ta muốn dùng cách triển khai `Animal` cho `Dog`, chứ không phải cách triển khai `Animal` cho một kiểu khác, chúng ta cần dùng cú pháp đầy đủ định danh. Listing 20-22 minh họa cách dùng cú pháp này.

<Listing number="20-22" file-name="src/main.rs" caption="Using fully qualified syntax to specify that we want to call the `baby_name` function from the `Animal` trait as implemented on `Dog`">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-22/src/main.rs:here}}
```

</Listing>

Chúng ta cung cấp cho Rust một chú thích kiểu bên trong cặp dấu ngoặc nhọn góc, cho biết rằng mình muốn gọi phương thức `baby_name` từ trait `Animal` được triển khai trên `Dog`, bằng cách nói rằng ta muốn xem kiểu `Dog` là một `Animal` trong lời gọi hàm này. Đoạn mã này giờ sẽ in ra kết quả như mong muốn:

```console
{{#include ../listings/ch20-advanced-features/listing-20-22/output.txt}}
```

Nhìn chung, cú pháp đầy đủ định danh được viết như sau:

```rust,ignore
<Type as Trait>::function(receiver_if_method, next_arg, ...);
```

Với các hàm liên kết không phải phương thức, sẽ không có `receiver`:
Chỉ có danh sách các đối số khác. Bạn có thể dùng cú pháp đầy đủ định danh ở mọi nơi gọi hàm hoặc phương thức. Tuy nhiên, bạn được phép bỏ qua bất kỳ phần nào của cú pháp này nếu Rust có thể suy ra từ thông tin khác trong chương trình. Bạn chỉ cần dùng cú pháp dài dòng hơn này khi có nhiều cách triển khai trùng tên và Rust cần trợ giúp để xác định cách triển khai mà bạn muốn gọi.

<!-- Tiêu đề cũ. Không xóa nếu không các liên kết có thể bị hỏng. -->

<a id="using-supertraits-to-require-one-traits-functionality-within-another-trait"></a>

### Sử dụng supertrait

Đôi khi bạn có thể viết định nghĩa trait phụ thuộc vào một trait khác: để một kiểu triển khai trait thứ nhất, bạn muốn yêu cầu kiểu đó cũng phải triển khai trait thứ hai. Bạn làm vậy để định nghĩa trait có thể sử dụng các mục liên kết của trait thứ hai. Trait mà định nghĩa trait của bạn dựa vào được gọi là _supertrait_ của trait đó.

Ví dụ, giả sử chúng ta muốn tạo một trait `OutlinePrint` với phương thức `outline_print`, phương thức này sẽ in một giá trị đã cho với định dạng được bao quanh bởi các dấu hoa thị. Cụ thể, với một struct `Point` triển khai trait `Display` của thư viện chuẩn để cho ra `(x, y)`, khi gọi `outline_print` trên một thực thể `Point` có `1` là `x` và `3` là `y`, kết quả sẽ được in như sau:

```text
**********
*        *
* (1, 3) *
*        *
**********
```

Trong phần triển khai phương thức `outline_print`, chúng ta muốn dùng chức năng của trait `Display`. Vì vậy, chúng ta cần chỉ định rằng trait `OutlinePrint` chỉ hoạt động với các kiểu cũng triển khai `Display` và cung cấp chức năng mà `OutlinePrint` cần. Ta có thể làm điều đó trong định nghĩa trait bằng cách chỉ định `OutlinePrint: Display`. Kỹ thuật này tương tự như thêm trait bound vào trait. Listing 20-23 cho thấy một cách triển khai trait `OutlinePrint`.

<Listing number="20-23" file-name="src/main.rs" caption="Implementing the `OutlinePrint` trait that requires the functionality from `Display`">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-23/src/main.rs:here}}
```

</Listing>

Vì chúng ta đã chỉ định rằng `OutlinePrint` yêu cầu trait `Display`, nên ta có thể dùng hàm `to_string`, vốn được tự động triển khai cho mọi kiểu triển khai `Display`. Nếu thử dùng `to_string` mà không thêm dấu hai chấm và chỉ định trait `Display` sau tên trait, chúng ta sẽ gặp lỗi cho biết không tìm thấy phương thức có tên `to_string` cho kiểu `&Self` trong phạm vi hiện tại.

Hãy xem điều gì xảy ra khi thử triển khai `OutlinePrint` cho một kiểu không triển khai `Display`, chẳng hạn như struct `Point`:

<Listing file-name="src/main.rs">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-02-impl-outlineprint-for-point/src/main.rs:here}}
```

</Listing>

Chúng ta sẽ gặp lỗi cho biết cần có `Display` nhưng trait này chưa được triển khai:

```console
{{#include ../listings/ch20-advanced-features/no-listing-02-impl-outlineprint-for-point/output.txt}}
```

Để khắc phục, chúng ta triển khai `Display` cho `Point` và thỏa mãn ràng buộc mà `OutlinePrint` yêu cầu, như sau:

<Listing file-name="src/main.rs">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-03-impl-display-for-point/src/main.rs:here}}
```

</Listing>

Sau đó, việc triển khai trait `OutlinePrint` cho `Point` sẽ biên dịch thành công, và chúng ta có thể gọi `outline_print` trên một thực thể `Point` để hiển thị nó bên trong một đường viền bằng dấu hoa thị.

<!-- Tiêu đề cũ. Không xóa nếu không các liên kết có thể bị hỏng. -->

<a id="using-the-newtype-pattern-to-implement-external-traits-on-external-types"></a>
<a id="using-the-newtype-pattern-to-implement-external-traits"></a>

### Triển khai external trait bằng mẫu newtype

Trong phần [“Triển khai trait cho một kiểu”][implementing-a-trait-on-a-type]<!--
ignore --> ở Chương 10, chúng ta đã đề cập đến orphan rule, quy tắc quy định rằng ta chỉ được phép triển khai một trait cho một kiểu nếu trait đó, kiểu đó hoặc cả hai đều thuộc crate của chúng ta. Có thể vượt qua hạn chế này bằng mẫu newtype, tức là tạo một kiểu mới trong một tuple struct. (Chúng ta đã tìm hiểu tuple struct trong phần [“Tạo các kiểu khác nhau bằng tuple struct”][tuple-structs]<!-- ignore --> ở Chương 5.) Tuple struct sẽ có một trường và đóng vai trò như một lớp bọc mỏng quanh kiểu mà chúng ta muốn triển khai trait. Khi đó, kiểu bọc thuộc crate của chúng ta, nên ta có thể triển khai trait cho kiểu bọc. _Newtype_ là một thuật ngữ bắt nguồn từ ngôn ngữ lập trình Haskell. Mẫu này không gây ra mức phạt hiệu năng runtime, và kiểu bọc sẽ được loại bỏ trong quá trình biên dịch.

Ví dụ, giả sử chúng ta muốn triển khai `Display` cho `Vec<T>`, nhưng orphan rule không cho phép làm trực tiếp vì trait `Display` và kiểu `Vec<T>` được định nghĩa bên ngoài crate của chúng ta. Ta có thể tạo một struct `Wrapper` chứa một thực thể `Vec<T>`; sau đó, ta có thể triển khai `Display` cho `Wrapper` và dùng giá trị `Vec<T>`, như trong Listing 20-24.

<Listing number="20-24" file-name="src/main.rs" caption="Creating a `Wrapper` type around `Vec<String>` to implement `Display`">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-24/src/main.rs}}
```

</Listing>

Phần triển khai `Display` dùng `self.0` để truy cập `Vec<T>` bên trong, vì `Wrapper` là tuple struct và `Vec<T>` là phần tử ở chỉ mục 0 trong tuple. Sau đó, chúng ta có thể dùng chức năng của trait `Display` trên `Wrapper`.

Nhược điểm của việc sử dụng kỹ thuật này là `Wrapper` là một kiểu mới, nên nó
không có các phương thức của giá trị mà nó đang chứa. Chúng ta sẽ phải triển khai
tất cả các phương thức của `Vec<T>` trực tiếp trên `Wrapper` sao cho các phương thức
ủy quyền cho `self.0`, nhờ đó chúng ta có thể xem `Wrapper` chính xác như một
`Vec<T>`. Nếu muốn kiểu mới có mọi phương thức mà kiểu bên trong có,
triển khai trait `Deref` trên `Wrapper` để trả về kiểu bên trong sẽ
là một giải pháp (chúng ta đã thảo luận về việc triển khai trait `Deref` trong phần [“Xem
Smart Pointer như các tham chiếu thông thường”][smart-pointer-deref]<!-- ignore -->
ở Chương 15). Nếu không muốn kiểu `Wrapper` có tất cả các
phương thức của kiểu bên trong—ví dụ, để giới hạn hành vi của kiểu `Wrapper`—chúng ta sẽ
phải tự triển khai chỉ những phương thức mình muốn.

Mẫu newtype này cũng hữu ích ngay cả khi không liên quan đến trait. Hãy
chuyển sang chủ đề khác và tìm hiểu một số cách nâng cao để tương tác với hệ thống kiểu của Rust.

[newtype]: ch20-02-advanced-traits.html#implementing-external-traits-with-the-newtype-pattern
[implementing-a-trait-on-a-type]: ch10-02-traits.html#implementing-a-trait-on-a-type
[traits]: ch10-02-traits.html
[smart-pointer-deref]: ch15-02-deref.html#treating-smart-pointers-like-regular-references
[tuple-structs]: ch05-01-defining-structs.html#creating-different-types-with-tuple-structs