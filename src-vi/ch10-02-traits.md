<!-- Old headings. Do not remove or links may break. -->

<a id="traits-defining-shared-behavior"></a>

## Định nghĩa hành vi dùng chung bằng trait

Một _trait_ định nghĩa chức năng mà một kiểu cụ thể có và có thể chia sẻ với các kiểu khác. Ta có thể dùng trait để định nghĩa hành vi dùng chung theo cách trừu tượng. Ta có thể dùng _trait bound_ để chỉ định rằng một kiểu generic có thể là bất kỳ kiểu nào có một số hành vi nhất định.

> Lưu ý: Trait tương tự như một tính năng thường được gọi là _interface_ trong các ngôn ngữ khác, dù có một số khác biệt.

### Định nghĩa một trait

Hành vi của một kiểu bao gồm các phương thức mà ta có thể gọi trên kiểu đó. Các kiểu khác nhau có cùng hành vi nếu ta có thể gọi cùng những phương thức trên tất cả các kiểu đó. Định nghĩa trait là cách nhóm các chữ ký phương thức lại với nhau để xác định một tập hợp hành vi cần thiết nhằm đạt được một mục đích nào đó.

Ví dụ, giả sử ta có nhiều struct lưu trữ các loại văn bản với độ dài khác nhau: một struct `NewsArticle` lưu giữ một bài báo được gửi từ một địa điểm cụ thể và một `SocialPost` có thể chứa tối đa 280 ký tự, cùng với metadata cho biết đó là bài đăng mới, bài đăng được đăng lại hay câu trả lời cho một bài đăng khác.

Ta muốn tạo một crate thư viện tổng hợp nội dung truyền thông có tên `aggregator`, có thể hiển thị phần tóm tắt dữ liệu được lưu trong một phiên bản `NewsArticle` hoặc `SocialPost`. Để làm vậy, ta cần một bản tóm tắt từ mỗi kiểu và sẽ yêu cầu bản tóm tắt đó bằng cách gọi phương thức `summarize` trên một phiên bản. Listing 10-12 cho thấy định nghĩa của một trait `Summary` công khai thể hiện hành vi này.

<Listing number="10-12" file-name="src/lib.rs" caption="A `Summary` trait that consists of the behavior provided by a `summarize` method">

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-12/src/lib.rs}}
```

</Listing>

Ở đây, ta khai báo một trait bằng từ khóa `trait`, sau đó là tên trait, trong trường hợp này là `Summary`. Ta cũng khai báo trait là `pub` để các crate phụ thuộc vào crate này cũng có thể sử dụng trait đó, như ta sẽ thấy trong một vài ví dụ. Bên trong cặp dấu ngoặc nhọn, ta khai báo các chữ ký phương thức mô tả hành vi của những kiểu triển khai trait này; trong trường hợp này, đó là `fn summarize(&self) -> String`.

Sau chữ ký phương thức, thay vì cung cấp phần triển khai bên trong cặp dấu ngoặc nhọn, ta dùng dấu chấm phẩy. Mỗi kiểu triển khai trait này phải cung cấp hành vi riêng cho phần thân phương thức. Trình biên dịch sẽ đảm bảo rằng mọi kiểu có trait `Summary` đều định nghĩa phương thức `summarize` với chữ ký chính xác như thế này.

Một trait có thể có nhiều phương thức bên trong: các chữ ký phương thức được liệt kê mỗi dòng một chữ ký, và mỗi dòng kết thúc bằng dấu chấm phẩy.

### Triển khai trait cho một kiểu

Giờ ta đã định nghĩa các chữ ký mong muốn cho những phương thức của trait `Summary`, ta có thể triển khai trait này cho các kiểu trong thư viện tổng hợp nội dung truyền thông. Listing 10-13 cho thấy cách triển khai trait `Summary` cho struct `NewsArticle`, sử dụng tiêu đề, tác giả và địa điểm để tạo giá trị trả về của `summarize`. Với struct `SocialPost`, ta định nghĩa `summarize` là tên người dùng theo sau là toàn bộ nội dung bài đăng, giả sử nội dung bài đăng đã được giới hạn ở 280 ký tự.

<Listing number="10-13" file-name="src/lib.rs" caption="Implementing the `Summary` trait on the `NewsArticle` and `SocialPost` types">

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-13/src/lib.rs:here}}
```

</Listing>

Triển khai trait cho một kiểu tương tự như triển khai các phương thức thông thường. Điểm khác biệt là sau `impl`, ta đặt tên trait muốn triển khai, sau đó dùng từ khóa `for`, rồi chỉ định tên kiểu mà ta muốn triển khai trait đó. Bên trong khối `impl`, ta đặt các chữ ký phương thức đã được định nghĩa trong trait. Thay vì thêm dấu chấm phẩy sau mỗi chữ ký, ta dùng cặp dấu ngoặc nhọn và điền phần thân phương thức bằng hành vi cụ thể mà ta muốn các phương thức của trait có đối với kiểu đó.

Giờ thư viện đã triển khai trait `Summary` cho `NewsArticle` và `SocialPost`, người dùng crate có thể gọi các phương thức của trait trên các phiên bản `NewsArticle` và `SocialPost` giống như cách ta gọi các phương thức thông thường. Điểm khác biệt duy nhất là người dùng cũng phải đưa trait vào phạm vi, cùng với các kiểu. Sau đây là ví dụ về cách một crate nhị phân có thể sử dụng crate thư viện `aggregator` của ta:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-01-calling-trait-method/src/main.rs}}
```

Đoạn mã này in ra `1 new post: horse_ebooks: of course, as you probably already
know, people`.

Các crate khác phụ thuộc vào crate `aggregator` cũng có thể đưa trait `Summary` vào phạm vi để triển khai `Summary` cho các kiểu của riêng mình. Có một giới hạn cần lưu ý: ta chỉ có thể triển khai một trait cho một kiểu nếu trait đó hoặc kiểu đó, hoặc cả hai, thuộc crate của ta. Ví dụ, ta có thể triển khai các trait của thư viện chuẩn như `Display` cho một kiểu tùy chỉnh như `SocialPost` trong chức năng của crate `aggregator`, vì kiểu `SocialPost` thuộc crate `aggregator` của ta. Ta cũng có thể triển khai `Summary` cho `Vec<T>` trong crate `aggregator` của ta, vì trait `Summary` thuộc crate `aggregator` của ta.

Tuy nhiên, ta không thể triển khai trait bên ngoài cho kiểu bên ngoài. Ví dụ, ta không thể triển khai trait `Display` cho `Vec<T>` trong crate `aggregator` của ta, vì cả `Display` và `Vec<T>` đều được định nghĩa trong thư viện chuẩn và không thuộc crate `aggregator` của ta. Giới hạn này là một phần của thuộc tính gọi là _tính nhất quán_ (_coherence_), cụ thể hơn là _quy tắc orphan_ (_orphan rule_), có tên như vậy vì kiểu cha không hiện diện. Quy tắc này đảm bảo mã của người khác không thể làm hỏng mã của bạn và ngược lại. Nếu không có quy tắc này, hai crate có thể triển khai cùng một trait cho cùng một kiểu, và Rust sẽ không biết nên dùng phần triển khai nào.

<!-- Old headings. Do not remove or links may break. -->

<a id="default-implementations"></a>

### Sử dụng phần triển khai mặc định

Đôi khi, việc có hành vi mặc định cho một số hoặc tất cả phương thức trong trait sẽ hữu ích hơn là yêu cầu triển khai mọi phương thức cho từng kiểu. Khi triển khai trait cho một kiểu cụ thể, ta có thể giữ nguyên hoặc ghi đè hành vi mặc định của từng phương thức.

Trong Listing 10-14, ta chỉ định một chuỗi mặc định cho phương thức `summarize` của trait `Summary` thay vì chỉ định nghĩa chữ ký phương thức như trong Listing 10-12.

<Listing number="10-14" file-name="src/lib.rs" caption="Defining a `Summary` trait with a default implementation of the `summarize` method">

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-14/src/lib.rs:here}}
```

</Listing>

Để dùng phần triển khai mặc định nhằm tóm tắt các phiên bản `NewsArticle`, ta chỉ định một khối `impl` rỗng với `impl Summary for NewsArticle {}`.

Dù không còn định nghĩa trực tiếp phương thức `summarize` trên `NewsArticle`, ta đã cung cấp phần triển khai mặc định và chỉ định rằng `NewsArticle` triển khai trait `Summary`. Vì vậy, ta vẫn có thể gọi phương thức `summarize` trên một phiên bản `NewsArticle`, như sau:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-02-calling-default-impl/src/main.rs:here}}
```

Đoạn mã này in ra `New article available! (Read more...)`.

Tạo một phần triển khai mặc định không đòi hỏi ta phải thay đổi bất cứ điều gì trong phần triển khai `Summary` cho `SocialPost` ở Listing 10-13. Lý do là cú pháp ghi đè một phần triển khai mặc định giống với cú pháp triển khai một phương thức của trait không có phần triển khai mặc định.

Phần triển khai mặc định có thể gọi các phương thức khác trong cùng trait, ngay cả khi những phương thức đó không có phần triển khai mặc định. Nhờ vậy, một trait có thể cung cấp nhiều chức năng hữu ích mà chỉ yêu cầu bên triển khai chỉ định một phần nhỏ. Ví dụ, ta có thể định nghĩa trait `Summary` với một phương thức `summarize_author` bắt buộc phải được triển khai, rồi định nghĩa phương thức `summarize` có phần triển khai mặc định gọi phương thức `summarize_author`:

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-03-default-impl-calls-other-methods/src/lib.rs:here}}
```

Để sử dụng phiên bản `Summary` này, ta chỉ cần định nghĩa `summarize_author` khi triển khai trait cho một kiểu:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-03-default-impl-calls-other-methods/src/lib.rs:impl}}
```

Sau khi định nghĩa `summarize_author`, ta có thể gọi `summarize` trên các phiên bản của struct `SocialPost`, và phần triển khai mặc định của `summarize` sẽ gọi định nghĩa `summarize_author` mà ta đã cung cấp. Vì đã triển khai `summarize_author`, trait `Summary` đã cung cấp cho ta hành vi của phương thức `summarize` mà không cần viết thêm mã. Kết quả như sau:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-03-default-impl-calls-other-methods/src/main.rs:here}}
```

Đoạn mã này in ra `1 new post: (Read more from @horse_ebooks...)`.

Lưu ý rằng không thể gọi phần triển khai mặc định từ phần triển khai ghi đè của chính phương thức đó.

<!-- Old headings. Do not remove or links may break. -->

<a id="traits-as-parameters"></a>

### Dùng trait làm tham số

Giờ bạn đã biết cách định nghĩa và triển khai trait, ta có thể tìm hiểu cách dùng trait để định nghĩa các hàm chấp nhận nhiều kiểu khác nhau. Ta sẽ dùng trait `Summary` đã triển khai cho các kiểu `NewsArticle` và `SocialPost` trong Listing 10-13 để định nghĩa hàm `notify`, hàm này gọi phương thức `summarize` trên tham số `item`, thuộc một kiểu nào đó triển khai trait `Summary`. Để làm vậy, ta dùng cú pháp `impl Trait`, như sau:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-04-traits-as-parameters/src/lib.rs:here}}
```

Thay vì chỉ định một kiểu cụ thể cho tham số `item`, chúng ta chỉ định từ khóa `impl` và tên trait. Tham số này chấp nhận mọi kiểu triển khai trait đã chỉ định. Trong phần thân của `notify`, chúng ta có thể gọi bất kỳ phương thức nào trên `item` thuộc trait `Summary`, chẳng hạn như `summarize`. Chúng ta có thể gọi `notify` và truyền vào bất kỳ thực thể nào thuộc kiểu `NewsArticle` hoặc `SocialPost`. Mã gọi hàm với bất kỳ kiểu nào khác, chẳng hạn như `String` hoặc `i32`, sẽ không biên dịch được vì các kiểu đó không triển khai `Summary`.

<!-- Old headings. Do not remove or links may break. -->

<a id="fixing-the-largest-function-with-trait-bounds"></a>

#### Cú pháp ràng buộc trait

Cú pháp `impl Trait` dùng được trong các trường hợp đơn giản, nhưng thực chất là cú pháp rút gọn cho một dạng dài hơn gọi là _ràng buộc trait (trait bound)_; dạng này trông như sau:

```rust,ignore
pub fn notify<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}
```

Dạng dài hơn này tương đương với ví dụ ở phần trước nhưng dài dòng hơn. Chúng ta đặt các ràng buộc trait cùng với khai báo tham số kiểu generic, sau dấu hai chấm và bên trong dấu ngoặc nhọn góc.

Cú pháp `impl Trait` thuận tiện và giúp mã ngắn gọn hơn trong các trường hợp đơn giản, còn cú pháp ràng buộc trait đầy đủ có thể biểu đạt những trường hợp phức tạp hơn. Ví dụ, chúng ta có thể có hai tham số cùng triển khai `Summary`. Khi dùng cú pháp `impl Trait`, ta viết như sau:

```rust,ignore
pub fn notify(item1: &impl Summary, item2: &impl Summary) {
```

Dùng `impl Trait` là phù hợp nếu muốn hàm này cho phép `item1` và `item2` có các kiểu khác nhau (miễn là cả hai kiểu đều triển khai `Summary`). Tuy nhiên, nếu muốn buộc cả hai tham số phải có cùng kiểu, chúng ta phải dùng ràng buộc trait như sau:

```rust,ignore
pub fn notify<T: Summary>(item1: &T, item2: &T) {
```

Kiểu generic `T` được chỉ định làm kiểu của các tham số `item1` và `item2` sẽ giới hạn hàm, sao cho kiểu cụ thể của giá trị được truyền làm đối số cho `item1` và `item2` phải giống nhau.

<!-- Old headings. Do not remove or links may break. -->

<a id="specifying-multiple-trait-bounds-with-the--syntax"></a>

#### Nhiều ràng buộc trait với cú pháp `+`

Chúng ta cũng có thể chỉ định nhiều hơn một ràng buộc trait. Giả sử chúng ta muốn `notify` dùng định dạng hiển thị, đồng thời dùng `summarize` trên `item`: Trong định nghĩa `notify`, chúng ta chỉ định rằng `item` phải triển khai cả `Display` lẫn `Summary`. Ta có thể làm điều đó bằng cú pháp `+`:

```rust,ignore
pub fn notify(item: &(impl Summary + Display)) {
```

Cú pháp `+` cũng hợp lệ với các ràng buộc trait trên kiểu generic:

```rust,ignore
pub fn notify<T: Summary + Display>(item: &T) {
```

Với hai ràng buộc trait đã chỉ định, phần thân của `notify` có thể gọi `summarize` và dùng `{}` để định dạng `item`.

#### Ràng buộc trait rõ ràng hơn với mệnh đề `where`

Việc dùng quá nhiều ràng buộc trait cũng có mặt hạn chế. Mỗi kiểu generic có các ràng buộc trait riêng, vì vậy những hàm có nhiều tham số kiểu generic có thể chứa rất nhiều thông tin về ràng buộc trait giữa tên hàm và danh sách tham số, khiến chữ ký hàm khó đọc. Vì lý do này, Rust có cú pháp khác để chỉ định ràng buộc trait bên trong mệnh đề `where` sau chữ ký hàm. Thay vì viết như sau:

```rust,ignore
fn some_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {
```

chúng ta có thể dùng mệnh đề `where` như sau:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-07-where-clause/src/lib.rs:here}}
```

Chữ ký hàm này gọn gàng hơn: tên hàm, danh sách tham số và kiểu trả về nằm gần nhau, tương tự như một hàm không có nhiều ràng buộc trait.

### Trả về các kiểu triển khai trait

Chúng ta cũng có thể dùng cú pháp `impl Trait` ở vị trí kiểu trả về để trả về một giá trị thuộc kiểu triển khai một trait, như minh họa dưới đây:

```rust,ignore
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-05-returning-impl-trait/src/lib.rs:here}}
```

Dùng `impl Summary` cho kiểu trả về nghĩa là chúng ta chỉ định hàm `returns_summarizable` trả về một kiểu nào đó triển khai trait `Summary`, mà không cần nêu tên kiểu cụ thể. Trong trường hợp này, `returns_summarizable` trả về một `SocialPost`, nhưng mã gọi hàm này không cần biết điều đó.

Khả năng chỉ định kiểu trả về thông qua trait mà kiểu đó triển khai đặc biệt hữu ích khi làm việc với closure và iterator, những nội dung chúng ta sẽ tìm hiểu trong Chương 13. Closure và iterator tạo ra các kiểu mà chỉ compiler biết, hoặc các kiểu có tên rất dài. Cú pháp `impl Trait` cho phép bạn chỉ định ngắn gọn rằng một hàm trả về một kiểu nào đó triển khai trait `Iterator` mà không cần viết ra một kiểu rất dài.

Tuy nhiên, bạn chỉ có thể dùng `impl Trait` khi trả về một kiểu duy nhất. Ví dụ, đoạn mã sau trả về `NewsArticle` hoặc `SocialPost`, với kiểu trả về được chỉ định là `impl Summary`, sẽ không hoạt động:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/no-listing-06-impl-trait-returns-one-type/src/lib.rs:here}}
```

Không được phép trả về `NewsArticle` hoặc `SocialPost` do các giới hạn liên quan đến cách triển khai cú pháp `impl Trait` trong compiler. Chúng ta sẽ tìm hiểu cách viết một hàm có hành vi này trong phần [“Dùng đối tượng trait để trừu tượng hóa hành vi chung”][trait-objects]<!-- ignore --> ở Chương 18.

### Dùng ràng buộc trait để triển khai phương thức có điều kiện

Bằng cách dùng ràng buộc trait với khối `impl` có tham số kiểu generic, chúng ta có thể triển khai phương thức có điều kiện cho các kiểu triển khai những trait đã chỉ định. Ví dụ, kiểu `Pair<T>` trong Listing 10-15 luôn triển khai hàm `new` để trả về một thực thể mới của `Pair<T>` (hãy nhớ lại từ phần [“Cú pháp phương thức”][methods]<!-- ignore --> ở Chương 5 rằng `Self` là bí danh kiểu cho kiểu của khối `impl`, trong trường hợp này là `Pair<T>`). Nhưng trong khối `impl` tiếp theo, `Pair<T>` chỉ triển khai phương thức `cmp_display` nếu kiểu bên trong `T` triển khai trait `PartialOrd` cho phép so sánh _và_ trait `Display` cho phép in.

<Listing number="10-15" file-name="src/lib.rs" caption="Conditionally implementing methods on a generic type depending on trait bounds">

```rust,noplayground
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-15/src/lib.rs}}
```

</Listing>

Chúng ta cũng có thể triển khai có điều kiện một trait cho bất kỳ kiểu nào triển khai một trait khác. Các triển khai trait áp dụng cho mọi kiểu thỏa mãn các ràng buộc trait được gọi là _triển khai tổng quát (blanket implementation)_ và được dùng rộng rãi trong thư viện chuẩn Rust. Ví dụ, thư viện chuẩn triển khai trait `ToString` cho mọi kiểu triển khai trait `Display`. Khối `impl` trong thư viện chuẩn trông tương tự như đoạn mã sau:

```rust,ignore
impl<T: Display> ToString for T {
    // --snip--
}
```

Vì thư viện chuẩn có triển khai tổng quát này, chúng ta có thể gọi phương thức `to_string` được định nghĩa bởi trait `ToString` trên mọi kiểu triển khai trait `Display`. Ví dụ, chúng ta có thể chuyển số nguyên thành các giá trị `String` tương ứng như sau, vì số nguyên triển khai `Display`:

```rust
let s = 3.to_string();
```

Các triển khai tổng quát xuất hiện trong tài liệu về trait, ở phần “Implementors”.

Trait và ràng buộc trait cho phép chúng ta viết mã dùng tham số kiểu generic để giảm sự lặp lại, đồng thời cho compiler biết chúng ta muốn kiểu generic có hành vi cụ thể nào. Sau đó, compiler có thể dùng thông tin về ràng buộc trait để kiểm tra rằng mọi kiểu cụ thể được dùng cùng mã của chúng ta đều cung cấp hành vi phù hợp. Trong các ngôn ngữ định kiểu động, chúng ta sẽ gặp lỗi lúc runtime nếu gọi một phương thức trên kiểu không định nghĩa phương thức đó. Nhưng Rust chuyển những lỗi này sang thời điểm biên dịch, buộc chúng ta phải sửa vấn đề trước khi mã có thể chạy. Ngoài ra, chúng ta không cần viết mã để kiểm tra hành vi lúc runtime, vì việc đó đã được kiểm tra lúc biên dịch. Cách làm này cải thiện hiệu năng mà không phải từ bỏ tính linh hoạt của generic.

[trait-objects]: ch18-02-trait-objects.html#using-trait-objects-to-abstract-over-shared-behavior
[methods]: ch05-03-method-syntax.html#method-syntax