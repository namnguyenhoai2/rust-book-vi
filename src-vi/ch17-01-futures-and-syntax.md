## Futures và cú pháp Async

Các thành phần chính của lập trình bất đồng bộ trong Rust là _future_ và các từ khóa `async` cùng `await` của Rust.

Một _future_ là một giá trị có thể chưa sẵn sàng ngay lúc này nhưng sẽ sẵn sàng vào một thời điểm nào đó trong tương lai. (Khái niệm này cũng xuất hiện trong nhiều ngôn ngữ, đôi khi với tên gọi khác như _task_ hoặc _promise_.) Rust cung cấp một trait `Future` làm nền tảng để có thể triển khai các thao tác async khác nhau bằng những cấu trúc dữ liệu khác nhau nhưng vẫn dùng chung một giao diện. Trong Rust, future là các kiểu triển khai trait `Future`. Mỗi future lưu trữ thông tin riêng về tiến độ đã đạt được và ý nghĩa của trạng thái “sẵn sàng”.

Bạn có thể áp dụng từ khóa `async` cho các khối lệnh và hàm để chỉ định rằng chúng có thể bị tạm dừng rồi tiếp tục. Trong một khối async hoặc hàm async, bạn có thể dùng từ khóa `await` để _await một future_ (tức là chờ cho đến khi future sẵn sàng). Bất kỳ vị trí nào bạn await một future trong khối async hoặc hàm async đều có thể là nơi khối lệnh hoặc hàm tạm dừng rồi tiếp tục. Quá trình kiểm tra một future để xem giá trị của nó đã sẵn sàng hay chưa được gọi là _polling_.

Một số ngôn ngữ khác, chẳng hạn như C# và JavaScript, cũng dùng các từ khóa `async` và `await` để lập trình async. Nếu đã quen với những ngôn ngữ đó, bạn có thể nhận thấy một số khác biệt đáng kể trong cách Rust xử lý cú pháp. Những khác biệt này có lý do chính đáng, như chúng ta sẽ thấy!

Khi viết Rust async, phần lớn thời gian chúng ta dùng các từ khóa `async` và `await`. Rust biên dịch chúng thành mã tương đương sử dụng trait `Future`, giống như cách Rust biên dịch các vòng lặp `for` thành mã tương đương sử dụng trait `Iterator`. Tuy nhiên, vì Rust cung cấp trait `Future`, bạn cũng có thể tự triển khai trait này cho các kiểu dữ liệu của mình khi cần. Nhiều hàm mà chúng ta sẽ gặp trong chương này trả về các kiểu có phần triển khai `Future` riêng. Cuối chương, chúng ta sẽ quay lại định nghĩa của trait này và tìm hiểu sâu hơn về cách nó hoạt động; nhưng những thông tin trên đã đủ để tiếp tục.

Có thể tất cả những điều này vẫn hơi trừu tượng, vậy hãy viết chương trình async đầu tiên: một trình thu thập dữ liệu web nhỏ. Chúng ta sẽ truyền vào hai URL từ dòng lệnh, tải cả hai đồng thời và trả về kết quả của URL hoàn tất trước. Ví dụ này có khá nhiều cú pháp mới, nhưng đừng lo—chúng ta sẽ giải thích mọi thứ cần biết trong quá trình thực hiện.

## Chương trình Async đầu tiên

Để chương này tập trung vào việc học async thay vì phải xoay xở với nhiều phần của hệ sinh thái, chúng tôi đã tạo crate `trpl` (`trpl` là viết tắt của “The Rust Programming Language”). Crate này tái xuất tất cả các kiểu, trait và hàm bạn cần, chủ yếu từ các crate [`futures`][futures-crate]<!-- ignore --> và [`tokio`][tokio]<!-- ignore -->. Crate `futures` là nơi chính thức để thử nghiệm mã async trong Rust, và cũng chính là nơi trait `Future` được thiết kế ban đầu. Hiện nay, Tokio là async runtime được dùng rộng rãi nhất trong Rust, đặc biệt là cho các ứng dụng web. Ngoài ra còn có những runtime tuyệt vời khác, có thể phù hợp hơn với mục đích của bạn. Chúng tôi sử dụng crate `tokio` ở bên dưới `trpl` vì crate này đã được kiểm thử kỹ lưỡng và được sử dụng rộng rãi.

Trong một số trường hợp, `trpl` cũng đổi tên hoặc bọc các API ban đầu để giúp bạn tập trung vào những chi tiết liên quan đến chương này. Nếu muốn hiểu crate này làm gì, chúng tôi khuyến khích bạn xem [mã nguồn của crate][crate-source]. Bạn sẽ thấy mỗi phần được tái xuất đến từ crate nào, và chúng tôi đã để lại nhiều chú thích giải thích chức năng của crate.

Tạo một dự án binary mới có tên `hello-async` và thêm crate `trpl` làm dependency:

```console
$ cargo new hello-async
$ cd hello-async
$ cargo add trpl
```

Giờ đây, chúng ta có thể dùng các thành phần do `trpl` cung cấp để viết chương trình async đầu tiên. Chúng ta sẽ xây dựng một công cụ dòng lệnh nhỏ để tải hai trang web, lấy phần tử `<title>` từ mỗi trang và in ra tiêu đề của trang hoàn tất toàn bộ quá trình trước.

### Định nghĩa hàm page_title

Hãy bắt đầu bằng cách viết một hàm nhận URL của một trang làm tham số, gửi yêu cầu đến URL đó và trả về văn bản của phần tử `<title>` (xem Listing 17-1).

<Listing number="17-1" file-name="src/main.rs" caption="Defining an async function to get the title element from an HTML page">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-01/src/main.rs:all}}
```

</Listing>

Trước tiên, chúng ta định nghĩa một hàm có tên `page_title` và đánh dấu hàm bằng từ khóa `async`. Sau đó, chúng ta dùng hàm `trpl::get` để tải URL được truyền vào và thêm từ khóa `await` để await phản hồi. Để lấy văn bản của `response`, chúng ta gọi phương thức `text` của nó rồi một lần nữa dùng từ khóa `await` để await. Cả hai bước này đều là bất đồng bộ. Với hàm `get`, chúng ta phải chờ máy chủ gửi lại phần đầu tiên của phản hồi, trong đó có các HTTP header, cookie, v.v.; phần này có thể được gửi riêng với phần thân phản hồi. Đặc biệt khi phần thân rất lớn, có thể mất một khoảng thời gian để nhận được toàn bộ. Vì chúng ta phải chờ _toàn bộ_ phản hồi đến nơi nên phương thức `text` cũng là async.

Chúng ta phải await rõ ràng cả hai future này, vì future trong Rust là _lazy_: chúng không làm gì cho đến khi bạn yêu cầu bằng từ khóa `await`. (Thực tế, Rust sẽ đưa ra cảnh báo của compiler nếu bạn không sử dụng một future.) Điều này có thể gợi bạn nhớ đến phần thảo luận về iterator trong mục [“Xử lý một chuỗi phần tử bằng iterator”][iterators-lazy]<!-- ignore --> ở Chương 13. Iterator không làm gì trừ khi bạn gọi phương thức `next` của chúng—trực tiếp hoặc thông qua các vòng lặp `for` hay các phương thức như `map`, vốn sử dụng `next` ở bên dưới. Tương tự, future không làm gì trừ khi bạn yêu cầu chúng một cách tường minh. Tính lazy này cho phép Rust tránh chạy mã async cho đến khi thực sự cần thiết.

> Lưu ý: Điều này khác với hành vi chúng ta đã thấy khi dùng `thread::spawn`
> trong mục [“Tạo một thread mới bằng spawn”][thread-spawn]<!-- ignore -->
> ở Chương 16, nơi closure được truyền cho thread khác bắt đầu chạy ngay lập tức.
> Điều này cũng khác với cách tiếp cận async của nhiều ngôn ngữ khác.
> Tuy nhiên, đây là điều quan trọng để Rust có thể đảm bảo hiệu năng,
> giống như với iterator.

Khi đã có `response_text`, chúng ta có thể phân tích nó thành một instance của kiểu `Html` bằng `Html::parse`. Thay vì một chuỗi thô, giờ đây chúng ta có một kiểu dữ liệu cho phép làm việc với HTML dưới dạng cấu trúc dữ liệu phong phú hơn. Cụ thể, chúng ta có thể dùng phương thức `select_first` để tìm phần tử đầu tiên khớp với một CSS selector nhất định. Bằng cách truyền chuỗi `"title"`, chúng ta sẽ nhận được phần tử `<title>` đầu tiên trong tài liệu, nếu có. Vì có thể không có phần tử nào khớp nên `select_first` trả về một `Option<ElementRef>`. Cuối cùng, chúng ta dùng phương thức `Option::map`, cho phép làm việc với giá trị trong `Option` nếu có, và không làm gì nếu không có. (Ở đây chúng ta cũng có thể dùng biểu thức `match`, nhưng `map` đúng phong cách Rust hơn.) Trong phần thân của hàm truyền cho `map`, chúng ta gọi `inner_html` trên `title` để lấy nội dung, vốn là một `String`. Sau cùng, chúng ta có một `Option<String>`.

Lưu ý rằng từ khóa `await` của Rust đứng _sau_ biểu thức mà bạn đang await, chứ không đứng trước. Nói cách khác, đây là một từ khóa _hậu tố_. Điều này có thể khác với những gì bạn đã quen nếu từng dùng `async` trong các ngôn ngữ khác, nhưng trong Rust, cách viết này giúp thao tác với các chuỗi phương thức thuận tiện hơn nhiều. Vì vậy, chúng ta có thể sửa phần thân của `page_title` để nối các lời gọi hàm `trpl::get` và `text` với nhau bằng `await` ở giữa, như minh họa trong Listing 17-2.

<Listing number="17-2" file-name="src/main.rs" caption="Chaining with the `await` keyword">

```rust
{{#rustdoc_include ../listings/ch17-async-await/listing-17-02/src/main.rs:chaining}}
```

</Listing>

Vậy là chúng ta đã viết thành công hàm async đầu tiên! Trước khi thêm một đoạn mã vào `main` để gọi hàm này, hãy cùng tìm hiểu thêm một chút về những gì chúng ta đã viết và ý nghĩa của nó.

Khi Rust thấy một _khối lệnh_ được đánh dấu bằng từ khóa `async`, Rust biên dịch khối lệnh đó thành một kiểu dữ liệu ẩn danh, duy nhất, triển khai trait `Future`. Khi Rust thấy một _hàm_ được đánh dấu bằng `async`, Rust biên dịch hàm đó thành một hàm không phải async, có phần thân là một khối async. Kiểu trả về của hàm async là kiểu của kiểu dữ liệu ẩn danh mà compiler tạo ra cho khối async đó.

Do đó, viết `async fn` tương đương với viết một hàm trả về một _future_ có kiểu trả về tương ứng. Đối với compiler, định nghĩa hàm như `async fn page_title` trong Listing 17-1 gần tương đương với một hàm không phải async được định nghĩa như sau:

```rust
# extern crate trpl; // required for mdbook test
use std::future::Future;
use trpl::Html;

fn page_title(url: &str) -> impl Future<Output = Option<String>> {
    async move {
        let text = trpl::get(url).await.text().await;
        Html::parse(&text)
            .select_first("title")
            .map(|title| title.inner_html())
    }
}
```

Hãy cùng xem qua từng phần của phiên bản đã chuyển đổi:

- Nó sử dụng cú pháp `impl Trait` mà chúng ta đã thảo luận ở Chương 10, trong phần [“Trait làm tham số”][impl-trait]<!-- ignore -->.
- Giá trị trả về triển khai trait `Future` với kiểu liên kết là `Output`. Lưu ý rằng kiểu `Output` là `Option<String>`, giống với kiểu trả về ban đầu của phiên bản `async fn` của `page_title`.
- Toàn bộ code được gọi trong thân hàm ban đầu được đặt trong một khối `async move`. Hãy nhớ rằng các khối là biểu thức. Toàn bộ khối này chính là biểu thức được hàm trả về.
- Khối async này tạo ra một giá trị có kiểu `Option<String>`, như vừa mô tả. Giá trị đó khớp với kiểu `Output` trong kiểu trả về. Điều này cũng giống như các khối khác mà bạn đã thấy.
- Thân hàm mới là một khối `async move` vì cách nó sử dụng tham số `url`. (Chúng ta sẽ thảo luận kỹ hơn về `async` so với `async move` ở phần sau của chương.)

Giờ chúng ta có thể gọi `page_title` trong `main`.

<!-- Old headings. Do not remove or links may break. -->

<a id ="determining-a-single-pages-title"></a>

### Thực thi hàm async bằng runtime

Để bắt đầu, chúng ta sẽ lấy tiêu đề của một trang duy nhất, như trong Listing 17-3.
Đáng tiếc là đoạn code này chưa biên dịch được.

<Listing number="17-3" file-name="src/main.rs" caption="Calling the `page_title` function from `main` with a user-supplied argument">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch17-async-await/listing-17-03/src/main.rs:main}}
```

</Listing>

Chúng ta làm theo mẫu đã dùng để lấy các đối số dòng lệnh trong phần
[“Chấp nhận đối số dòng lệnh”][cli-args]<!-- ignore --> ở
Chương 12. Sau đó, chúng ta truyền đối số URL cho `page_title` và đợi kết quả.
Vì giá trị do future tạo ra là một `Option<String>`, chúng ta dùng biểu thức
`match` để in các thông báo khác nhau, tùy vào việc trang đó có
`<title>` hay không.

Chúng ta chỉ có thể dùng từ khóa `await` trong các hàm hoặc khối async,
và Rust không cho phép đánh dấu hàm đặc biệt `main` là `async`.

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-03
cargo build
copy just the compiler error
-->

```text
error[E0752]: `main` function is not allowed to be `async`
 --> src/main.rs:6:1
  |
6 | async fn main() {
  | ^^^^^^^^^^^^^^^ `main` function is not allowed to be `async`
```

Lý do không thể đánh dấu `main` là `async` là vì code async cần một _runtime_:
một crate Rust quản lý các chi tiết của việc thực thi code bất đồng bộ. Hàm
`main` của chương trình có thể _khởi tạo_ một runtime, nhưng bản thân nó
_không phải_ là runtime. (Chúng ta sẽ tìm hiểu thêm về lý do sau.) Mọi chương trình Rust
thực thi code async đều có ít nhất một nơi thiết lập runtime để thực thi các future.

Hầu hết ngôn ngữ hỗ trợ async đều tích hợp runtime, nhưng Rust thì không. Thay vào đó,
có nhiều runtime async khác nhau, mỗi runtime có những đánh đổi phù hợp với trường hợp sử dụng
mà nó nhắm đến. Ví dụ, một web server có thông lượng cao, nhiều lõi CPU và dung lượng RAM lớn có
nhu cầu rất khác với một vi điều khiển chỉ có một lõi, ít RAM và không thể cấp phát trên heap.
Các crate cung cấp những runtime đó cũng thường cung cấp các phiên bản async của những chức năng
phổ biến như I/O tệp hoặc mạng.

Ở đây và trong phần còn lại của chương, chúng ta sẽ dùng hàm `block_on`
từ crate `trpl`, nhận một future làm đối số và chặn luồng hiện tại cho đến khi
future này chạy xong. Ở phía sau, việc gọi `block_on` thiết lập runtime bằng crate
`tokio` để chạy future được truyền vào (hành vi `block_on` của crate
`trpl` tương tự như các hàm `block_on` của những crate runtime khác). Khi future hoàn tất,
`block_on` trả về bất kỳ giá trị nào mà future tạo ra.

Chúng ta có thể truyền trực tiếp future được `page_title` trả về cho `block_on` và,
khi future hoàn tất, có thể dùng match trên `Option<String>` thu được như đã thử làm trong Listing 17-3.
Tuy nhiên, trong hầu hết ví dụ của chương này (và trong phần lớn code async ngoài thực tế), chúng ta sẽ làm
nhiều hơn là chỉ gọi một hàm async. Vì vậy, thay vào đó, chúng ta sẽ truyền một khối `async`
và đợi kết quả của lời gọi `page_title` một cách tường minh, như trong Listing 17-4.

<Listing number="17-4" caption="Awaiting an async block with `trpl::block_on`" file-name="src/main.rs">

<!-- should_panic,noplayground because mdbook test does not pass args -->

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch17-async-await/listing-17-04/src/main.rs:run}}
```

</Listing>

Khi chạy đoạn code này, chúng ta nhận được hành vi như mong đợi ban đầu:

<!-- manual-regeneration
cd listings/ch17-async-await/listing-17-04
cargo build # skip all the build noise
cargo run -- "https://www.rust-lang.org"
# copy the output here
-->

```console
$ cargo run -- "https://www.rust-lang.org"
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.05s
     Running `target/debug/async_await 'https://www.rust-lang.org'`
The title for https://www.rust-lang.org was
            Rust Programming Language
```

Phù—cuối cùng chúng ta cũng có code async hoạt động! Nhưng trước khi thêm code để cho hai trang cạnh tranh với nhau, hãy cùng quay lại tìm hiểu sơ qua cách future hoạt động.

Mỗi _điểm await_—tức là mọi nơi code sử dụng từ khóa `await`—đều là nơi quyền điều khiển được trả lại cho runtime. Để làm được điều đó, Rust cần theo dõi trạng thái liên quan đến khối async để runtime có thể bắt đầu một công việc khác rồi quay lại khi đã sẵn sàng thử tiếp tục công việc ban đầu. Đây là một state machine ẩn, như thể bạn viết một enum như sau để lưu trạng thái hiện tại tại mỗi điểm await:

```rust
{{#rustdoc_include ../listings/ch17-async-await/no-listing-state-machine/src/lib.rs:enum}}
```

Tuy nhiên, tự viết code chuyển đổi giữa từng trạng thái sẽ rất tẻ nhạt và dễ gây lỗi, nhất là khi sau này bạn cần thêm chức năng và trạng thái vào code. May mắn thay, trình biên dịch Rust tự động tạo và quản lý các cấu trúc dữ liệu state machine cho code async. Các quy tắc thông thường về borrowing và ownership đối với cấu trúc dữ liệu vẫn được áp dụng, và may mắn là trình biên dịch cũng kiểm tra những quy tắc đó giúp chúng ta, đồng thời cung cấp các thông báo lỗi hữu ích. Chúng ta sẽ xem xét một vài trường hợp như vậy ở phần sau của chương.

Cuối cùng, phải có thứ gì đó thực thi state machine này, và thứ đó chính là runtime. (Đây là lý do bạn có thể bắt gặp thuật ngữ _executor_ khi tìm hiểu về runtime: executor là thành phần trong runtime chịu trách nhiệm thực thi code async.)

Giờ bạn đã hiểu vì sao trình biên dịch ngăn chúng ta biến chính `main` thành hàm async trong Listing 17-3. Nếu `main` là hàm async, thì sẽ cần một thành phần khác quản lý state machine cho future mà `main` trả về, nhưng `main` lại là điểm bắt đầu của chương trình! Thay vào đó, chúng ta đã gọi hàm `trpl::block_on` trong `main` để thiết lập runtime và chạy future do khối `async` trả về cho đến khi hoàn tất.

> Lưu ý: Một số runtime cung cấp macro để bạn _có thể_ viết hàm `main` async.
> Các macro đó viết lại `async fn main() { ... }` thành một `fn
> main` bình thường, thực hiện đúng như những gì chúng ta đã làm thủ công trong Listing 17-4: gọi một
> hàm chạy một future đến khi hoàn tất, giống như `trpl::block_on`.

Giờ hãy kết hợp các phần này lại và xem cách viết code đồng thời.

<!-- Old headings. Do not remove or links may break. -->

<a id="racing-our-two-urls-against-each-other"></a>

### Để hai URL cạnh tranh với nhau đồng thời

Trong Listing 17-5, chúng ta gọi `page_title` với hai URL khác nhau được truyền vào từ
dòng lệnh, rồi cho chúng cạnh tranh bằng cách chọn future hoàn tất trước.

<Listing number="17-5" caption="Calling `page_title` for two URLs to see which returns first" file-name="src/main.rs">

<!-- should_panic,noplayground because mdbook does not pass args -->

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch17-async-await/listing-17-05/src/main.rs:all}}
```

</Listing>

Trước tiên, chúng ta gọi `page_title` cho từng URL do người dùng cung cấp. Chúng ta lưu
các future thu được vào `title_fut_1` và `title_fut_2`. Hãy nhớ rằng chúng chưa
làm gì cả, vì future là lazy và chúng ta vẫn chưa đợi chúng. Sau đó, chúng ta truyền các future cho
`trpl::select`, hàm này trả về một giá trị cho biết future nào trong số các future được truyền vào
hoàn tất trước.

> Lưu ý: Bên dưới, `trpl::select` được xây dựng dựa trên hàm tổng quát hơn `select`
> được định nghĩa trong crate `futures`. Hàm `select` của crate `futures`
> có thể làm được nhiều việc mà hàm `trpl::select` không thể, nhưng
> nó cũng phức tạp hơn một chút, nên hiện tại chúng ta có thể tạm bỏ qua.

Future nào “thắng” cũng đều hợp lệ, nên việc trả về một `Result` là không hợp lý.
Thay vào đó, `trpl::select` trả về một kiểu mà chúng ta chưa thấy trước đây:
`trpl::Either`. Kiểu `Either` hơi giống `Result` ở chỗ nó có hai trường hợp.
Tuy nhiên, không giống `Result`, `Either` không gắn liền với khái niệm thành công
hay thất bại. Thay vào đó, nó dùng `Left` và `Right` để biểu thị
“một trong hai”:

```rust
enum Either<A, B> {
    Left(A),
    Right(B),
}
```

Hàm `select` trả về `Left` cùng với đầu ra của future đó nếu đối số thứ nhất thắng,
và trả về `Right` cùng với đầu ra của future thứ hai nếu future _đó_ thắng. Điều này khớp với thứ tự
các đối số khi gọi hàm: đối số thứ nhất nằm bên trái đối số thứ hai.

Chúng ta cũng cập nhật `page_title` để trả về URL đã truyền vào. Nhờ vậy, nếu trang hoàn tất trước
không có `<title>` mà chúng ta có thể phân giải, chúng ta vẫn có thể in ra một thông báo có ý nghĩa.
Khi đã có thông tin đó, chúng ta hoàn tất bằng cách cập nhật đầu ra `println!` để cho biết URL nào
hoàn tất trước và trang web tại URL đó có `<title>` hay không.

Giờ bạn đã xây dựng được một web scraper nhỏ hoạt động tốt! Hãy chọn một vài URL và chạy công cụ dòng lệnh. Bạn có thể nhận thấy một số trang luôn nhanh hơn những trang khác, trong khi ở những trường hợp khác, trang nhanh hơn lại thay đổi theo từng lần chạy. Quan trọng hơn, bạn đã học được những kiến thức cơ bản về cách làm việc với futures, vậy giờ chúng ta có thể tìm hiểu sâu hơn về những việc có thể làm với async.

[impl-trait]: ch10-02-traits.html#traits-as-parameters
[iterators-lazy]: ch13-02-iterators.html
[thread-spawn]: ch16-01-threads.html#creating-a-new-thread-with-spawn
[cli-args]: ch12-01-accepting-command-line-arguments.html

<!-- TODO: ánh xạ phiên bản liên kết nguồn sang phiên bản Rust? -->

[crate-source]: https://github.com/rust-lang/book/tree/main/packages/trpl
[futures-crate]: https://crates.io/crates/futures
[tokio]: https://tokio.rs