## Rust không an toàn

Tất cả đoạn mã mà chúng ta đã thảo luận cho đến nay đều có các đảm bảo an toàn bộ nhớ của Rust được thực thi tại thời điểm biên dịch. Tuy nhiên, Rust còn có một ngôn ngữ thứ hai ẩn bên trong, không thực thi các đảm bảo an toàn bộ nhớ này: ngôn ngữ đó được gọi là _Rust không an toàn_ (unsafe Rust) và hoạt động giống như Rust thông thường, nhưng cung cấp cho chúng ta những siêu năng lực bổ sung.

Rust không an toàn tồn tại vì bản chất của phân tích tĩnh là thận trọng. Khi trình biên dịch cố xác định liệu đoạn mã có tuân thủ các đảm bảo hay không, tốt hơn hết là nó từ chối một số chương trình hợp lệ còn hơn chấp nhận một số chương trình không hợp lệ. Dù đoạn mã _có thể_ ổn, nếu trình biên dịch Rust không có đủ thông tin để chắc chắn, nó sẽ từ chối đoạn mã đó. Trong những trường hợp này, bạn có thể dùng mã không an toàn để nói với trình biên dịch: “Cứ tin tôi, tôi biết mình đang làm gì.” Tuy nhiên, xin lưu ý rằng bạn phải tự chịu rủi ro khi dùng Rust không an toàn: Nếu dùng mã không an toàn không đúng cách, các vấn đề do mất an toàn bộ nhớ có thể xảy ra, chẳng hạn như giải tham chiếu con trỏ null.

Một lý do khác khiến Rust có một bản ngã không an toàn là phần cứng máy tính nền tảng vốn dĩ không an toàn. Nếu Rust không cho phép bạn thực hiện các thao tác không an toàn, bạn sẽ không thể thực hiện một số tác vụ nhất định. Rust cần cho phép bạn lập trình hệ thống mức thấp, chẳng hạn như tương tác trực tiếp với hệ điều hành hoặc thậm chí tự viết hệ điều hành. Làm việc với lập trình hệ thống mức thấp là một trong những mục tiêu của ngôn ngữ này. Hãy cùng tìm hiểu những gì chúng ta có thể làm với Rust không an toàn và cách thực hiện.

<!-- Old headings. Do not remove or links may break. -->

<a id="unsafe-superpowers"></a>

### Thực hiện các siêu năng lực không an toàn

Để chuyển sang Rust không an toàn, hãy dùng từ khóa `unsafe` rồi bắt đầu một khối mới chứa mã không an toàn. Trong Rust không an toàn, bạn có thể thực hiện năm thao tác mà không thể làm trong Rust an toàn; chúng ta gọi đó là _siêu năng lực không an toàn_. Những siêu năng lực này bao gồm khả năng:

1. Giải tham chiếu một con trỏ thô.
1. Gọi một hàm hoặc phương thức không an toàn.
1. Truy cập hoặc sửa đổi một biến static có thể thay đổi.
1. Triển khai một trait không an toàn.
1. Truy cập các trường của `union`.

Điều quan trọng là phải hiểu rằng `unsafe` không tắt borrow checker hay vô hiệu hóa bất kỳ kiểm tra an toàn nào khác của Rust: Nếu bạn dùng một tham chiếu trong mã không an toàn, tham chiếu đó vẫn được kiểm tra. Từ khóa `unsafe` chỉ cho phép bạn dùng năm tính năng này, vốn không được trình biên dịch kiểm tra về tính an toàn bộ nhớ. Bạn vẫn sẽ có được một mức độ an toàn nhất định bên trong khối không an toàn.

Ngoài ra, `unsafe` không có nghĩa là mã bên trong khối nhất thiết nguy hiểm hoặc chắc chắn sẽ gặp vấn đề về an toàn bộ nhớ: Mục đích là để bạn, với tư cách lập trình viên, đảm bảo rằng mã bên trong khối `unsafe` truy cập bộ nhớ theo cách hợp lệ.

Con người có thể mắc sai lầm, và lỗi sẽ xảy ra. Nhưng khi yêu cầu năm thao tác không an toàn này phải nằm trong các khối được đánh dấu bằng `unsafe`, bạn sẽ biết rằng mọi lỗi liên quan đến an toàn bộ nhớ đều phải nằm trong một khối `unsafe`. Hãy giữ các khối `unsafe` nhỏ; sau này, bạn sẽ thấy biết ơn vì điều đó khi điều tra lỗi bộ nhớ.

Để cô lập mã không an toàn hết mức có thể, tốt nhất là đặt mã đó bên trong một lớp trừu tượng an toàn và cung cấp một API an toàn. Chúng ta sẽ thảo luận về điều này sau trong chương, khi tìm hiểu các hàm và phương thức không an toàn. Một số phần của thư viện chuẩn được triển khai dưới dạng các lớp trừu tượng an toàn bao bọc mã không an toàn đã được kiểm tra. Việc bao bọc mã không an toàn trong một lớp trừu tượng an toàn ngăn việc sử dụng `unsafe` lan ra khắp những nơi mà bạn hoặc người dùng có thể muốn sử dụng chức năng được triển khai bằng mã `unsafe`, bởi vì sử dụng một lớp trừu tượng an toàn là an toàn.

Hãy lần lượt tìm hiểu từng siêu năng lực không an toàn trong số năm siêu năng lực này. Chúng ta cũng sẽ xem xét một số lớp trừu tượng cung cấp giao diện an toàn cho mã không an toàn.

### Giải tham chiếu con trỏ thô

Trong Chương 4, ở phần [“Tham chiếu treo”][dangling-references]<!-- ignore
--> , chúng ta đã đề cập rằng trình biên dịch đảm bảo các tham chiếu luôn hợp lệ. Rust không an toàn có hai kiểu mới gọi là _con trỏ thô_ (raw pointer), tương tự như tham chiếu. Cũng như tham chiếu, con trỏ thô có thể bất biến hoặc có thể thay đổi, và lần lượt được viết là `*const T` và `*mut T`. Dấu hoa thị không phải là toán tử giải tham chiếu; nó là một phần của tên kiểu. Trong ngữ cảnh con trỏ thô, _bất biến_ có nghĩa là không thể gán trực tiếp cho con trỏ sau khi giải tham chiếu nó.

Khác với tham chiếu và smart pointer, con trỏ thô:

- Được phép bỏ qua các quy tắc mượn bằng cách có cả con trỏ bất biến lẫn con trỏ có thể thay đổi, hoặc nhiều con trỏ có thể thay đổi cùng trỏ đến một vị trí
- Không được đảm bảo là trỏ đến vùng nhớ hợp lệ
- Được phép là null
- Không triển khai cơ chế dọn dẹp tự động

Khi không yêu cầu Rust thực thi các đảm bảo này, bạn có thể từ bỏ sự an toàn được đảm bảo để đổi lấy hiệu năng cao hơn hoặc khả năng tương tác với một ngôn ngữ hay phần cứng khác, nơi các đảm bảo của Rust không áp dụng.

Listing 20-1 cho thấy cách tạo một con trỏ thô bất biến và một con trỏ thô có thể thay đổi.

<Listing number="20-1" caption="Creating raw pointers with the raw borrow operators">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-01/src/main.rs:here}}
```

</Listing>

Lưu ý rằng chúng ta không đưa từ khóa `unsafe` vào đoạn mã này. Chúng ta có thể tạo con trỏ thô trong mã an toàn; chỉ là không thể giải tham chiếu con trỏ thô bên ngoài một khối không an toàn, như bạn sẽ thấy sau đây.

Chúng ta đã tạo con trỏ thô bằng cách dùng các toán tử mượn thô: `&raw const num` tạo một con trỏ thô bất biến kiểu `*const i32`, còn `&raw mut num` tạo một con trỏ thô có thể thay đổi kiểu `*mut
i32`. Vì chúng ta tạo chúng trực tiếp từ một biến cục bộ, nên biết rằng các con trỏ thô cụ thể này hợp lệ, nhưng không thể giả định điều đó với mọi con trỏ thô.

Để minh họa điều này, tiếp theo chúng ta sẽ tạo một con trỏ thô mà tính hợp lệ của nó không thể chắc chắn như vậy, bằng cách dùng từ khóa `as` để ép kiểu một giá trị thay vì dùng toán tử mượn thô. Listing 20-2 cho thấy cách tạo một con trỏ thô trỏ đến một vị trí bất kỳ trong bộ nhớ. Việc cố dùng bộ nhớ tùy ý là hành vi không xác định: Có thể có dữ liệu tại địa chỉ đó hoặc không, trình biên dịch có thể tối ưu hóa mã khiến không có truy cập bộ nhớ nào diễn ra, hoặc chương trình có thể kết thúc do lỗi phân đoạn. Thông thường, không có lý do chính đáng nào để viết mã như thế này, nhất là trong trường hợp bạn có thể dùng toán tử mượn thô thay thế, nhưng điều đó vẫn có thể thực hiện được.

<Listing number="20-2" caption="Creating a raw pointer to an arbitrary memory address">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-02/src/main.rs:here}}
```

</Listing>

Hãy nhớ rằng chúng ta có thể tạo con trỏ thô trong mã an toàn, nhưng không thể giải tham chiếu con trỏ thô và đọc dữ liệu mà nó trỏ đến. Trong Listing 20-3, chúng ta dùng toán tử giải tham chiếu `*` trên một con trỏ thô, thao tác này cần một khối `unsafe`.

<Listing number="20-3" caption="Dereferencing raw pointers within an `unsafe` block">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-03/src/main.rs:here}}
```

</Listing>

Việc tạo một con trỏ không gây hại; chỉ khi cố truy cập giá trị mà nó trỏ đến thì chúng ta mới có thể gặp phải một giá trị không hợp lệ.

Cũng lưu ý rằng trong Listings 20-1 và 20-3, chúng ta đã tạo `*const i32` và `*mut
i32` raw pointers that both pointed to the same memory location, where `num` được lưu trữ. Nếu thay vào đó, chúng ta cố tạo một tham chiếu bất biến và một tham chiếu có thể thay đổi đến `num`, đoạn mã sẽ không biên dịch được vì các quy tắc sở hữu của Rust không cho phép có một tham chiếu có thể thay đổi đồng thời với bất kỳ tham chiếu bất biến nào. Với con trỏ thô, chúng ta có thể tạo một con trỏ có thể thay đổi và một con trỏ bất biến cùng trỏ đến một vị trí, rồi thay đổi dữ liệu thông qua con trỏ có thể thay đổi, từ đó có khả năng tạo ra data race. Hãy cẩn thận!

Trước tất cả những nguy cơ này, tại sao bạn lại dùng con trỏ thô? Một trường hợp sử dụng quan trọng là khi tương tác với mã C, như bạn sẽ thấy ở phần tiếp theo. Một trường hợp khác là khi xây dựng các lớp trừu tượng an toàn mà borrow checker không hiểu. Chúng ta sẽ giới thiệu các hàm không an toàn, rồi xem một ví dụ về lớp trừu tượng an toàn có sử dụng mã không an toàn.

### Gọi một hàm hoặc phương thức không an toàn

Loại thao tác thứ hai bạn có thể thực hiện trong một khối không an toàn là gọi các hàm không an toàn. Hàm và phương thức không an toàn trông giống hệt hàm và phương thức thông thường, nhưng có thêm một `unsafe` trước phần còn lại của định nghĩa. Từ khóa `unsafe` trong ngữ cảnh này cho biết hàm có những yêu cầu mà chúng ta cần đáp ứng khi gọi, vì Rust không thể đảm bảo rằng chúng ta đã đáp ứng các yêu cầu đó. Khi gọi một hàm không an toàn bên trong khối `unsafe`, chúng ta đang khẳng định rằng mình đã đọc tài liệu của hàm và chịu trách nhiệm đáp ứng các điều kiện của hàm.

Sau đây là một hàm không an toàn có tên `dangerous`, phần thân không làm gì cả:

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/no-listing-01-unsafe-fn/src/main.rs:here}}
```

Chúng ta phải gọi hàm `dangerous` bên trong một khối `unsafe` riêng. Nếu cố gọi `dangerous` mà không có khối `unsafe`, chúng ta sẽ gặp lỗi:

```console
{{#include ../listings/ch20-advanced-features/output-only-01-missing-unsafe/output.txt}}
```

Với khối `unsafe`, chúng ta khẳng định với Rust rằng mình đã đọc tài liệu của hàm, hiểu cách sử dụng hàm đúng cách và đã xác minh rằng mình đang đáp ứng các điều kiện của hàm.

Để thực hiện các thao tác không an toàn trong phần thân của một hàm `unsafe`, bạn vẫn cần dùng khối `unsafe`, giống như trong một hàm thông thường, và trình biên dịch sẽ cảnh báo nếu bạn quên. Điều này giúp chúng ta giữ các khối `unsafe` nhỏ nhất có thể, vì có thể không cần đến thao tác không an toàn trong toàn bộ phần thân hàm.

#### Tạo lớp trừu tượng an toàn trên mã không an toàn

Chỉ vì một hàm chứa mã không an toàn không có nghĩa là chúng ta cần đánh dấu toàn bộ hàm là không an toàn. Trên thực tế, bọc mã không an toàn trong một hàm an toàn là một abstraction phổ biến. Để làm ví dụ, hãy tìm hiểu hàm `split_at_mut` trong thư viện chuẩn, hàm này cần một chút mã không an toàn. Chúng ta sẽ tìm hiểu cách có thể triển khai hàm này. Phương thức an toàn này được định nghĩa trên các mutable slice: Nó nhận một slice và chia slice đó thành hai phần tại chỉ mục được truyền vào làm đối số. Listing 20-4 cho biết cách sử dụng `split_at_mut`.

<Listing number="20-4" caption="Using the safe `split_at_mut` function">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-04/src/main.rs:here}}
```

</Listing>

Chúng ta không thể triển khai hàm này chỉ bằng Rust an toàn. Một nỗ lực có thể trông như Listing 20-5, nhưng đoạn mã này sẽ không biên dịch. Để đơn giản, chúng ta sẽ triển khai `split_at_mut` dưới dạng một hàm thay vì một phương thức, và chỉ áp dụng cho các slice gồm các giá trị `i32` thay vì một kiểu tổng quát `T`.

<Listing number="20-5" caption="An attempted implementation of `split_at_mut` using only safe Rust">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-05/src/main.rs:here}}
```

</Listing>

Trước tiên, hàm này lấy tổng độ dài của slice. Sau đó, hàm xác nhận rằng chỉ mục được truyền vào làm tham số nằm trong phạm vi của slice bằng cách kiểm tra xem chỉ mục đó có nhỏ hơn hoặc bằng độ dài hay không. Nhờ xác nhận này, nếu chúng ta truyền vào một chỉ mục lớn hơn độ dài để chia slice tại đó, hàm sẽ panic trước khi cố sử dụng chỉ mục đó.

Sau đó, chúng ta trả về một tuple chứa hai mutable slice: một slice từ đầu slice ban đầu đến chỉ mục `mid`, và một slice khác từ `mid` đến cuối slice.

Khi cố biên dịch đoạn mã trong Listing 20-5, chúng ta sẽ gặp lỗi:

```console
{{#include ../listings/ch20-advanced-features/listing-20-05/output.txt}}
```

Borrow checker của Rust không hiểu rằng chúng ta đang mượn các phần khác nhau của slice; nó chỉ biết rằng chúng ta đang mượn cùng một slice hai lần. Việc mượn các phần khác nhau của một slice về cơ bản là hợp lệ vì hai slice không chồng lấn lên nhau, nhưng Rust chưa đủ thông minh để biết điều này. Khi chúng ta biết mã là hợp lệ nhưng Rust thì không, đã đến lúc sử dụng mã không an toàn.

Listing 20-6 cho biết cách dùng một khối `unsafe`, một raw pointer và một số lệnh gọi hàm không an toàn để triển khai `split_at_mut`.

<Listing number="20-6" caption="Using unsafe code in the implementation of the `split_at_mut` function">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-06/src/main.rs:here}}
```

</Listing>

Hãy nhớ lại phần [“Kiểu Slice”][the-slice-type]<!-- ignore --> trong Chương 4: một slice là con trỏ đến một vùng dữ liệu cùng với độ dài của slice. Chúng ta dùng phương thức `len` để lấy độ dài của một slice và phương thức `as_mut_ptr` để truy cập raw pointer của slice. Trong trường hợp này, vì chúng ta có một mutable slice chứa các giá trị `i32`, `as_mut_ptr` trả về một raw pointer có kiểu `*mut i32`, mà chúng ta đã lưu trong biến `ptr`.

Chúng ta giữ lại bước xác nhận rằng chỉ mục `mid` nằm trong phạm vi của slice. Tiếp theo là phần mã không an toàn: Hàm `slice::from_raw_parts_mut` nhận một raw pointer và một độ dài, rồi tạo một slice. Chúng ta dùng hàm này để tạo một slice bắt đầu từ `ptr` và dài `mid` phần tử. Sau đó, chúng ta gọi phương thức `add` trên `ptr`, truyền vào `mid` làm đối số để lấy một raw pointer bắt đầu tại `mid`, rồi tạo một slice bằng con trỏ đó và số phần tử còn lại sau `mid` làm độ dài.

Hàm `slice::from_raw_parts_mut` không an toàn vì hàm này nhận một raw pointer và phải tin rằng con trỏ đó hợp lệ. Phương thức `add` trên raw pointer cũng không an toàn vì phải tin rằng vị trí offset cũng là một con trỏ hợp lệ. Vì vậy, chúng ta phải đặt các lệnh gọi `slice::from_raw_parts_mut` và `add` bên trong một khối `unsafe` để có thể gọi chúng. Bằng cách xem xét mã và thêm bước xác nhận rằng `mid` phải nhỏ hơn hoặc bằng `len`, chúng ta có thể biết rằng mọi raw pointer được dùng bên trong khối `unsafe` đều là con trỏ hợp lệ đến dữ liệu bên trong slice. Đây là một cách sử dụng `unsafe` phù hợp và chấp nhận được.

Lưu ý rằng chúng ta không cần đánh dấu hàm `split_at_mut` được tạo ra là `unsafe`, và có thể gọi hàm này từ Rust an toàn. Chúng ta đã tạo một abstraction an toàn cho mã không an toàn bằng cách triển khai hàm sử dụng mã `unsafe` theo cách an toàn, vì hàm chỉ tạo các con trỏ hợp lệ từ dữ liệu mà nó có quyền truy cập.

Ngược lại, việc dùng `slice::from_raw_parts_mut` trong Listing 20-7 có thể sẽ khiến chương trình gặp sự cố khi sử dụng slice. Đoạn mã này lấy một vị trí bộ nhớ bất kỳ và tạo một slice dài 10.000 phần tử.

<Listing number="20-7" caption="Creating a slice from an arbitrary memory location">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-07/src/main.rs:here}}
```

</Listing>

Chúng ta không sở hữu vùng nhớ tại vị trí bất kỳ này, và không có gì đảm bảo rằng slice được đoạn mã tạo ra chứa các giá trị `i32` hợp lệ. Cố sử dụng `values` như thể đó là một slice hợp lệ sẽ dẫn đến hành vi không xác định.

#### Dùng các hàm `extern` để gọi mã bên ngoài

Đôi khi, mã Rust của bạn có thể cần tương tác với mã được viết bằng một ngôn ngữ khác. Để làm việc này, Rust có từ khóa `extern`, hỗ trợ tạo và sử dụng _Giao diện hàm ngoại ngữ (Foreign Function Interface, FFI)_. Đây là cách để một ngôn ngữ lập trình định nghĩa các hàm và cho phép một ngôn ngữ lập trình khác (ngoại ngữ) gọi những hàm đó.

Listing 20-8 minh họa cách thiết lập tích hợp với hàm `abs` từ thư viện chuẩn C. Các hàm được khai báo bên trong khối `extern` thường không an toàn khi gọi từ mã Rust, vì vậy các khối `extern` cũng phải được đánh dấu là `unsafe`. Lý do là các ngôn ngữ khác không thực thi các quy tắc và bảo đảm của Rust, còn Rust thì không thể kiểm tra chúng; do đó, lập trình viên phải chịu trách nhiệm đảm bảo tính an toàn.

<Listing number="20-8" file-name="src/main.rs" caption="Declaring and calling an `extern` function defined in another language">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-08/src/main.rs}}
```

</Listing>

Bên trong khối `unsafe extern "C"`, chúng ta liệt kê tên và chữ ký của các hàm bên ngoài thuộc một ngôn ngữ khác mà mình muốn gọi. Phần `"C"` xác định _giao diện nhị phân ứng dụng (application binary interface, ABI)_ mà hàm bên ngoài sử dụng: ABI định nghĩa cách gọi hàm ở cấp độ assembly. ABI `"C"` là loại phổ biến nhất và tuân theo ABI của ngôn ngữ lập trình C. Bạn có thể xem thông tin về tất cả ABI mà Rust hỗ trợ trong [Tài liệu tham khảo Rust][ABI].

Mọi mục được khai báo bên trong khối `unsafe extern` đều mặc nhiên không an toàn. Tuy nhiên, một số hàm FFI *có thể* được gọi an toàn. Ví dụ, hàm `abs` trong thư viện chuẩn C không có vấn đề nào liên quan đến an toàn bộ nhớ, và chúng ta biết rằng có thể gọi hàm này với bất kỳ `i32` nào. Trong những trường hợp như vậy, chúng ta có thể dùng từ khóa `safe` để chỉ rõ rằng hàm cụ thể này an toàn khi gọi, dù nó nằm trong một khối `unsafe extern`. Sau khi thay đổi như vậy, việc gọi hàm không còn cần khối `unsafe` nữa, như minh họa trong Listing 20-9.

<Listing number="20-9" file-name="src/main.rs" caption="Explicitly marking a function as `safe` within an `unsafe extern` block and calling it safely">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-09/src/main.rs}}
```

</Listing>

Đánh dấu một hàm là `safe` không tự động khiến hàm đó an toàn! Thay vào đó, việc này giống như một lời cam kết với Rust rằng hàm đó an toàn. Bạn vẫn chịu trách nhiệm đảm bảo thực hiện đúng cam kết ấy!

#### Gọi hàm Rust từ các ngôn ngữ khác

Chúng ta cũng có thể dùng `extern` để tạo một giao diện cho phép các ngôn ngữ khác gọi hàm Rust. Thay vì tạo cả một khối `extern`, chúng ta thêm từ khóa `extern` và chỉ định ABI cần dùng ngay trước từ khóa `fn` của hàm tương ứng. Chúng ta cũng cần thêm chú thích `#[unsafe(no_mangle)]` để báo cho trình biên dịch Rust không làm rối tên hàm này. _Name mangling_ là quá trình trình biên dịch đổi tên hàm mà chúng ta đặt thành một tên khác, có thêm thông tin để các phần khác của quá trình biên dịch sử dụng nhưng khó đọc hơn đối với con người. Trình biên dịch của mỗi ngôn ngữ lập trình xử lý name mangling hơi khác nhau, vì vậy để các ngôn ngữ khác có thể gọi hàm Rust bằng tên, chúng ta phải tắt name mangling của trình biên dịch Rust. Việc này không an toàn vì có thể xảy ra xung đột tên giữa các thư viện nếu không có cơ chế name mangling tích hợp; do đó, chúng ta chịu trách nhiệm đảm bảo tên đã chọn an toàn để xuất mà không qua name mangling.

Trong ví dụ sau, chúng ta cho phép mã C truy cập hàm `call_from_c` sau khi hàm được biên dịch thành một thư viện dùng chung và được liên kết từ C:

```
#[unsafe(no_mangle)]
pub extern "C" fn call_from_c() {
    println!("Just called a Rust function from C!");
}
```

Cách sử dụng `extern` này chỉ yêu cầu `unsafe` trong thuộc tính, không cần đặt trên khối `extern`.

### Truy cập hoặc sửa đổi biến static mutable

Trong cuốn sách này, chúng ta chưa đề cập đến biến toàn cục. Rust có hỗ trợ biến toàn cục, nhưng chúng có thể gây vấn đề với các quy tắc sở hữu của Rust. Nếu hai luồng cùng truy cập một biến toàn cục mutable, điều đó có thể gây ra data race.

Trong Rust, biến toàn cục được gọi là biến _static_. Listing 20-10 cho thấy ví dụ về cách khai báo và sử dụng một biến static có giá trị là một string slice.

<Listing number="20-10" file-name="src/main.rs" caption="Defining and using an immutable static variable">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-10/src/main.rs}}
```

</Listing>

Biến static tương tự như hằng số, mà chúng ta đã thảo luận trong phần [“Khai báo hằng số”][constants]<!-- ignore --> ở Chương 3. Theo quy ước, tên của biến static được viết bằng `SCREAMING_SNAKE_CASE`. Biến static chỉ có thể lưu các tham chiếu có lifetime `'static`, nghĩa là trình biên dịch Rust có thể xác định lifetime đó và chúng ta không cần chú thích tường minh. Truy cập một biến static bất biến là an toàn.

Một điểm khác biệt tinh tế giữa hằng số và biến static bất biến là giá trị trong biến static có địa chỉ cố định trong bộ nhớ. Mỗi lần sử dụng giá trị, ta luôn truy cập cùng một dữ liệu. Ngược lại, hằng số có thể sao chép dữ liệu mỗi khi được sử dụng. Một điểm khác biệt nữa là biến static có thể khả biến. Việc truy cập và sửa đổi biến static khả biến là _không an toàn_. Listing 20-11 cho thấy cách khai báo, truy cập và sửa đổi một biến static khả biến có tên là `COUNTER`.

<Listing number="20-11" file-name="src/main.rs" caption="Reading from or writing to a mutable static variable is unsafe.">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-11/src/main.rs}}
```

</Listing>

Cũng như với các biến thông thường, ta chỉ định tính khả biến bằng từ khóa `mut`. Mọi mã đọc hoặc ghi vào `COUNTER` đều phải nằm trong một khối `unsafe`. Mã trong Listing 20-11 biên dịch và in ra `COUNTER: 3` như mong đợi vì chương trình chỉ có một luồng. Nếu nhiều luồng cùng truy cập `COUNTER`, rất có thể sẽ xảy ra data race, nên hành vi của chương trình không được xác định. Vì vậy, ta cần đánh dấu toàn bộ hàm là `unsafe` và ghi rõ giới hạn an toàn để bất kỳ ai gọi hàm đều biết những gì họ có thể và không thể làm một cách an toàn.

Mỗi khi viết một hàm không an toàn, theo thông lệ, ta nên viết một chú thích bắt đầu bằng `SAFETY` và giải thích người gọi cần làm gì để gọi hàm một cách an toàn. Tương tự, mỗi khi thực hiện một thao tác không an toàn, theo thông lệ, ta nên viết một chú thích bắt đầu bằng `SAFETY` để giải thích cách các quy tắc an toàn được bảo đảm.

Ngoài ra, theo mặc định, compiler sẽ từ chối mọi nỗ lực tạo tham chiếu đến biến static khả biến thông qua một lint. Bạn phải chủ động bỏ qua các biện pháp bảo vệ của lint đó bằng cách thêm chú thích `#[allow(static_mut_refs)]`, hoặc truy cập biến static khả biến thông qua một raw pointer được tạo bằng một trong các toán tử mượn raw. Quy định này cũng áp dụng cho những trường hợp tham chiếu được tạo ra một cách vô hình, chẳng hạn như khi nó được dùng trong `println!` của đoạn mã này. Yêu cầu tạo tham chiếu đến biến static khả biến thông qua raw pointer giúp các yêu cầu an toàn khi sử dụng chúng trở nên rõ ràng hơn.

Với dữ liệu khả biến có thể truy cập trên toàn cục, rất khó bảo đảm không xảy ra data race, đó là lý do Rust xem các biến static khả biến là không an toàn. Khi có thể, tốt hơn hết là dùng các kỹ thuật đồng thời và smart pointer an toàn cho luồng mà ta đã thảo luận ở Chương 16, để compiler kiểm tra rằng dữ liệu được truy cập an toàn từ các luồng khác nhau.

### Triển khai một trait không an toàn

Ta có thể dùng `unsafe` để triển khai một trait không an toàn. Một trait là không an toàn khi ít nhất một phương thức của nó có một bất biến mà compiler không thể xác minh. Ta khai báo trait là `unsafe` bằng cách thêm từ khóa `unsafe` trước `trait`, đồng thời đánh dấu việc triển khai trait đó là `unsafe`, như minh họa trong Listing 20-12.

<Listing number="20-12" caption="Defining and implementing an unsafe trait">

```rust
{{#rustdoc_include ../listings/ch20-advanced-features/listing-20-12/src/main.rs:here}}
```

</Listing>

Khi dùng `unsafe impl`, ta cam kết sẽ duy trì các bất biến mà compiler không thể xác minh.

Lấy ví dụ, hãy nhớ lại các marker trait `Send` và `Sync` mà ta đã thảo luận trong mục [“Đồng thời có thể mở rộng với `Send` và `Sync`”][send-and-sync]<!-- ignore --> ở Chương 16: Compiler tự động triển khai các trait này nếu kiểu của ta hoàn toàn được cấu thành từ những kiểu khác triển khai `Send` và `Sync`. Nếu ta triển khai một kiểu chứa một kiểu không triển khai `Send` hoặc `Sync`, chẳng hạn như raw pointer, và muốn đánh dấu kiểu đó là `Send` hoặc `Sync`, ta phải dùng `unsafe`. Rust không thể xác minh rằng kiểu của ta đáp ứng các bảo đảm để có thể được gửi qua các luồng hoặc được nhiều luồng truy cập một cách an toàn; do đó, ta cần tự kiểm tra và dùng `unsafe` để thể hiện điều đó.

### Truy cập các trường của union

Thao tác cuối cùng chỉ hoạt động với `unsafe` là truy cập các trường của union. *Union* tương tự như `struct`, nhưng tại mỗi thời điểm, chỉ một trường được khai báo được dùng trong một instance cụ thể. Union chủ yếu được dùng để giao tiếp với các union trong mã C. Việc truy cập các trường của union là không an toàn vì Rust không thể bảo đảm kiểu của dữ liệu hiện đang được lưu trong instance của union. Bạn có thể tìm hiểu thêm về union trong [Rust Reference][unions].

### Dùng Miri để kiểm tra mã không an toàn

Khi viết mã không an toàn, bạn có thể muốn kiểm tra xem mã mình viết có thực sự an toàn và chính xác hay không. Một trong những cách tốt nhất để làm điều đó là dùng Miri, công cụ chính thức của Rust để phát hiện hành vi không được xác định. Trong khi borrow checker là công cụ _tĩnh_ hoạt động lúc biên dịch, Miri là công cụ _động_ hoạt động lúc chạy. Công cụ này kiểm tra mã bằng cách chạy chương trình hoặc bộ kiểm thử của chương trình và phát hiện khi bạn vi phạm các quy tắc mà nó hiểu về cách Rust nên hoạt động.

Để dùng Miri, bạn cần bản nightly của Rust (chúng ta sẽ thảo luận thêm về bản này trong [Phụ lục G: Rust được tạo ra như thế nào và “Rust nightly”][nightly]<!-- ignore -->). Bạn có thể cài cả phiên bản nightly của Rust lẫn công cụ Miri bằng cách nhập `rustup
+nightly component add miri`. Thao tác này không thay đổi phiên bản Rust mà dự án của bạn sử dụng; nó chỉ thêm công cụ vào hệ thống để bạn dùng khi cần. Bạn có thể chạy Miri trên một dự án bằng cách nhập `cargo +nightly miri run` hoặc
`cargo +nightly miri test`.

Để thấy công cụ này hữu ích như thế nào, hãy xem điều gì xảy ra khi ta chạy nó với Listing 20-7.

```console
{{#include ../listings/ch20-advanced-features/listing-20-07/output.txt}}
```

Miri cảnh báo chính xác rằng ta đang ép kiểu một số nguyên thành con trỏ, việc này có thể gây ra vấn đề. Tuy nhiên, Miri không thể xác định liệu có vấn đề hay không vì nó không biết con trỏ bắt nguồn từ đâu. Sau đó, Miri báo lỗi vì Listing 20-7 có hành vi không được xác định do ta có một con trỏ treo. Nhờ Miri, giờ ta biết có nguy cơ xảy ra hành vi không được xác định và có thể suy nghĩ cách làm cho mã an toàn. Trong một số trường hợp, Miri thậm chí còn có thể đề xuất cách khắc phục lỗi.

Miri không phát hiện được mọi lỗi bạn có thể mắc phải khi viết mã không an toàn. Miri là công cụ phân tích động, nên chỉ phát hiện được vấn đề trong mã thực sự được chạy. Điều đó có nghĩa là bạn cần kết hợp công cụ này với các kỹ thuật kiểm thử tốt để tăng độ tin cậy rằng mã không an toàn mình đã viết là đúng. Miri cũng không bao quát mọi cách có thể khiến mã của bạn không an toàn.

Nói cách khác: nếu Miri _phát hiện_ được vấn đề, bạn biết rằng có lỗi; nhưng chỉ vì Miri _không phát hiện_ lỗi, không có nghĩa là không có vấn đề. Dù vậy, công cụ này có thể phát hiện được rất nhiều lỗi. Hãy thử chạy nó với các ví dụ mã không an toàn khác trong chương này và xem kết quả nhé!

Bạn có thể tìm hiểu thêm về Miri tại [repository GitHub của công cụ][miri].

<!-- Old headings. Do not remove or links may break. -->

<a id="when-to-use-unsafe-code"></a>

### Sử dụng mã không an toàn đúng cách

Dùng `unsafe` để sử dụng một trong năm siêu năng lực vừa thảo luận không phải là điều sai trái hay đáng chê trách, nhưng viết mã `unsafe` chính xác sẽ khó hơn vì compiler không thể giúp duy trì an toàn bộ nhớ. Khi có lý do để dùng mã `unsafe`, bạn có thể làm vậy; chú thích `unsafe` tường minh sẽ giúp truy tìm nguồn gốc của vấn đề khi chúng xảy ra dễ dàng hơn. Mỗi khi viết mã không an toàn, bạn có thể dùng Miri để tự tin hơn rằng mã mình viết tuân thủ các quy tắc của Rust.

Để tìm hiểu sâu hơn về cách làm việc hiệu quả với Rust không an toàn, hãy đọc hướng dẫn chính thức của Rust về `unsafe`, [The Rustonomicon][nomicon].

[dangling-references]: ch04-02-references-and-borrowing.html#dangling-references
[ABI]: ../reference/items/external-blocks.html#abi
[constants]: ch03-01-variables-and-mutability.html#declaring-constants
[send-and-sync]: ch16-04-extensible-concurrency-sync-and-send.html
[the-slice-type]: ch04-03-slices.html#the-slice-type
[unions]: ../reference/items/unions.html
[miri]: https://github.com/rust-lang/miri
[editions]: appendix-05-editions.html
[nightly]: appendix-07-nightly-rust.html
[nomicon]: https://doc.rust-lang.org/nomicon/