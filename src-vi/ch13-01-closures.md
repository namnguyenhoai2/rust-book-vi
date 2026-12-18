<!-- Old headings. Do not remove or links may break. -->

<a id="closures-anonymous-functions-that-can-capture-their-environment"></a>
<a id="closures-anonymous-functions-that-capture-their-environment"></a>

## Closure

Closure trong Rust là các hàm ẩn danh mà bạn có thể lưu vào một biến hoặc truyền làm đối số cho các hàm khác. Bạn có thể tạo closure ở một nơi rồi gọi closure ở nơi khác để đánh giá nó trong một ngữ cảnh khác. Không giống như hàm, closure có thể capture các giá trị từ phạm vi nơi chúng được định nghĩa. Chúng ta sẽ minh họa cách những tính năng này của closure cho phép tái sử dụng code và tùy chỉnh hành vi.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-an-abstraction-of-behavior-with-closures"></a>
<a id="refactoring-using-functions"></a>
<a id="refactoring-with-closures-to-store-code"></a>
<a id="capturing-the-environment-with-closures"></a>

### Capture môi trường

Trước tiên, chúng ta sẽ xem xét cách dùng closure để capture các giá trị từ môi trường nơi chúng được định nghĩa nhằm sử dụng sau này. Tình huống như sau: Thỉnh thoảng, công ty áo phông của chúng ta sẽ tặng một chiếc áo phiên bản giới hạn độc quyền cho một người trong danh sách gửi thư để quảng bá. Những người trong danh sách gửi thư có thể tùy chọn thêm màu yêu thích vào hồ sơ của mình. Nếu người được chọn nhận áo miễn phí đã đặt màu yêu thích, họ sẽ nhận áo màu đó. Nếu người đó chưa chỉ định màu yêu thích, họ sẽ nhận chiếc áo có màu mà công ty hiện đang có nhiều nhất.

Có nhiều cách để triển khai việc này. Trong ví dụ này, chúng ta sẽ dùng một enum có tên `ShirtColor` với các variant `Red` và `Blue` (để đơn giản, giới hạn số màu hiện có). Chúng ta biểu diễn hàng tồn kho của công ty bằng một struct `Inventory`, có một trường tên là `shirts` chứa một `Vec<ShirtColor>` đại diện cho màu áo hiện còn trong kho. Phương thức `giveaway` được định nghĩa trên `Inventory` nhận tùy chọn màu áo mà người thắng nhận áo miễn phí yêu thích, rồi trả về màu áo người đó sẽ nhận. Cách thiết lập này được trình bày trong Listing 13-1.

<Listing number="13-1" file-name="src/main.rs" caption="Shirt company giveaway situation">

```rust,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-01/src/main.rs}}
```

</Listing>

`store` được định nghĩa trong `main` còn hai chiếc áo xanh dương và một chiếc áo đỏ để phân phát trong đợt khuyến mãi phiên bản giới hạn này. Chúng ta gọi phương thức `giveaway` cho một người dùng thích áo đỏ và một người dùng không có sở thích màu áo.

Một lần nữa, có nhiều cách để triển khai đoạn code này. Ở đây, để tập trung vào closure, chúng ta chỉ sử dụng những khái niệm đã học, ngoại trừ phần thân của phương thức `giveaway` có dùng closure. Trong phương thức `giveaway`, chúng ta nhận sở thích của người dùng dưới dạng tham số kiểu `Option<ShirtColor>` và gọi phương thức `unwrap_or_else` trên `user_preference`. [Phương thức `unwrap_or_else` trên
`Option<T>`][unwrap-or-else]<!-- ignore --> được định nghĩa trong thư viện chuẩn.
Phương thức này nhận một đối số: một closure không có đối số và trả về một giá trị `T` (cùng kiểu với giá trị được lưu trong variant `Some` của `Option<T>`, trong trường hợp này là `ShirtColor`). Nếu `Option<T>` là variant `Some`, `unwrap_or_else` trả về giá trị bên trong `Some`. Nếu `Option<T>` là variant `None`, `unwrap_or_else` gọi closure và trả về giá trị mà closure trả về.

Chúng ta chỉ định biểu thức closure `|| self.most_stocked()` làm đối số cho `unwrap_or_else`. Đây là một closure không nhận tham số (nếu closure có tham số, chúng sẽ xuất hiện giữa hai dấu gạch đứng). Phần thân của closure gọi `self.most_stocked()`. Chúng ta định nghĩa closure ở đây, còn phần triển khai của `unwrap_or_else` sẽ đánh giá closure sau nếu cần kết quả này.

Chạy đoạn code này sẽ in ra:

```console
{{#include ../listings/ch13-functional-features/listing-13-01/output.txt}}
```

Một điểm thú vị ở đây là chúng ta đã truyền một closure gọi `self.most_stocked()` trên thực thể `Inventory` hiện tại. Thư viện chuẩn không cần biết gì về các kiểu `Inventory` hoặc `ShirtColor` mà chúng ta định nghĩa, hay logic chúng ta muốn dùng trong tình huống này. Closure capture một tham chiếu bất biến đến thực thể `self` `Inventory` và truyền tham chiếu đó cùng với code mà chúng ta chỉ định cho phương thức `unwrap_or_else`. Mặt khác, hàm không thể capture môi trường theo cách này.

<!-- Old headings. Do not remove or links may break. -->

<a id="closure-type-inference-and-annotation"></a>

### Suy luận và chú thích kiểu của closure

Còn có nhiều điểm khác biệt giữa hàm và closure. Closure thường không yêu cầu bạn chú thích kiểu của tham số hoặc giá trị trả về như hàm `fn`. Hàm cần có chú thích kiểu vì kiểu là một phần của interface tường minh được cung cấp cho người dùng. Việc định nghĩa interface một cách chặt chẽ rất quan trọng để đảm bảo mọi người đều thống nhất về kiểu giá trị mà hàm sử dụng và trả về. Mặt khác, closure không được dùng trong một interface được cung cấp như vậy: Chúng được lưu trong biến và được sử dụng mà không cần đặt tên hay cung cấp cho người dùng thư viện.

Closure thường ngắn và chỉ phù hợp trong một ngữ cảnh hẹp, thay vì trong bất kỳ tình huống nào. Trong những ngữ cảnh giới hạn này, compiler có thể suy luận kiểu của tham số và kiểu trả về, tương tự như cách compiler có thể suy luận kiểu của hầu hết các biến (hiếm khi compiler cũng cần chú thích kiểu cho closure).

Tương tự như với biến, chúng ta có thể thêm chú thích kiểu nếu muốn tăng tính tường minh và rõ ràng, đổi lại code sẽ dài hơn mức thực sự cần thiết. Chú thích kiểu cho closure sẽ có dạng như định nghĩa trong Listing 13-2. Trong ví dụ này, chúng ta định nghĩa closure rồi lưu vào một biến, thay vì định nghĩa closure ngay tại vị trí truyền nó làm đối số như trong Listing 13-1.

<Listing number="13-2" file-name="src/main.rs" caption="Adding optional type annotations of the parameter and return value types in the closure">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-02/src/main.rs:here}}
```

</Listing>

Khi có thêm chú thích kiểu, cú pháp của closure trông giống cú pháp của hàm hơn. Ở đây, để so sánh, chúng ta định nghĩa một hàm cộng 1 vào tham số và một closure có cùng hành vi. Chúng ta thêm một vài dấu cách để căn chỉnh các phần tương ứng. Ví dụ này cho thấy cú pháp closure tương tự cú pháp hàm, ngoại trừ việc dùng dấu gạch đứng và lượng cú pháp có thể lược bỏ:

```rust,ignore
fn  add_one_v1   (x: u32) -> u32 { x + 1 }
let add_one_v2 = |x: u32| -> u32 { x + 1 };
let add_one_v3 = |x|             { x + 1 };
let add_one_v4 = |x|               x + 1  ;
```

Dòng đầu tiên là định nghĩa hàm, còn dòng thứ hai là định nghĩa closure có đầy đủ chú thích kiểu. Ở dòng thứ ba, chúng ta bỏ chú thích kiểu khỏi định nghĩa closure. Ở dòng thứ tư, chúng ta bỏ dấu ngoặc nhọn, vốn không bắt buộc vì phần thân closure chỉ có một biểu thức. Đây đều là những định nghĩa hợp lệ và sẽ tạo ra cùng một hành vi khi được gọi. Các dòng `add_one_v3` và `add_one_v4` yêu cầu closure phải được đánh giá thì mới có thể biên dịch, vì các kiểu sẽ được suy luận từ cách sử dụng chúng. Điều này tương tự như việc `let v = Vec::new();` cần có chú thích kiểu hoặc giá trị thuộc một kiểu nào đó được chèn vào `Vec` để Rust có thể suy luận kiểu.

Với định nghĩa closure, compiler sẽ suy luận một kiểu cụ thể cho từng tham số và giá trị trả về. Chẳng hạn, Listing 13-3 trình bày định nghĩa một closure ngắn chỉ trả về giá trị nhận được làm tham số. Closure này không có ích gì mấy ngoài mục đích của ví dụ này. Lưu ý rằng chúng ta không thêm chú thích kiểu nào vào định nghĩa. Vì không có chú thích kiểu, ban đầu chúng ta có thể gọi closure với kiểu bất kỳ; ở đây, chúng ta gọi nó với `String`. Nếu sau đó thử gọi `example_closure` với một số nguyên, chúng ta sẽ gặp lỗi.

<Listing number="13-3" file-name="src/main.rs" caption="Attempting to call a closure whose types are inferred with two different types">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-03/src/main.rs:here}}
```

</Listing>

Compiler báo lỗi sau:

```console
{{#include ../listings/ch13-functional-features/listing-13-03/output.txt}}
```

Lần đầu gọi `example_closure` với giá trị `String`, compiler suy luận kiểu của `x` và kiểu trả về của closure là `String`. Những kiểu này sau đó được cố định cho closure trong `example_closure`, và chúng ta gặp lỗi kiểu khi thử dùng một kiểu khác với cùng closure.

### Capture tham chiếu hoặc chuyển quyền sở hữu

Closure có thể capture giá trị từ môi trường theo ba cách, tương ứng trực tiếp với ba cách một hàm có thể nhận tham số: mượn bất biến, mượn khả biến và nhận quyền sở hữu. Closure sẽ quyết định dùng cách nào trong số này dựa trên cách phần thân hàm sử dụng các giá trị được capture.

Trong Listing 13-4, chúng ta định nghĩa một closure capture tham chiếu bất biến đến vector có tên `list`, vì closure chỉ cần tham chiếu bất biến để in giá trị.

<Listing number="13-4" file-name="src/main.rs" caption="Defining and calling a closure that captures an immutable reference">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-04/src/main.rs}}
```

</Listing>

Ví dụ này cũng cho thấy một biến có thể gắn với định nghĩa closure, rồi sau đó chúng ta có thể gọi closure bằng tên biến kèm dấu ngoặc đơn, như thể tên biến là tên hàm.

Vì có thể có nhiều tham chiếu bất biến đến `list` cùng lúc, nên `list` vẫn có thể được truy cập từ code trước khi định nghĩa closure, sau khi định nghĩa closure nhưng trước khi gọi closure, và sau khi gọi closure. Đoạn code này biên dịch, chạy và in ra:

```console
{{#include ../listings/ch13-functional-features/listing-13-04/output.txt}}
```

Tiếp theo, trong Listing 13-5, chúng ta thay đổi phần thân closure để thêm một phần tử vào vector `list`. Lúc này, closure capture một tham chiếu khả biến.

<Listing number="13-5" file-name="src/main.rs" caption="Defining and calling a closure that captures a mutable reference">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-05/src/main.rs}}
```

</Listing>

Đoạn code này biên dịch, chạy và in ra:

```console
{{#include ../listings/ch13-functional-features/listing-13-05/output.txt}}
```

Lưu ý rằng giờ đây không còn `println!` giữa phần định nghĩa và lời gọi của closure `borrows_mutably`: Khi định nghĩa `borrows_mutably`, nó capture một mutable reference đến `list`. Chúng ta không dùng lại closure sau khi gọi, nên mutable borrow kết thúc. Giữa lúc định nghĩa và gọi closure, không thể có immutable borrow để in, vì khi đã có mutable borrow thì không được có borrow nào khác. Hãy thử thêm một `println!` ở đó để xem thông báo lỗi bạn nhận được!

Nếu muốn buộc closure nhận quyền sở hữu các giá trị mà nó sử dụng trong môi trường, dù phần thân closure không thực sự cần quyền sở hữu, bạn có thể dùng từ khóa `move` trước danh sách tham số.

Kỹ thuật này chủ yếu hữu ích khi truyền closure cho một thread mới để chuyển dữ liệu sang thread đó và thread mới sở hữu dữ liệu. Chúng ta sẽ thảo luận chi tiết về thread và lý do bạn có thể muốn dùng chúng ở Chương 16 khi nói về concurrency, nhưng trước tiên, hãy tìm hiểu sơ lược cách khởi chạy thread mới bằng closure cần từ khóa `move`. Listing 13-6 cho thấy Listing 13-4 đã được chỉnh sửa để in vector trong một thread mới thay vì thread chính.

<Listing number="13-6" file-name="src/main.rs" caption="Using `move` to force the closure for the thread to take ownership of `list`">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-06/src/main.rs}}
```

</Listing>

Chúng ta khởi chạy một thread mới và truyền cho thread một closure làm đối số để chạy. Phần thân closure in danh sách ra. Trong Listing 13-4, closure chỉ capture `list` bằng immutable reference vì đó là mức truy cập tối thiểu cần có để in `list`. Trong ví dụ này, dù phần thân closure vẫn chỉ cần immutable reference, chúng ta cần chỉ định rằng `list` phải được chuyển vào closure bằng cách đặt từ khóa `move` ở đầu phần định nghĩa closure. Nếu thread chính thực hiện thêm thao tác trước khi gọi `join` trên thread mới, thread mới có thể kết thúc trước khi thread chính hoàn tất phần còn lại, hoặc thread chính có thể kết thúc trước. Nếu thread chính vẫn sở hữu `list` nhưng kết thúc trước thread mới và drop `list`, immutable reference trong thread sẽ không còn hợp lệ. Vì vậy, compiler yêu cầu chuyển `list` vào closure được truyền cho thread mới để reference vẫn hợp lệ. Hãy thử xóa từ khóa `move` hoặc dùng `list` trong thread chính sau khi định nghĩa closure để xem bạn nhận được lỗi compiler nào!

<!-- Các tiêu đề cũ. Không xóa, nếu không liên kết có thể bị hỏng. -->

<a id="storing-closures-using-generic-parameters-and-the-fn-traits"></a>
<a id="limitations-of-the-cacher-implementation"></a>
<a id="moving-captured-values-out-of-the-closure-and-the-fn-traits"></a>
<a id="moving-captured-values-out-of-closures-and-the-fn-traits"></a>

### Chuyển các giá trị đã capture ra khỏi closure

Sau khi closure capture một reference hoặc capture quyền sở hữu một giá trị từ môi trường nơi closure được định nghĩa (do đó ảnh hưởng đến việc có giá trị nào được chuyển _vào_ closure hay không), phần mã trong thân closure sẽ xác định điều gì xảy ra với các reference hoặc giá trị khi closure được thực thi sau đó (do đó ảnh hưởng đến việc có giá trị nào được chuyển _ra khỏi_ closure hay không).

Phần thân closure có thể thực hiện bất kỳ việc nào sau đây: chuyển một giá trị đã capture ra khỏi closure, thay đổi giá trị đã capture, không chuyển cũng không thay đổi giá trị, hoặc ngay từ đầu không capture gì từ môi trường.

Cách closure capture và xử lý các giá trị từ môi trường ảnh hưởng đến những trait mà closure triển khai; trait là cách các hàm và struct chỉ định những kiểu closure mà chúng có thể sử dụng. Closure sẽ tự động triển khai một, hai hoặc cả ba trait `Fn` này theo hướng bổ sung, tùy thuộc vào cách phần thân closure xử lý các giá trị:

* `FnOnce` áp dụng cho các closure chỉ có thể được gọi một lần. Mọi closure đều triển khai ít nhất trait này vì closure nào cũng có thể được gọi. Closure chuyển các giá trị đã capture ra khỏi phần thân sẽ chỉ triển khai `FnOnce`, chứ không triển khai các trait `Fn` khác, vì nó chỉ có thể được gọi một lần.
* `FnMut` áp dụng cho các closure không chuyển các giá trị đã capture ra khỏi phần thân nhưng có thể thay đổi các giá trị đã capture. Các closure này có thể được gọi nhiều lần.
* `Fn` áp dụng cho các closure không chuyển các giá trị đã capture ra khỏi phần thân và không thay đổi các giá trị đã capture, cũng như các closure không capture gì từ môi trường. Có thể gọi các closure này nhiều lần mà không thay đổi môi trường của chúng; điều này quan trọng trong những trường hợp như gọi một closure nhiều lần đồng thời.

Hãy xem định nghĩa của phương thức `unwrap_or_else` trên `Option<T>` mà chúng ta đã dùng trong Listing 13-1:

```rust,ignore
impl<T> Option<T> {
    pub fn unwrap_or_else<F>(self, f: F) -> T
    where
        F: FnOnce() -> T
    {
        match self {
            Some(x) => x,
            None => f(),
        }
    }
}
```

Hãy nhớ rằng `T` là kiểu generic đại diện cho kiểu của giá trị trong biến thể `Some` của một `Option`. Kiểu đó, `T`, cũng là kiểu trả về của hàm `unwrap_or_else`: Chẳng hạn, mã gọi `unwrap_or_else` trên một `Option<String>` sẽ nhận được một `String`.

Tiếp theo, hãy lưu ý rằng hàm `unwrap_or_else` có thêm tham số kiểu generic `F`. Kiểu `F` là kiểu của tham số có tên `f`, tức closure mà chúng ta truyền vào khi gọi `unwrap_or_else`.

Trait bound được chỉ định cho kiểu generic `F` là `FnOnce() -> T`, nghĩa là `F` phải có thể được gọi một lần, không nhận đối số nào và trả về một `T`. Dùng `FnOnce` trong trait bound thể hiện ràng buộc rằng `unwrap_or_else` sẽ không gọi `f` nhiều hơn một lần. Trong phần thân của `unwrap_or_else`, ta thấy rằng nếu `Option` là `Some`, `f` sẽ không được gọi. Nếu `Option` là `None`, `f` sẽ được gọi một lần. Vì mọi closure đều triển khai `FnOnce`, `unwrap_or_else` chấp nhận cả ba loại closure và linh hoạt hết mức có thể.

> Lưu ý: Nếu việc cần làm không đòi hỏi capture giá trị từ môi trường, chúng ta có thể dùng tên hàm thay cho closure ở nơi cần một thứ triển khai một trong các trait `Fn`. Ví dụ, với giá trị `Option<Vec<T>>`, chúng ta có thể gọi `unwrap_or_else(Vec::new)` để lấy một vector rỗng mới nếu giá trị đó là `None`. Compiler tự động triển khai trait `Fn` phù hợp cho một định nghĩa hàm.

Giờ hãy xem phương thức trong thư viện chuẩn `sort_by_key`, được định nghĩa trên các slice, để biết nó khác `unwrap_or_else` như thế nào và vì sao `sort_by_key` dùng `FnMut` thay vì `FnOnce` làm trait bound. Closure nhận một đối số là reference đến phần tử hiện tại trong slice đang được xét và trả về giá trị kiểu `K` có thể so sánh theo thứ tự. Hàm này hữu ích khi bạn muốn sắp xếp một slice theo một thuộc tính cụ thể của từng phần tử. Trong Listing 13-7, chúng ta có danh sách các thực thể `Rectangle` và dùng `sort_by_key` để sắp xếp chúng theo thuộc tính `width` từ thấp đến cao.

<Listing number="13-7" file-name="src/main.rs" caption="Using `sort_by_key` to order rectangles by width">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-07/src/main.rs}}
```

</Listing>

Mã này in ra:

```console
{{#include ../listings/ch13-functional-features/listing-13-07/output.txt}}
```

Lý do `sort_by_key` được định nghĩa để nhận một closure `FnMut` là vì nó gọi closure nhiều lần: một lần cho mỗi phần tử trong slice. Closure `|r|
r.width` không capture, thay đổi hay chuyển thứ gì ra khỏi môi trường, nên đáp ứng các yêu cầu của trait bound.

Ngược lại, Listing 13-8 cho thấy một ví dụ về closure chỉ triển khai trait `FnOnce`, vì nó chuyển một giá trị ra khỏi môi trường. Compiler sẽ không cho phép chúng ta dùng closure này với `sort_by_key`.

<Listing number="13-8" file-name="src/main.rs" caption="Attempting to use an `FnOnce` closure with `sort_by_key`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-08/src/main.rs}}
```

</Listing>

Đây là một cách làm gượng ép, rắc rối (và không hoạt động) để thử đếm số lần `sort_by_key` gọi closure khi sắp xếp `list`. Đoạn mã này cố đếm bằng cách đẩy `value`—một `String` từ môi trường của closure—vào vector `sort_operations`. Closure capture `value` rồi chuyển `value` ra khỏi closure bằng cách chuyển quyền sở hữu `value` cho vector `sort_operations`. Closure này chỉ có thể được gọi một lần; nếu thử gọi lần thứ hai thì sẽ không hoạt động, vì `value` sẽ không còn trong môi trường để được đẩy vào `sort_operations` lần nữa! Vì vậy, closure này chỉ triển khai `FnOnce`. Khi thử biên dịch đoạn mã này, chúng ta nhận được lỗi cho biết không thể chuyển `value` ra khỏi closure vì closure phải triển khai `FnMut`:

```console
{{#include ../listings/ch13-functional-features/listing-13-08/output.txt}}
```

Lỗi chỉ đến dòng trong phần thân closure chuyển `value` ra khỏi môi trường. Để sửa lỗi này, chúng ta cần thay đổi phần thân closure sao cho không chuyển giá trị nào ra khỏi môi trường. Giữ một bộ đếm trong môi trường và tăng giá trị của nó trong phần thân closure là cách đơn giản hơn để đếm số lần closure được gọi. Closure trong Listing 13-9 hoạt động với `sort_by_key` vì nó chỉ capture một mutable reference đến bộ đếm `num_sort_operations`, nên có thể được gọi nhiều lần.

<Listing number="13-9" file-name="src/main.rs" caption="Using an `FnMut` closure with `sort_by_key` is allowed.">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-09/src/main.rs}}
```

</Listing>

Các trait `Fn` rất quan trọng khi định nghĩa hoặc sử dụng các hàm hay kiểu có sử dụng closure. Trong phần tiếp theo, chúng ta sẽ thảo luận về iterator. Nhiều phương thức của iterator nhận closure làm đối số, vì vậy hãy ghi nhớ những chi tiết này về closure khi tiếp tục nhé!

[unwrap-or-else]: ../std/option/enum.Option.html#method.unwrap_or_else