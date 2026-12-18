## Đồng bộ hóa với trạng thái dùng chung

Truyền thông điệp là một cách hay để xử lý đồng thời, nhưng không phải là cách duy nhất.
Một phương pháp khác là cho nhiều luồng truy cập cùng một dữ liệu dùng chung.
Hãy xem lại phần này trong khẩu hiệu của tài liệu ngôn ngữ Go: “Đừng giao tiếp bằng cách chia sẻ bộ nhớ.”

Giao tiếp bằng cách chia sẻ bộ nhớ sẽ như thế nào? Ngoài ra, tại sao những người ủng hộ truyền thông điệp lại khuyên không nên chia sẻ bộ nhớ?

Ở một khía cạnh nào đó, channel trong mọi ngôn ngữ lập trình đều tương tự như quyền sở hữu đơn lẻ, vì một khi bạn truyền một giá trị qua channel, bạn không nên tiếp tục sử dụng giá trị đó. Đồng thời với bộ nhớ dùng chung giống như quyền sở hữu nhiều nơi: nhiều luồng có thể truy cập cùng một vị trí bộ nhớ cùng lúc. Như bạn đã thấy ở Chương 15, nơi smart pointer giúp có thể sở hữu nhiều nơi, quyền sở hữu nhiều nơi có thể làm tăng độ phức tạp vì cần quản lý những chủ sở hữu khác nhau này. Hệ thống kiểu và các quy tắc quyền sở hữu của Rust hỗ trợ rất nhiều để việc quản lý này được thực hiện chính xác. Để xem ví dụ, hãy cùng tìm hiểu mutex, một trong những primitive đồng thời phổ biến hơn dành cho bộ nhớ dùng chung.

<!-- Old headings. Do not remove or links may break. -->

<a id="using-mutexes-to-allow-access-to-data-from-one-thread-at-a-time"></a>

### Kiểm soát quyền truy cập bằng Mutex

_Mutex_ là viết tắt của _mutual exclusion_ (loại trừ lẫn nhau), nghĩa là mutex chỉ cho phép một luồng truy cập một số dữ liệu tại một thời điểm. Để truy cập dữ liệu trong mutex, trước tiên một luồng phải báo hiệu rằng nó muốn truy cập bằng cách yêu cầu lấy khóa của mutex. _Khóa_ là một cấu trúc dữ liệu thuộc mutex, dùng để theo dõi luồng nào hiện có quyền truy cập độc quyền vào dữ liệu. Vì vậy, người ta mô tả mutex là _bảo vệ_ dữ liệu mà nó chứa thông qua cơ chế khóa.

Mutex nổi tiếng là khó sử dụng vì bạn phải nhớ hai quy tắc:

1. Bạn phải thử lấy khóa trước khi sử dụng dữ liệu.
2. Khi dùng xong dữ liệu mà mutex bảo vệ, bạn phải mở khóa dữ liệu để các luồng khác có thể lấy khóa.

Để hình dung mutex qua một phép so sánh trong đời thực, hãy tưởng tượng một buổi tọa đàm tại hội nghị chỉ có một chiếc micro. Trước khi một diễn giả có thể nói, họ phải yêu cầu hoặc báo hiệu rằng họ muốn dùng micro. Khi nhận được micro, họ có thể nói bao lâu tùy ý, rồi đưa micro cho diễn giả tiếp theo muốn phát biểu. Nếu một diễn giả quên chuyển micro cho người khác khi nói xong, sẽ không ai khác có thể phát biểu. Nếu việc quản lý chiếc micro dùng chung gặp trục trặc, buổi tọa đàm sẽ không diễn ra như dự kiến!

Quản lý mutex có thể cực kỳ khó để thực hiện cho đúng, đó là lý do rất nhiều người ủng hộ channel. Tuy nhiên, nhờ hệ thống kiểu và các quy tắc quyền sở hữu của Rust, bạn không thể khóa và mở khóa sai cách.

#### API của `Mutex<T>`

Để làm ví dụ về cách sử dụng mutex, trước hết hãy dùng mutex trong ngữ cảnh đơn luồng, như minh họa trong Listing 16-12.

<Listing number="16-12" file-name="src/main.rs" caption="Exploring the API of `Mutex<T>` in a single-threaded context for simplicity">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-12/src/main.rs}}
```

</Listing>

Cũng như nhiều kiểu khác, chúng ta tạo một `Mutex<T>` bằng hàm liên kết `new`.
Để truy cập dữ liệu bên trong mutex, chúng ta dùng phương thức `lock` để lấy khóa. Lệnh gọi này sẽ chặn luồng hiện tại, khiến luồng không thể thực hiện công việc nào cho đến khi đến lượt chúng ta lấy khóa.

Lệnh gọi đến `lock` sẽ thất bại nếu một luồng khác đang giữ khóa bị panic. Trong trường hợp đó, sẽ không ai có thể lấy khóa, vì vậy chúng ta chọn `unwrap` và để luồng này panic nếu rơi vào tình huống đó.

Sau khi lấy được khóa, chúng ta có thể xem giá trị trả về, trong trường hợp này có tên là `num`, như một tham chiếu có thể thay đổi đến dữ liệu bên trong. Hệ thống kiểu đảm bảo rằng chúng ta lấy khóa trước khi sử dụng giá trị trong `m`. Kiểu của `m` là
`Mutex<i32>`, chứ không phải `i32`, nên chúng ta _phải_ gọi `lock` thì mới có thể sử dụng giá trị `i32`.
Chúng ta không thể quên; nếu không, hệ thống kiểu sẽ không cho phép truy cập vào `i32` bên trong.

Lệnh gọi đến `lock` trả về một kiểu có tên là `MutexGuard`, được bọc trong một
`LockResult`, và chúng ta xử lý nó bằng lệnh gọi đến `unwrap`. Kiểu `MutexGuard` triển khai `Deref` để trỏ đến dữ liệu bên trong; kiểu này cũng có phần triển khai `Drop`, tự động giải phóng khóa khi một `MutexGuard` ra khỏi phạm vi, tức là ở cuối phạm vi bên trong. Nhờ vậy, chúng ta không phải lo quên giải phóng khóa và chặn mutex, khiến các luồng khác không thể sử dụng nó, vì khóa được tự động giải phóng.

Sau khi thả khóa, chúng ta có thể in giá trị mutex và thấy rằng mình đã thay đổi `i32` bên trong thành `6`.

<!-- Old headings. Do not remove or links may break. -->

<a id="sharing-a-mutext-between-multiple-threads"></a>

#### Chia sẻ quyền truy cập vào `Mutex<T>`

Bây giờ, hãy thử chia sẻ một giá trị giữa nhiều luồng bằng `Mutex<T>`. Chúng ta sẽ khởi chạy 10 luồng và yêu cầu mỗi luồng tăng giá trị bộ đếm lên 1, để bộ đếm tăng từ 0 lên 10. Ví dụ trong Listing 16-13 sẽ gây ra lỗi biên dịch; chúng ta sẽ dùng lỗi này để tìm hiểu thêm về cách sử dụng `Mutex<T>` và cách Rust giúp chúng ta sử dụng nó đúng cách.

<Listing number="16-13" file-name="src/main.rs" caption="Ten threads, each incrementing a counter guarded by a `Mutex<T>`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-13/src/main.rs}}
```

</Listing>

Chúng ta tạo một biến `counter` để chứa một `i32` bên trong một `Mutex<T>`, như đã làm trong Listing 16-12. Tiếp theo, chúng ta tạo 10 luồng bằng cách lặp qua một dãy số. Chúng ta dùng `thread::spawn` và cung cấp cho tất cả các luồng cùng một closure: closure này chuyển bộ đếm vào luồng, lấy khóa của `Mutex<T>` bằng cách gọi phương thức `lock`, rồi tăng giá trị trong mutex lên 1. Khi một luồng chạy xong closure, `num` sẽ ra khỏi phạm vi và giải phóng khóa để một luồng khác có thể lấy khóa.

Trong luồng chính, chúng ta thu thập tất cả join handle. Sau đó, như đã làm trong Listing 16-2, chúng ta gọi `join` trên từng handle để đảm bảo tất cả các luồng chạy xong. Khi đó, luồng chính sẽ lấy khóa rồi in kết quả của chương trình này.

Chúng ta đã gợi ý rằng ví dụ này sẽ không biên dịch được. Giờ hãy tìm hiểu lý do!

```console
{{#include ../listings/ch16-fearless-concurrency/listing-16-13/output.txt}}
```

Thông báo lỗi cho biết giá trị `counter` đã bị di chuyển ở vòng lặp trước đó. Rust cho chúng ta biết rằng không thể di chuyển quyền sở hữu khóa `counter` vào nhiều luồng. Hãy sửa lỗi biên dịch bằng phương pháp sở hữu nhiều nơi mà chúng ta đã tìm hiểu ở Chương 15.

#### Sở hữu nhiều nơi với nhiều luồng

Ở Chương 15, chúng ta cung cấp một giá trị cho nhiều chủ sở hữu bằng cách dùng smart pointer `Rc<T>` để tạo một giá trị được đếm số lượng tham chiếu. Hãy làm tương tự ở đây và xem điều gì xảy ra. Trong Listing 16-14, chúng ta sẽ bọc `Mutex<T>` trong `Rc<T>` và clone `Rc<T>` trước khi chuyển quyền sở hữu vào luồng.

<Listing number="16-14" file-name="src/main.rs" caption="Attempting to use `Rc<T>` to allow multiple threads to own the `Mutex<T>`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-14/src/main.rs}}
```

</Listing>

Một lần nữa, chúng ta biên dịch và nhận được... những lỗi khác! Trình biên dịch đang dạy chúng ta rất nhiều điều:

```console
{{#include ../listings/ch16-fearless-concurrency/listing-16-14/output.txt}}
```

Chà, thông báo lỗi dài dòng thật! Đây là phần quan trọng cần chú ý:
`` `Rc<Mutex<i32>>` cannot be sent between threads safely ``. Trình biên dịch cũng cho chúng ta biết lý do: `` the trait `Send` không được triển khai cho
`Rc<Mutex<i32>>` ``. We’ll talk about `Send` ở phần tiếp theo: Đây là một trong những trait đảm bảo rằng các kiểu chúng ta dùng với luồng phù hợp để sử dụng trong các tình huống đồng thời.

Đáng tiếc là `Rc<T>` không an toàn để chia sẻ giữa các luồng. Khi `Rc<T>` quản lý số lượng tham chiếu, nó tăng số lượng mỗi khi gọi `clone` và giảm số lượng khi từng bản sao bị drop. Nhưng nó không dùng primitive đồng thời nào để đảm bảo các thay đổi đối với số lượng này không bị một luồng khác ngắt quãng. Điều này có thể dẫn đến số lượng không chính xác—những lỗi khó phát hiện, từ đó có thể gây rò rỉ bộ nhớ hoặc khiến một giá trị bị drop trước khi chúng ta dùng xong. Chúng ta cần một kiểu giống hệt `Rc<T>`, nhưng thực hiện các thay đổi đối với số lượng tham chiếu theo cách an toàn cho luồng.

#### Đếm tham chiếu nguyên tử với `Arc<T>`

May mắn thay, `Arc<T>` _là_ một kiểu giống như `Rc<T>` và an toàn khi dùng trong các tình huống đồng thời. Chữ _a_ là viết tắt của _atomic_ (nguyên tử), nghĩa là đây là kiểu _đếm tham chiếu nguyên tử_. Atomic là một loại primitive đồng thời bổ sung mà chúng ta sẽ không trình bày chi tiết ở đây: hãy xem tài liệu thư viện chuẩn về [`std::sync::atomic`][atomic]<!-- ignore --> để biết thêm chi tiết. Lúc này, bạn chỉ cần biết rằng atomic hoạt động như các kiểu nguyên thủy nhưng an toàn để chia sẻ giữa các luồng.

Bạn có thể thắc mắc tại sao không phải tất cả các kiểu nguyên thủy đều là atomic và tại sao các kiểu trong thư viện chuẩn không được triển khai để mặc định sử dụng `Arc<T>`. Lý do là tính an toàn cho luồng đi kèm với chi phí hiệu năng, và bạn chỉ muốn trả chi phí đó khi thực sự cần. Nếu chỉ thực hiện các thao tác trên giá trị trong một luồng duy nhất, mã của bạn có thể chạy nhanh hơn nếu không phải đảm bảo các cam kết mà atomic cung cấp.

Hãy quay lại ví dụ của chúng ta: `Arc<T>` và `Rc<T>` có cùng API, nên chúng ta sửa chương trình bằng cách thay đổi dòng `use`, lệnh gọi đến `new` và lệnh gọi đến `clone`. Mã trong Listing 16-15 cuối cùng sẽ biên dịch và chạy được.

<Listing number="16-15" file-name="src/main.rs" caption="Using an `Arc<T>` to wrap the `Mutex<T>` to be able to share ownership across multiple threads">

```rust
{{#rustdoc_include ../listings/ch16-fearless-concurrency/listing-16-15/src/main.rs}}
```

</Listing>

Mã này sẽ in ra như sau:

<!-- Not extracting output because changes to this output aren't significant;
the changes are likely to be due to the threads running differently rather than
changes in the compiler -->

```text
Result: 10
```

Làm được rồi! Chúng ta đã đếm từ 0 đến 10. Việc này có thể không có gì ấn tượng, nhưng đã dạy chúng ta nhiều điều về `Mutex<T>` và tính an toàn của luồng. Bạn cũng có thể dùng cấu trúc của chương trình này để thực hiện các thao tác phức tạp hơn việc chỉ tăng một bộ đếm. Với chiến lược này, bạn có thể chia một phép tính thành các phần độc lập, phân chia các phần đó cho nhiều luồng, rồi dùng một `Mutex<T>` để mỗi luồng cập nhật kết quả cuối cùng bằng phần việc của mình.

Lưu ý rằng nếu bạn đang thực hiện các phép toán số học đơn giản, thì thư viện chuẩn cung cấp các kiểu đơn giản hơn kiểu `Mutex<T>` trong [module `std::sync::atomic`][atomic]<!-- ignore -->. Các kiểu này cho phép truy cập an toàn, đồng thời và atomic vào các kiểu nguyên thủy. Trong ví dụ này, chúng ta chọn dùng `Mutex<T>` với một kiểu nguyên thủy để có thể tập trung tìm hiểu cách `Mutex<T>` hoạt động.

<!-- Các tiêu đề cũ. Đừng xóa nếu không các liên kết có thể bị hỏng. -->

<a id="similarities-between-refcelltrct-and-mutextarct"></a>

### So sánh `RefCell<T>`/`Rc<T>` và `Mutex<T>`/`Arc<T>`

Có thể bạn đã nhận thấy `counter` là bất biến, nhưng chúng ta vẫn có thể lấy một tham chiếu khả biến đến giá trị bên trong nó. Điều này có nghĩa là `Mutex<T>` cung cấp tính khả biến nội tại, giống như họ `Cell`. Tương tự như cách chúng ta dùng `RefCell<T>` trong Chương 15 để cho phép thay đổi nội dung bên trong một `Rc<T>`, chúng ta dùng `Mutex<T>` để thay đổi nội dung bên trong một `Arc<T>`.

Một chi tiết khác cần lưu ý là Rust không thể bảo vệ bạn khỏi mọi loại lỗi logic khi bạn dùng `Mutex<T>`. Hãy nhớ rằng trong Chương 15, việc dùng `Rc<T>` có nguy cơ tạo ra các chu trình tham chiếu, trong đó hai giá trị `Rc<T>` tham chiếu lẫn nhau và gây rò rỉ bộ nhớ. Tương tự, `Mutex<T>` có nguy cơ gây ra _deadlock_ (bế tắc). Tình trạng này xảy ra khi một thao tác cần khóa hai tài nguyên, nhưng hai luồng mỗi luồng đã khóa một tài nguyên, khiến chúng chờ nhau mãi mãi. Nếu quan tâm đến deadlock, hãy thử tạo một chương trình Rust bị deadlock; sau đó, tìm hiểu các chiến lược giảm thiểu deadlock khi dùng mutex trong bất kỳ ngôn ngữ nào và thử triển khai chúng bằng Rust. Tài liệu API của thư viện chuẩn về `Mutex<T>` và `MutexGuard` cung cấp thông tin hữu ích.

Chúng ta sẽ khép lại chương này bằng cách tìm hiểu các trait `Send` và `Sync`, cũng như cách dùng chúng với các kiểu tùy chỉnh.

[atomic]: ../std/sync/atomic/index.html