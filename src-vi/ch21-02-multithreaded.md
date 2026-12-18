<!-- Old headings. Do not remove or links may break. -->

<a id="turning-our-single-threaded-server-into-a-multithreaded-server"></a>
<a id="from-single-threaded-to-multithreaded-server"></a>

## Từ máy chủ đơn luồng sang máy chủ đa luồng

Hiện tại, máy chủ sẽ xử lý lần lượt từng yêu cầu, nghĩa là nó sẽ không xử lý kết nối thứ hai cho đến khi xử lý xong kết nối thứ nhất. Nếu máy chủ nhận ngày càng nhiều yêu cầu, cách thực thi tuần tự này sẽ ngày càng kém hiệu quả. Nếu máy chủ nhận được một yêu cầu mất nhiều thời gian để xử lý, các yêu cầu tiếp theo sẽ phải chờ đến khi yêu cầu kéo dài đó được xử lý xong, ngay cả khi các yêu cầu mới có thể được xử lý nhanh chóng. Chúng ta cần khắc phục vấn đề này, nhưng trước tiên hãy xem vấn đề diễn ra như thế nào.

<!-- Old headings. Do not remove or links may break. -->

<a id="simulating-a-slow-request-in-the-current-server-implementation"></a>

### Mô phỏng một yêu cầu chậm

Hãy xem một yêu cầu được xử lý chậm có thể ảnh hưởng thế nào đến những yêu cầu khác gửi đến phiên bản máy chủ hiện tại của chúng ta. Listing 21-10 triển khai việc xử lý một yêu cầu đến _/sleep_ bằng phản hồi chậm được mô phỏng, khiến máy chủ tạm dừng trong năm giây trước khi phản hồi.

<Listing number="21-10" file-name="src/main.rs" caption="Simulating a slow request by sleeping for five seconds">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-10/src/main.rs:here}}
```

</Listing>

Giờ đây, chúng ta đã có ba trường hợp nên đã chuyển từ `if` sang `match`. Chúng ta cần khớp tường minh với một slice của `request_line` để so khớp mẫu với các giá trị string literal; `match` không tự động tham chiếu và giải tham chiếu như phương thức so sánh bằng.

Nhánh đầu tiên giống với khối `if` trong Listing 21-9. Nhánh thứ hai khớp với yêu cầu đến _/sleep_. Khi nhận được yêu cầu đó, máy chủ sẽ tạm dừng trong năm giây trước khi hiển thị trang HTML thành công. Nhánh thứ ba giống với khối `else` trong Listing 21-9.

Bạn có thể thấy máy chủ của chúng ta còn sơ khai đến mức nào: Các thư viện thực tế sẽ xử lý việc nhận diện nhiều yêu cầu theo cách ngắn gọn hơn nhiều!

Khởi động máy chủ bằng `cargo run`. Sau đó, mở hai cửa sổ trình duyệt: một cửa sổ cho _http://127.0.0.1:7878_ và cửa sổ còn lại cho _http://127.0.0.1:7878/sleep_. Nếu bạn nhập URI _/_ vài lần như trước, bạn sẽ thấy máy chủ phản hồi nhanh chóng. Nhưng nếu bạn nhập _/sleep_ rồi tải _/_, bạn sẽ thấy _/_ phải chờ cho đến khi `sleep` tạm dừng đủ năm giây mới được tải.

Có nhiều kỹ thuật có thể dùng để tránh tình trạng các yêu cầu bị ùn lại phía sau một yêu cầu chậm, trong đó có việc sử dụng async như chúng ta đã làm ở Chương 17; kỹ thuật chúng ta sẽ triển khai là thread pool.

### Tăng thông lượng bằng thread pool

Một _thread pool_ là một nhóm các thread đã được tạo sẵn và đang chờ xử lý một tác vụ. Khi chương trình nhận được một tác vụ mới, nó giao tác vụ đó cho một thread trong pool, rồi thread đó sẽ xử lý tác vụ. Các thread còn lại trong pool sẵn sàng xử lý những tác vụ khác đến trong khi thread đầu tiên đang làm việc. Khi thread đầu tiên xử lý xong tác vụ, nó được đưa trở lại nhóm thread đang rảnh, sẵn sàng xử lý một tác vụ mới. Thread pool cho phép bạn xử lý các kết nối đồng thời, nhờ đó tăng thông lượng của máy chủ.

Chúng ta sẽ giới hạn số lượng thread trong pool ở một con số nhỏ để bảo vệ chương trình khỏi các cuộc tấn công DoS; nếu chương trình tạo một thread mới cho mỗi yêu cầu khi yêu cầu đó đến, một người gửi 10 triệu yêu cầu đến máy chủ có thể gây ra sự cố nghiêm trọng bằng cách sử dụng hết tài nguyên máy chủ và khiến quá trình xử lý yêu cầu bị đình trệ.

Vì vậy, thay vì tạo số lượng thread không giới hạn, chúng ta sẽ có một số lượng thread cố định chờ trong pool. Các yêu cầu đến sẽ được gửi đến pool để xử lý. Pool sẽ duy trì một hàng đợi các yêu cầu đến. Mỗi thread trong pool sẽ lấy một yêu cầu khỏi hàng đợi, xử lý yêu cầu đó, rồi lấy yêu cầu tiếp theo từ hàng đợi. Với thiết kế này, chúng ta có thể xử lý đồng thời tối đa _`N`_ yêu cầu, trong đó _`N`_ là số lượng thread. Nếu mỗi thread đang phản hồi một yêu cầu mất nhiều thời gian, các yêu cầu tiếp theo vẫn có thể ùn lại trong hàng đợi, nhưng chúng ta đã tăng số lượng yêu cầu kéo dài có thể xử lý trước khi tình trạng đó xảy ra.

Đây chỉ là một trong nhiều kỹ thuật giúp tăng thông lượng của máy chủ web. Những lựa chọn khác bạn có thể tìm hiểu là mô hình fork/join, mô hình I/O async đơn luồng và mô hình I/O async đa luồng. Nếu quan tâm đến chủ đề này, bạn có thể đọc thêm về các giải pháp khác và thử triển khai chúng; với một ngôn ngữ cấp thấp như Rust, bạn có thể thực hiện tất cả những lựa chọn này.

Trước khi bắt đầu triển khai thread pool, hãy bàn về cách chúng ta muốn sử dụng pool. Khi thiết kế code, viết giao diện client trước có thể giúp định hướng thiết kế. Hãy viết API của code theo cấu trúc mà bạn muốn dùng để gọi nó; sau đó, triển khai chức năng bên trong cấu trúc đó, thay vì triển khai chức năng trước rồi mới thiết kế API công khai.

Tương tự như cách chúng ta dùng phát triển hướng kiểm thử trong dự án ở Chương 12, ở đây chúng ta sẽ dùng phát triển dựa trên compiler. Chúng ta sẽ viết code gọi các hàm mong muốn, rồi xem các lỗi từ compiler để xác định cần thay đổi gì tiếp theo để code hoạt động. Tuy nhiên, trước khi làm vậy, chúng ta sẽ tìm hiểu kỹ thuật mà mình sẽ không dùng làm điểm khởi đầu.

<!-- Old headings. Do not remove or links may break. -->

<a id="code-structure-if-we-could-spawn-a-thread-for-each-request"></a>

#### Tạo một thread cho mỗi yêu cầu

Trước tiên, hãy tìm hiểu code của chúng ta có thể trông như thế nào nếu nó tạo một thread mới cho mỗi kết nối. Như đã đề cập trước đó, đây không phải kế hoạch cuối cùng vì có thể tạo ra số lượng thread không giới hạn, nhưng đây là điểm khởi đầu để trước tiên xây dựng một máy chủ đa luồng hoạt động được. Sau đó, chúng ta sẽ cải tiến bằng cách thêm thread pool; việc so sánh hai giải pháp cũng sẽ dễ dàng hơn.

Listing 21-11 cho thấy những thay đổi cần thực hiện trong `main` để tạo một thread mới xử lý từng stream bên trong vòng lặp `for`.

<Listing number="21-11" file-name="src/main.rs" caption="Spawning a new thread for each stream">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-11/src/main.rs:here}}
```

</Listing>

Như bạn đã học ở Chương 16, `thread::spawn` sẽ tạo một thread mới rồi chạy code trong closure trên thread mới đó. Nếu chạy code này và tải _/sleep_ trong trình duyệt, rồi tải _/_ trong hai tab trình duyệt khác, bạn sẽ thấy các yêu cầu đến _/_ không phải chờ _/sleep_ xử lý xong. Tuy nhiên, như đã đề cập, cuối cùng cách này sẽ khiến hệ thống quá tải vì bạn tạo thread mới mà không giới hạn số lượng.

Bạn có thể còn nhớ ở Chương 17 rằng đây chính là kiểu tình huống mà async và await phát huy tác dụng! Hãy ghi nhớ điều đó khi chúng ta xây dựng thread pool và suy nghĩ xem mọi thứ sẽ khác đi hay vẫn tương tự nếu dùng async.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-a-similar-interface-for-a-finite-number-of-threads"></a>

#### Tạo số lượng thread hữu hạn

Chúng ta muốn thread pool hoạt động theo cách tương tự và quen thuộc, để việc chuyển từ thread sang thread pool không đòi hỏi phải thay đổi nhiều trong code sử dụng API của chúng ta. Listing 21-12 cho thấy giao diện giả định của một struct `ThreadPool` mà chúng ta muốn dùng thay cho `thread::spawn`.

<Listing number="21-12" file-name="src/main.rs" caption="Our ideal `ThreadPool` interface">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch21-web-server/listing-21-12/src/main.rs:here}}
```

</Listing>

Chúng ta dùng `ThreadPool::new` để tạo một thread pool mới với số lượng thread có thể cấu hình, trong trường hợp này là bốn. Sau đó, trong vòng lặp `for`, `pool.execute` có giao diện tương tự như `thread::spawn`, ở chỗ nó nhận một closure mà pool sẽ chạy cho mỗi stream. Chúng ta cần triển khai `pool.execute` để hàm này nhận closure và giao nó cho một thread trong pool chạy. Code này chưa thể biên dịch, nhưng chúng ta sẽ thử để compiler hướng dẫn cách khắc phục.

<!-- Old headings. Do not remove or links may break. -->

<a id="building-the-threadpool-struct-using-compiler-driven-development"></a>

#### Xây dựng `ThreadPool` bằng phương pháp phát triển dựa trên compiler

Thực hiện các thay đổi trong Listing 21-12 đối với _src/main.rs_, rồi dùng các lỗi compiler từ `cargo check` để định hướng quá trình phát triển. Đây là lỗi đầu tiên chúng ta nhận được:

```console
{{#include ../listings/ch21-web-server/listing-21-12/output.txt}}
```

Tốt! Lỗi này cho biết chúng ta cần một kiểu hoặc module `ThreadPool`, vậy nên bây giờ hãy tạo nó. Phần triển khai `ThreadPool` sẽ độc lập với loại công việc mà máy chủ web đang thực hiện. Vì vậy, hãy chuyển crate `hello` từ binary crate sang library crate để chứa phần triển khai `ThreadPool`. Sau khi chuyển sang library crate, chúng ta cũng có thể dùng riêng thư viện thread pool cho mọi công việc cần đến thread pool, chứ không chỉ để phục vụ các yêu cầu web.

Tạo file _src/lib.rs_ chứa nội dung sau. Đây là định nghĩa đơn giản nhất có thể có của một struct `ThreadPool` ở thời điểm hiện tại:

<Listing file-name="src/lib.rs">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/no-listing-01-define-threadpool-struct/src/lib.rs}}
```

</Listing>


Tiếp theo, chỉnh sửa file _main.rs_ để đưa `ThreadPool` từ library crate vào scope bằng cách thêm đoạn code sau vào đầu _src/main.rs_:

<Listing file-name="src/main.rs">

```rust,ignore
{{#rustdoc_include ../listings/ch21-web-server/no-listing-01-define-threadpool-struct/src/main.rs:here}}
```

</Listing>

Code này vẫn chưa hoạt động, nhưng hãy kiểm tra lại để xem lỗi tiếp theo cần xử lý:

```console
{{#include ../listings/ch21-web-server/no-listing-01-define-threadpool-struct/output.txt}}
```

Lỗi này cho biết tiếp theo chúng ta cần tạo một associated function tên là `new` cho `ThreadPool`. Chúng ta cũng biết rằng `new` cần có một tham số có thể nhận `4` làm đối số và phải trả về một instance `ThreadPool`. Hãy triển khai hàm `new` đơn giản nhất đáp ứng những đặc điểm đó:

<Listing file-name="src/lib.rs">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/no-listing-02-impl-threadpool-new/src/lib.rs}}
```

</Listing>

Chúng tôi chọn `usize` làm kiểu của tham số `size` vì biết rằng số luồng âm không có ý nghĩa. Chúng tôi cũng biết sẽ dùng `4` này làm số phần tử trong một tập hợp các luồng, đúng với mục đích của kiểu `usize`, như đã thảo luận trong mục [“Các kiểu số nguyên”][integer-types]<!--
ignore --> ở Chương 3.

Hãy kiểm tra lại mã:

```console
{{#include ../listings/ch21-web-server/no-listing-02-impl-threadpool-new/output.txt}}
```

Giờ đây, lỗi xảy ra vì chúng ta không có phương thức `execute` trên `ThreadPool`.
Hãy nhớ lại mục [“Tạo một số lượng luồng hữu hạn”](#creating-a-finite-number-of-threads)<!-- ignore --> rằng chúng ta đã quyết định thread pool nên có giao diện tương tự như `thread::spawn`. Ngoài ra, chúng ta sẽ triển khai hàm `execute` để nhận closure được truyền vào và giao nó cho một luồng đang rảnh trong pool chạy.

Chúng ta sẽ định nghĩa phương thức `execute` trên `ThreadPool` để nhận một closure làm tham số. Hãy nhớ lại mục [“Di chuyển các giá trị được capture ra khỏi closure”][moving-out-of-closures]<!-- ignore --> ở Chương 13 rằng ta có thể nhận closure làm tham số bằng ba trait khác nhau: `Fn`, `FnMut`, và `FnOnce`. Chúng ta cần quyết định nên dùng loại closure nào ở đây. Chúng ta biết cuối cùng mình sẽ làm điều gì đó tương tự như phần triển khai `thread::spawn` trong thư viện chuẩn, vì vậy có thể xem chữ ký của `thread::spawn` áp đặt những bound nào lên tham số. Tài liệu cho chúng ta thấy như sau:

```rust,ignore
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
    where
        F: FnOnce() -> T,
        F: Send + 'static,
        T: Send + 'static,
```

Tham số kiểu `F` là phần chúng ta quan tâm ở đây; tham số kiểu `T` liên quan đến giá trị trả về và chúng ta không cần quan tâm đến nó. Ta thấy rằng `spawn` dùng `FnOnce` làm trait bound cho `F`. Có lẽ chúng ta cũng muốn như vậy, vì cuối cùng sẽ truyền đối số nhận được trong `execute` cho `spawn`. Chúng ta càng có thể tin rằng `FnOnce` là trait cần dùng, vì luồng xử lý một request chỉ thực thi closure của request đó một lần, phù hợp với `Once` trong `FnOnce`.

Tham số kiểu `F` cũng có trait bound `Send` và lifetime bound `'static`, những bound này hữu ích trong trường hợp của chúng ta: Ta cần `Send` để chuyển closure từ luồng này sang luồng khác và cần `'static` vì chưa biết luồng sẽ mất bao lâu để thực thi. Hãy tạo phương thức `execute` trên `ThreadPool`, nhận một tham số generic kiểu `F` với các bound sau:

<Listing file-name="src/lib.rs">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/no-listing-03-define-execute/src/lib.rs:here}}
```

</Listing>

Chúng ta vẫn dùng `()` sau `FnOnce` vì `FnOnce` này biểu thị một closure không nhận tham số và trả về kiểu unit `()`. Cũng như với định nghĩa hàm, có thể lược bỏ kiểu trả về khỏi chữ ký, nhưng ngay cả khi không có tham số nào, chúng ta vẫn cần dấu ngoặc đơn.

Một lần nữa, đây là cách triển khai đơn giản nhất cho phương thức `execute`: Nó không làm gì cả, nhưng hiện tại chúng ta chỉ muốn mã biên dịch được. Hãy kiểm tra lại:

```console
{{#include ../listings/ch21-web-server/no-listing-03-define-execute/output.txt}}
```

Mã đã biên dịch thành công! Nhưng lưu ý rằng nếu bạn thử `cargo run` và gửi request trong trình duyệt, bạn sẽ thấy các lỗi trong trình duyệt mà chúng ta đã thấy ở đầu chương. Thư viện của chúng ta vẫn chưa thực sự gọi closure được truyền cho `execute`!

> Lưu ý: Có một câu nói mà bạn có thể nghe được về các ngôn ngữ có trình biên dịch nghiêm ngặt, chẳng hạn như Haskell và Rust: “Nếu mã biên dịch được thì mã chạy đúng.” Nhưng câu nói này không phải lúc nào cũng đúng. Dự án của chúng ta biên dịch được, nhưng hoàn toàn không làm gì cả! Nếu đang xây dựng một dự án thực tế, hoàn chỉnh, thì đây là thời điểm thích hợp để bắt đầu viết unit test nhằm kiểm tra rằng mã _vừa_ biên dịch được _vừa_ có hành vi như mong muốn.

Hãy thử suy nghĩ: Nếu thay vì closure, chúng ta thực thi một future thì ở đây sẽ khác thế nào?

#### Xác thực số lượng luồng trong `new`

Chúng ta chưa làm gì với các tham số của `new` và `execute`. Hãy triển khai phần thân của các hàm này với hành vi mong muốn. Để bắt đầu, hãy nghĩ về `new`. Trước đó, chúng ta đã chọn kiểu không dấu cho tham số `size` vì pool có số luồng âm là vô nghĩa. Tuy nhiên, pool có không luồng nào cũng vô nghĩa, vậy mà không vẫn là một giá trị `usize` hợp lệ. Chúng ta sẽ thêm mã để kiểm tra rằng `size` lớn hơn không trước khi trả về một thể hiện `ThreadPool`, đồng thời khiến chương trình panic nếu nhận giá trị không bằng cách dùng macro `assert!`, như trong Listing 21-13.

<Listing number="21-13" file-name="src/lib.rs" caption="Implementing `ThreadPool::new` to panic if `size` is zero">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-13/src/lib.rs:here}}
```

</Listing>

Chúng ta cũng đã thêm tài liệu cho `ThreadPool` bằng doc comment.
Lưu ý rằng chúng ta đã làm theo các phương pháp viết tài liệu tốt bằng cách thêm một mục nêu rõ những trường hợp hàm có thể panic, như đã thảo luận ở Chương 14. Hãy thử chạy `cargo doc --open` rồi nhấp vào struct `ThreadPool` để xem tài liệu được tạo cho `new` trông như thế nào!

Thay vì thêm macro `assert!` như ở đây, chúng ta có thể đổi `new`
thành `build` và trả về một `Result` như đã làm với `Config::build` trong dự án I/O ở Listing 12-9. Nhưng trong trường hợp này, chúng ta quyết định rằng việc cố tạo thread pool không có luồng nào nên là một lỗi không thể khôi phục. Nếu muốn thử thách bản thân, hãy viết một hàm tên là `build` với chữ ký sau để so sánh với hàm `new`:

```rust,ignore
pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError> {
```

#### Tạo chỗ để lưu các luồng

Giờ đây, chúng ta đã có cách xác định số lượng luồng cần lưu trong pool là hợp lệ, nên có thể tạo các luồng đó và lưu chúng trong struct `ThreadPool` trước khi trả về struct. Nhưng làm thế nào để “lưu” một luồng? Hãy xem lại chữ ký của `thread::spawn`:

```rust,ignore
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
    where
        F: FnOnce() -> T,
        F: Send + 'static,
        T: Send + 'static,
```

Hàm `spawn` trả về một `JoinHandle<T>`, trong đó `T` là kiểu mà closure trả về. Hãy thử dùng cả `JoinHandle` và xem chuyện gì xảy ra. Trong trường hợp của chúng ta, các closure truyền cho thread pool sẽ xử lý kết nối và không trả về gì, vì vậy `T` sẽ là kiểu unit `()`.

Mã trong Listing 21-14 sẽ biên dịch được, nhưng hiện chưa tạo luồng nào.
Chúng ta đã thay đổi định nghĩa của `ThreadPool` để chứa một vector các thể hiện `thread::JoinHandle<()>`, khởi tạo vector với dung lượng `size`, thiết lập một vòng lặp `for` để chạy đoạn mã tạo luồng, rồi trả về một thể hiện `ThreadPool` chứa các luồng đó.

<Listing number="21-14" file-name="src/lib.rs" caption="Creating a vector for `ThreadPool` to hold the threads">

```rust,ignore,not_desired_behavior
{{#rustdoc_include ../listings/ch21-web-server/listing-21-14/src/lib.rs:here}}
```

</Listing>

Chúng ta đã đưa `std::thread` vào phạm vi trong library crate vì đang dùng `thread::JoinHandle` làm kiểu của các phần tử trong vector ở `ThreadPool`.

Sau khi nhận được kích thước hợp lệ, `ThreadPool` của chúng ta tạo một vector mới có thể chứa `size` phần tử. Hàm `with_capacity` thực hiện cùng tác vụ với `Vec::new` nhưng có một điểm khác biệt quan trọng: Hàm cấp phát trước bộ nhớ cho vector. Vì biết mình cần lưu `size` phần tử trong vector, việc cấp phát bộ nhớ trước như vậy hiệu quả hơn một chút so với dùng `Vec::new`, vốn tự thay đổi kích thước khi các phần tử được thêm vào.

Khi chạy lại `cargo check`, thao tác sẽ thành công.

<!-- Old headings. Do not remove or links may break. -->
<a id ="a-worker-struct-responsible-for-sending-code-from-the-threadpool-to-a-thread"></a>

#### Gửi mã từ `ThreadPool` đến một luồng

Chúng ta đã để lại một comment trong vòng lặp `for` ở Listing 21-14 về việc tạo luồng. Ở đây, chúng ta sẽ xem cách thực sự tạo luồng. Thư viện chuẩn cung cấp `thread::spawn` để tạo luồng, và `thread::spawn` yêu cầu một đoạn mã để luồng chạy ngay sau khi được tạo. Tuy nhiên, trong trường hợp của chúng ta, chúng ta muốn tạo các luồng rồi để chúng _chờ_ đoạn mã sẽ được gửi đến sau. Phần triển khai luồng của thư viện chuẩn không cung cấp cách nào để làm việc đó; chúng ta phải tự triển khai.

Chúng ta sẽ triển khai hành vi này bằng cách thêm một cấu trúc dữ liệu mới nằm giữa `ThreadPool` và các luồng để quản lý hành vi mới này. Chúng ta sẽ gọi cấu trúc dữ liệu này là _Worker_, một thuật ngữ phổ biến trong các phần triển khai pooling. `Worker` nhận mã cần chạy và chạy mã đó trong luồng của mình.

Hãy hình dung những người làm việc trong bếp nhà hàng: Họ chờ đến khi khách gọi món, sau đó có trách nhiệm nhận và chuẩn bị các món đó.

Thay vì lưu một vector các thể hiện `JoinHandle<()>` trong thread pool, chúng ta sẽ lưu các thể hiện của struct `Worker`. Mỗi `Worker` sẽ lưu một thể hiện `JoinHandle<()>`. Sau đó, chúng ta sẽ triển khai một phương thức trên `Worker` để nhận một closure chứa mã cần chạy và gửi nó đến luồng đang chạy để thực thi. Chúng ta cũng sẽ gán cho mỗi `Worker` một `id` để có thể phân biệt các thể hiện `Worker` khác nhau trong pool khi ghi log hoặc debug.

Sau đây là quy trình mới sẽ diễn ra khi chúng ta tạo một `ThreadPool`. Chúng ta sẽ
triển khai code gửi closure đến thread sau khi đã thiết lập `Worker`
theo cách này:

1. Định nghĩa một struct `Worker` chứa một `id` và một `JoinHandle<()>`.
2. Thay đổi `ThreadPool` để chứa một vector các thực thể `Worker`.
3. Định nghĩa một hàm `Worker::new` nhận vào một số `id` và trả về một
   thực thể `Worker` chứa `id` và một thread được tạo bằng một closure rỗng.
4. Trong `ThreadPool::new`, dùng bộ đếm vòng lặp `for` để tạo một `id`, tạo
   một `Worker` mới với `id` đó, rồi lưu `Worker` vào vector.

Nếu muốn thử thách bản thân, hãy thử tự triển khai những thay đổi này trước khi
xem code trong Listing 21-15.

Sẵn sàng chưa? Sau đây là Listing 21-15 với một cách thực hiện những thay đổi vừa nêu.

<Listing number="21-15" file-name="src/lib.rs" caption="Modifying `ThreadPool` to hold `Worker` instances instead of holding threads directly">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-15/src/lib.rs:here}}
```

</Listing>

Chúng ta đã đổi tên trường trên `ThreadPool` từ `threads` thành `workers`
vì giờ đây trường này chứa các thực thể `Worker` thay vì các thực thể
`JoinHandle<()>`. Chúng ta dùng bộ đếm trong vòng lặp `for` làm đối số cho
`Worker::new`, rồi lưu từng `Worker` mới vào vector có tên `workers`.

Code bên ngoài (như server của chúng ta trong _src/main.rs_) không cần biết các
chi tiết triển khai liên quan đến việc dùng struct `Worker` bên trong `ThreadPool`,
nên chúng ta đặt struct `Worker` và hàm `new` ở chế độ private. Hàm
`Worker::new` dùng `id` mà chúng ta truyền vào và lưu một thực thể
`JoinHandle<()>` được tạo bằng cách spawn một thread mới với closure rỗng.

> Lưu ý: Nếu hệ điều hành không thể tạo thread vì không đủ tài nguyên hệ thống,
> `thread::spawn` sẽ panic. Điều này sẽ khiến toàn bộ server của chúng ta
> panic, dù việc tạo một số thread có thể thành công. Để đơn giản, cách xử lý này
> là ổn, nhưng trong một triển khai thread pool dùng trong môi trường production,
> có lẽ bạn sẽ muốn dùng [`std::thread::Builder`][builder]<!-- ignore --> và phương thức
> [`spawn`][builder-spawn]<!-- ignore --> của nó, vốn trả về `Result`.

Code này sẽ biên dịch và lưu số lượng thực thể `Worker` mà chúng ta
chỉ định làm đối số cho `ThreadPool::new`. Nhưng chúng ta _vẫn_ chưa xử lý
closure nhận được trong `execute`. Tiếp theo, hãy xem cách thực hiện việc đó.

#### Gửi yêu cầu đến các thread qua channel

Vấn đề tiếp theo chúng ta sẽ xử lý là các closure được truyền cho `thread::spawn` hoàn
toàn không làm gì cả. Hiện tại, chúng ta nhận closure muốn thực thi trong phương thức
`execute`. Nhưng khi tạo từng `Worker` trong quá trình tạo `ThreadPool`,
chúng ta cần truyền cho `thread::spawn` một closure để chạy.

Chúng ta muốn các struct `Worker` vừa tạo lấy code cần chạy từ một hàng đợi
được giữ trong `ThreadPool`, rồi gửi code đó đến thread tương ứng để chạy.

Channel mà chúng ta đã tìm hiểu trong Chương 16—một cách đơn giản để giao tiếp giữa
hai thread—sẽ rất phù hợp với trường hợp này. Chúng ta sẽ dùng channel làm hàng đợi
công việc, và `execute` sẽ gửi một công việc từ `ThreadPool` đến các thực thể
`Worker`, rồi các thực thể này sẽ gửi công việc đến thread tương ứng. Kế hoạch như sau:

1. `ThreadPool` sẽ tạo một channel và giữ sender.
2. Mỗi `Worker` sẽ giữ receiver.
3. Chúng ta sẽ tạo một struct `Job` mới để chứa các closure muốn gửi
   qua channel.
4. Phương thức `execute` sẽ gửi công việc cần thực thi qua sender.
5. Trong thread của mình, `Worker` sẽ lặp qua receiver và thực thi các
   closure của mọi công việc nhận được.

Hãy bắt đầu bằng cách tạo một channel trong `ThreadPool::new` và giữ sender trong thực thể
`ThreadPool`, như minh họa trong Listing 21-16. Hiện tại struct `Job`
chưa chứa gì, nhưng sẽ là kiểu của các phần tử chúng ta gửi qua channel.

<Listing number="21-16" file-name="src/lib.rs" caption="Modifying `ThreadPool` to store the sender of a channel that transmits `Job` instances">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-16/src/lib.rs:here}}
```

</Listing>

Trong `ThreadPool::new`, chúng ta tạo channel mới và để pool giữ sender.
Code này sẽ biên dịch thành công.

Hãy thử truyền receiver của channel vào từng `Worker` khi thread pool tạo channel.
Chúng ta biết cần dùng receiver trong thread mà các thực thể `Worker` spawn, nên
sẽ tham chiếu đến tham số `receiver` bên trong closure. Code trong Listing 21-17
chưa thể biên dịch được.

<Listing number="21-17" file-name="src/lib.rs" caption="Passing the receiver to each `Worker`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch21-web-server/listing-21-17/src/lib.rs:here}}
```

</Listing>

Chúng ta đã thực hiện một vài thay đổi nhỏ và đơn giản: Truyền receiver vào
`Worker::new`, rồi dùng nó bên trong closure.

Khi thử kiểm tra code này, chúng ta gặp lỗi sau:

```console
{{#include ../listings/ch21-web-server/listing-21-17/output.txt}}
```

Code đang cố truyền `receiver` cho nhiều thực thể `Worker`. Như bạn còn nhớ
từ Chương 16, cách này không hiệu quả: phần triển khai channel mà Rust cung cấp là
nhiều _producer_, một _consumer_. Điều này có nghĩa là chúng ta không thể chỉ clone đầu
nhận của channel để sửa code này. Chúng ta cũng không muốn gửi một thông điệp nhiều lần
đến nhiều consumer; thay vào đó, chúng ta muốn có một danh sách thông điệp duy nhất với
nhiều thực thể `Worker`, sao cho mỗi thông điệp chỉ được xử lý một lần.

Ngoài ra, việc lấy một công việc khỏi hàng đợi channel sẽ làm thay đổi
`receiver`, nên các thread cần một cách an toàn để chia sẻ và sửa đổi
`receiver`; nếu không, chúng ta có thể gặp race condition (như đã đề cập
trong Chương 16).

Hãy nhớ lại các smart pointer an toàn cho thread đã thảo luận trong Chương 16: Để
chia sẻ quyền sở hữu giữa nhiều thread và cho phép các thread sửa đổi giá trị, chúng ta
cần dùng `Arc<Mutex<T>>`. Kiểu `Arc` sẽ cho phép nhiều thực thể
`Worker` cùng sở hữu receiver, còn `Mutex` sẽ đảm bảo chỉ một
`Worker` nhận công việc từ receiver tại một thời điểm. Listing 21-18 cho thấy
những thay đổi cần thực hiện.

<Listing number="21-18" file-name="src/lib.rs" caption="Sharing the receiver among the `Worker` instances using `Arc` and `Mutex`">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-18/src/lib.rs:here}}
```

</Listing>

Trong `ThreadPool::new`, chúng ta đặt receiver trong một `Arc` và một
`Mutex`. Với mỗi `Worker` mới, chúng ta clone `Arc` để tăng
số lượng tham chiếu, nhờ đó các thực thể `Worker` có thể cùng sở hữu receiver.

Với những thay đổi này, code đã biên dịch được! Chúng ta đang tiến triển rồi!

#### Triển khai phương thức `execute`

Cuối cùng, hãy triển khai phương thức `execute` trên `ThreadPool`. Chúng ta cũng sẽ
đổi `Job` từ một struct thành bí danh kiểu cho một trait object chứa kiểu closure
mà `execute` nhận vào. Như đã thảo luận trong phần [“Bí danh kiểu và
type alias”][type-aliases]<!-- ignore --> ở Chương 20, type alias giúp chúng ta rút gọn
các kiểu dài để dễ sử dụng. Hãy xem Listing 21-19.

<Listing number="21-19" file-name="src/lib.rs" caption="Creating a `Job` type alias for a `Box` that holds each closure and then sending the job down the channel">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-19/src/lib.rs:here}}
```

</Listing>

Sau khi tạo một thực thể `Job` mới bằng closure nhận được trong `execute`,
chúng ta gửi công việc đó qua đầu gửi của channel. Chúng ta gọi `unwrap` trên
`send` để xử lý trường hợp gửi thất bại. Điều này có thể xảy ra nếu, chẳng hạn,
chúng ta dừng tất cả thread, khiến đầu nhận ngừng nhận thông điệp mới. Hiện tại, chúng
ta không thể dừng các thread: Các thread tiếp tục chạy chừng nào pool còn tồn tại. Chúng
ta dùng `unwrap` vì biết trường hợp lỗi sẽ không xảy ra, nhưng compiler thì
không biết điều đó.

Nhưng chúng ta vẫn chưa hoàn tất! Trong `Worker`, closure được truyền cho
`thread::spawn` vẫn chỉ _tham chiếu_ đến đầu nhận của channel. Thay vào đó, closure cần
lặp vô hạn, yêu cầu đầu nhận của channel cung cấp một công việc rồi chạy công việc đó
khi nhận được. Hãy thực hiện thay đổi như trong Listing 21-20 đối với `Worker::new`.

<Listing number="21-20" file-name="src/lib.rs" caption="Receiving and executing the jobs in the `Worker` instance’s thread">

```rust,noplayground
{{#rustdoc_include ../listings/ch21-web-server/listing-21-20/src/lib.rs:here}}
```

</Listing>

Ở đây, trước tiên chúng ta gọi `lock` trên `receiver` để lấy mutex, rồi gọi
`unwrap` để panic khi có lỗi. Việc lấy khóa có thể thất bại nếu mutex ở trạng thái
_bị nhiễm độc_ (_poisoned_), điều này có thể xảy ra nếu một thread khác panic khi đang
giữ khóa thay vì giải phóng khóa. Trong tình huống này, gọi `unwrap` để khiến
thread này panic là cách xử lý đúng. Bạn có thể đổi `unwrap` thành một
`expect` với thông báo lỗi phù hợp với mình.

Nếu lấy được khóa trên mutex, chúng ta gọi `recv` để nhận một `Job` từ
channel. Một `unwrap` cuối cùng cũng bỏ qua mọi lỗi có thể xảy ra ở đây, chẳng hạn
khi thread giữ sender đã tắt; tương tự như cách phương thức `send` trả về
`Err` nếu receiver tắt.

Lệnh gọi `recv` sẽ chặn, nên nếu chưa có công việc nào, thread hiện tại sẽ
chờ cho đến khi có công việc. `Mutex<T>` đảm bảo mỗi lần chỉ có một thread
`Worker` cố yêu cầu một công việc.

Thread pool của chúng ta giờ đã hoạt động! Hãy đưa cho nó một `cargo run` rồi gửi vài
yêu cầu:

<!-- manual-regeneration
cd listings/ch21-web-server/listing-21-20
cargo run
make some requests to 127.0.0.1:7878
Không thể tự động hóa vì kết quả phụ thuộc vào các yêu cầu được gửi
-->

```console
$ cargo run
   Compiling hello v0.1.0 (file:///projects/hello)
warning: field `workers` is never read
 --> src/lib.rs:7:5
  |
6 | pub struct ThreadPool {
  |            ---------- field in this struct
7 |     workers: Vec<Worker>,
  |     ^^^^^^^
  |
  = note: `#[warn(dead_code)]` on by default

warning: fields `id` and `thread` are never read
  --> src/lib.rs:48:5
   |
47 | struct Worker {
   |        ------ fields in this struct
48 |     id: usize,
   |     ^^
49 |     thread: thread::JoinHandle<()>,
   |     ^^^^^^

warning: `hello` (lib) generated 2 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.91s
     Running `target/debug/hello`
Worker 0 got a job; executing.
Worker 2 got a job; executing.
Worker 1 got a job; executing.
Worker 3 got a job; executing.
Worker 0 got a job; executing.
Worker 2 got a job; executing.
Worker 1 got a job; executing.
Worker 3 got a job; executing.
Worker 0 got a job; executing.
Worker 2 got a job; executing.
```

Thành công! Giờ đây, chúng ta đã có một thread pool thực thi các kết nối bất đồng bộ.
Số thread được tạo ra không bao giờ vượt quá bốn, vì vậy hệ thống sẽ không bị
quá tải nếu server nhận được nhiều yêu cầu. Nếu gửi yêu cầu đến
_/sleep_, server vẫn có thể xử lý các yêu cầu khác bằng cách để một thread khác
thực thi chúng.

> Lưu ý: Nếu mở _/sleep_ đồng thời trong nhiều cửa sổ trình duyệt, các cửa sổ có thể
> tải lần lượt, cách nhau năm giây. Một số trình duyệt web thực thi tuần tự
> nhiều phiên bản của cùng một yêu cầu vì lý do caching. Giới hạn này
> không phải do web server của chúng ta gây ra.

Đây là thời điểm thích hợp để dừng lại và xem xét đoạn mã trong Listings 21-18, 21-19
và 21-20 sẽ khác ra sao nếu chúng ta dùng futures thay vì closure để thực hiện
công việc. Những kiểu nào sẽ thay đổi? Các chữ ký phương thức sẽ khác
ra sao, nếu có? Những phần nào của đoạn mã vẫn giữ nguyên?

Sau khi tìm hiểu về vòng lặp `while let` trong Chapter 17 và Chapter 19, bạn
có thể tự hỏi tại sao chúng ta không viết mã thread `Worker` như trong
Listing 21-21.

<Listing number="21-21" file-name="src/lib.rs" caption="An alternative implementation of `Worker::new` using `while let`">

```rust,ignore,not_desired_behavior
{{#rustdoc_include ../listings/ch21-web-server/listing-21-21/src/lib.rs:here}}
```

</Listing>

Đoạn mã này biên dịch và chạy được nhưng không tạo ra hành vi đa luồng như mong muốn: Một yêu cầu chậm vẫn khiến các yêu cầu khác phải chờ được
xử lý. Lý do hơi khó nhận ra: struct `Mutex` không có phương thức
`unlock` công khai vì quyền sở hữu khóa phụ thuộc vào vòng đời của
`MutexGuard<T>` bên trong `LockResult<MutexGuard<T>>` mà phương thức `lock`
trả về. Khi biên dịch, borrow checker có thể thực thi quy tắc
rằng một tài nguyên được bảo vệ bởi `Mutex` chỉ có thể được truy cập khi chúng ta đang giữ
khóa. Tuy nhiên, nếu không để ý đến vòng đời của
`MutexGuard<T>`, cách triển khai này cũng có thể khiến khóa bị giữ
lâu hơn dự định.

Trong đoạn mã ở Listing 21-20, với `let job =
receiver.lock().unwrap().recv().unwrap();` works because with `let`, mọi
giá trị tạm được dùng trong biểu thức bên phải dấu bằng sẽ bị hủy ngay khi câu lệnh
`let` kết thúc. Tuy nhiên, `while
let` (and `if let` and `match`) không hủy các giá trị tạm cho đến khi kết thúc
khối tương ứng. Trong Listing 21-21, khóa vẫn được giữ trong suốt thời gian gọi
`job()`, nghĩa là các phiên bản `Worker` khác không thể nhận công việc.

[type-aliases]: ch20-03-advanced-types.html#type-synonyms-and-type-aliases
[integer-types]: ch03-02-data-types.html#integer-types
[moving-out-of-closures]: ch13-01-closures.html#moving-captured-values-out-of-closures
[builder]: ../std/thread/struct.Builder.html
[builder-spawn]: ../std/thread/struct.Builder.html#method.spawn