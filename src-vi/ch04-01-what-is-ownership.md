## Quyền sở hữu là gì?

_Quyền sở hữu_ là tập hợp các quy tắc chi phối cách chương trình Rust quản lý bộ nhớ.
Mọi chương trình đều phải quản lý cách sử dụng bộ nhớ máy tính khi đang chạy.
Một số ngôn ngữ có bộ thu gom rác thường xuyên tìm kiếm vùng nhớ không còn được sử dụng khi chương trình chạy; ở những ngôn ngữ khác, lập trình viên phải cấp phát và giải phóng bộ nhớ một cách tường minh. Rust sử dụng cách tiếp cận thứ ba: Bộ nhớ được quản lý thông qua hệ thống quyền sở hữu với một tập hợp quy tắc được trình biên dịch kiểm tra. Nếu vi phạm bất kỳ quy tắc nào, chương trình sẽ không biên dịch được. Các tính năng quyền sở hữu không làm chậm chương trình khi chạy.

Vì quyền sở hữu là một khái niệm mới với nhiều lập trình viên nên bạn sẽ cần thời gian để làm quen. Tin tốt là bạn càng có nhiều kinh nghiệm với Rust và các quy tắc của hệ thống quyền sở hữu, bạn càng dễ phát triển một cách tự nhiên những đoạn mã an toàn và hiệu quả. Hãy kiên trì nhé!

Khi hiểu về quyền sở hữu, bạn sẽ có nền tảng vững chắc để tìm hiểu các tính năng làm nên nét độc đáo của Rust. Trong chương này, bạn sẽ tìm hiểu về quyền sở hữu qua một số ví dụ tập trung vào một cấu trúc dữ liệu rất phổ biến: chuỗi.

> ### Ngăn xếp và Heap
>
> Nhiều ngôn ngữ lập trình không yêu cầu bạn thường xuyên nghĩ đến ngăn xếp (stack) và heap. Nhưng trong một ngôn ngữ lập trình hệ thống như Rust, việc một giá trị nằm trên ngăn xếp hay heap ảnh hưởng đến cách ngôn ngữ hoạt động và lý do bạn phải đưa ra một số quyết định nhất định. Một số phần về quyền sở hữu sẽ được giải thích dựa trên ngăn xếp và heap ở phần sau của chương này, vì vậy dưới đây là lời giải thích ngắn để bạn chuẩn bị.
>
> Cả ngăn xếp và heap đều là những phần bộ nhớ mà mã của bạn có thể sử dụng khi chạy, nhưng chúng được tổ chức theo những cách khác nhau. Ngăn xếp lưu trữ các giá trị theo thứ tự chúng được đưa vào và lấy các giá trị ra theo thứ tự ngược lại. Cách này được gọi là _vào sau, ra trước (LIFO)_. Hãy hình dung một chồng đĩa: Khi thêm đĩa, bạn đặt chúng lên trên cùng của chồng, còn khi cần một chiếc đĩa, bạn lấy một chiếc từ trên cùng xuống. Việc thêm hoặc lấy đĩa ở giữa hay dưới đáy sẽ không hiệu quả! Thêm dữ liệu được gọi là _đẩy vào ngăn xếp_, còn lấy dữ liệu ra được gọi là _lấy khỏi ngăn xếp_. Mọi dữ liệu lưu trên ngăn xếp đều phải có kích thước cố định, đã biết. Dữ liệu có kích thước chưa biết tại thời điểm biên dịch hoặc có thể thay đổi kích thước phải được lưu trên heap.
>
> Heap ít có trật tự hơn: Khi đưa dữ liệu vào heap, bạn yêu cầu một lượng không gian nhất định. Bộ cấp phát bộ nhớ tìm một vùng trống đủ lớn trong heap, đánh dấu vùng đó là đang được sử dụng rồi trả về một _con trỏ_, tức địa chỉ của vùng nhớ đó. Quá trình này được gọi là _cấp phát trên heap_ và đôi khi được gọi tắt là _cấp phát_ (đẩy giá trị vào ngăn xếp không được xem là cấp phát). Vì con trỏ trỏ đến heap có kích thước cố định, đã biết, bạn có thể lưu con trỏ trên ngăn xếp; nhưng khi cần dữ liệu thực tế, bạn phải lần theo con trỏ. Hãy hình dung bạn đang ngồi trong một nhà hàng. Khi bước vào, bạn cho biết nhóm mình có bao nhiêu người, rồi người đón khách tìm một bàn trống đủ chỗ cho cả nhóm và dẫn bạn đến đó. Nếu có người trong nhóm đến muộn, họ có thể hỏi bạn ngồi ở đâu để tìm đến.
>
> Đẩy dữ liệu vào ngăn xếp nhanh hơn cấp phát trên heap vì bộ cấp phát không cần tìm chỗ để lưu dữ liệu mới; vị trí đó luôn nằm trên cùng của ngăn xếp. Ngược lại, cấp phát không gian trên heap đòi hỏi nhiều thao tác hơn vì trước tiên bộ cấp phát phải tìm một vùng đủ lớn để chứa dữ liệu, sau đó thực hiện các công việc quản lý để chuẩn bị cho lần cấp phát tiếp theo.
>
> Truy cập dữ liệu trên heap thường chậm hơn truy cập dữ liệu trên ngăn xếp vì bạn phải lần theo con trỏ để đến được dữ liệu. Bộ xử lý hiện đại hoạt động nhanh hơn nếu ít phải nhảy giữa các vùng nhớ. Tiếp tục với phép so sánh trên, hãy hình dung một nhân viên phục vụ nhận yêu cầu từ nhiều bàn trong nhà hàng. Cách hiệu quả nhất là nhận hết yêu cầu ở một bàn rồi mới chuyển sang bàn tiếp theo. Nhận một yêu cầu ở bàn A, rồi một yêu cầu ở bàn B, sau đó lại ở bàn A rồi lại ở bàn B sẽ chậm hơn nhiều. Tương tự, bộ xử lý thường làm việc hiệu quả hơn khi xử lý dữ liệu nằm gần các dữ liệu khác (như trên ngăn xếp) thay vì ở xa hơn (như trên heap).
>
> Khi mã của bạn gọi một hàm, các giá trị được truyền vào hàm (có thể bao gồm cả con trỏ đến dữ liệu trên heap) và các biến cục bộ của hàm sẽ được đẩy vào ngăn xếp. Khi hàm kết thúc, các giá trị đó sẽ được lấy khỏi ngăn xếp.
>
> Theo dõi những phần mã nào đang sử dụng dữ liệu nào trên heap, giảm thiểu lượng dữ liệu trùng lặp trên heap và dọn dẹp dữ liệu không còn sử dụng trên heap để không hết chỗ là những vấn đề mà quyền sở hữu giải quyết. Khi đã hiểu về quyền sở hữu, bạn sẽ không cần thường xuyên nghĩ đến ngăn xếp và heap. Tuy nhiên, biết rằng mục đích chính của quyền sở hữu là quản lý dữ liệu trên heap có thể giúp bạn hiểu vì sao cơ chế này hoạt động như vậy.

### Các quy tắc về quyền sở hữu

Trước tiên, hãy cùng xem các quy tắc về quyền sở hữu. Hãy ghi nhớ những quy tắc này khi chúng ta tìm hiểu các ví dụ minh họa:

- Mỗi giá trị trong Rust đều có một _chủ sở hữu_.
- Tại một thời điểm chỉ có thể có một chủ sở hữu.
- Khi chủ sở hữu ra khỏi phạm vi, giá trị sẽ bị hủy.

### Phạm vi của biến

Giờ đây khi đã vượt qua phần cú pháp Rust cơ bản, chúng ta sẽ không đưa toàn bộ mã `fn main() {` vào các ví dụ nữa, vì vậy nếu muốn làm theo, hãy tự đặt các ví dụ sau vào bên trong một hàm `main`. Nhờ vậy, các ví dụ sẽ ngắn gọn hơn đôi chút, giúp chúng ta tập trung vào những chi tiết thực tế thay vì mã khuôn mẫu.

Để làm ví dụ đầu tiên về quyền sở hữu, chúng ta sẽ xem xét phạm vi của một số biến. _Phạm vi_ là khoảng trong chương trình mà một mục còn hợp lệ. Hãy xem biến sau:

```rust
let s = "hello";
```

Biến `s` tham chiếu đến một string literal, trong đó giá trị của chuỗi được ghi cứng trong văn bản chương trình. Biến này hợp lệ từ thời điểm được khai báo cho đến khi phạm vi hiện tại kết thúc. Ví dụ 4-1 cho thấy một chương trình có các chú thích đánh dấu nơi biến `s` còn hợp lệ.

<Listing number="4-1" caption="A variable and the scope in which it is valid">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-01/src/main.rs:here}}
```

</Listing>

Nói cách khác, ở đây có hai thời điểm quan trọng:

- Khi `s` _đi vào_ phạm vi, nó sẽ hợp lệ.
- Nó tiếp tục hợp lệ cho đến khi _ra khỏi_ phạm vi.

Ở điểm này, mối quan hệ giữa phạm vi và thời điểm biến còn hợp lệ cũng tương tự như trong các ngôn ngữ lập trình khác. Giờ đây, chúng ta sẽ xây dựng tiếp từ hiểu biết này bằng cách giới thiệu kiểu `String`.

### Kiểu `String`

Để minh họa các quy tắc về quyền sở hữu, chúng ta cần một kiểu dữ liệu phức tạp hơn những kiểu đã đề cập trong phần [“Kiểu dữ liệu”][data-types]<!-- ignore --> của Chương 3. Các kiểu đã học trước đó có kích thước xác định, có thể được lưu trên ngăn xếp và lấy khỏi ngăn xếp khi phạm vi của chúng kết thúc, đồng thời có thể được sao chép nhanh chóng, dễ dàng để tạo một bản thể độc lập mới nếu một phần khác của mã cần dùng cùng giá trị đó trong một phạm vi khác. Nhưng chúng ta muốn xem xét dữ liệu được lưu trên heap và tìm hiểu cách Rust biết khi nào cần dọn dẹp dữ liệu đó; kiểu `String` là một ví dụ tuyệt vời.

Chúng ta sẽ tập trung vào những phần của `String` liên quan đến quyền sở hữu. Những khía cạnh này cũng áp dụng cho các kiểu dữ liệu phức tạp khác, dù chúng được cung cấp bởi thư viện chuẩn hay do bạn tạo ra. Chúng ta sẽ thảo luận về những khía cạnh của `String` không liên quan đến quyền sở hữu trong [Chương 8][ch8]<!-- ignore -->.

Chúng ta đã tìm hiểu về string literal, trong đó giá trị chuỗi được ghi cứng vào chương trình. String literal rất tiện lợi, nhưng không phù hợp với mọi tình huống cần sử dụng văn bản. Một lý do là chúng bất biến. Một lý do khác là không phải giá trị chuỗi nào cũng có thể biết trước khi viết mã: Chẳng hạn, nếu muốn nhận dữ liệu người dùng nhập vào và lưu lại thì sao? Rust có kiểu `String` để dùng trong những tình huống này. Kiểu này quản lý dữ liệu được cấp phát trên heap, nên có thể lưu lượng văn bản mà chúng ta chưa biết tại thời điểm biên dịch. Bạn có thể tạo một `String` từ string literal bằng hàm `from`, như sau:

```rust
let s = String::from("hello");
```

Toán tử hai dấu hai chấm `::` cho phép chúng ta đặt hàm `from` cụ thể này trong namespace của kiểu `String`, thay vì dùng một tên nào đó như `string_from`. Chúng ta sẽ thảo luận thêm về cú pháp này trong phần [“Phương thức”][methods]<!--
ignore --> của Chương 5, và khi tìm hiểu cách định danh bằng namespace với module trong phần [“Các đường dẫn để tham chiếu đến một mục trong cây module”][paths-module-tree]<!-- ignore --> ở Chương 7.

Loại chuỗi này _có thể_ thay đổi được:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-01-can-mutate-string/src/main.rs:here}}
```

Vậy, khác biệt ở đây là gì? Vì sao `String` có thể thay đổi còn string literal thì không? Khác biệt nằm ở cách hai kiểu này xử lý bộ nhớ.

### Bộ nhớ và cấp phát

Với string literal, chúng ta biết nội dung tại thời điểm biên dịch, vì vậy văn bản được ghi cứng trực tiếp vào tệp thực thi cuối cùng. Đây là lý do string literal nhanh và hiệu quả. Nhưng những đặc tính này chỉ có được vì string literal bất biến. Đáng tiếc là chúng ta không thể đưa một khối bộ nhớ vào tệp nhị phân cho từng đoạn văn bản có kích thước chưa biết tại thời điểm biên dịch và có thể thay đổi trong khi chương trình chạy.

Với kiểu `String`, để hỗ trợ một đoạn văn bản có thể thay đổi và tăng kích thước, chúng ta cần cấp phát trên heap một lượng bộ nhớ chưa biết tại thời điểm biên dịch để chứa nội dung. Điều này có nghĩa là:

- Bộ nhớ phải được yêu cầu từ bộ cấp phát bộ nhớ tại runtime.
- Chúng ta cần có cách trả bộ nhớ này lại cho bộ cấp phát khi không còn cần
  `String` nữa.

Phần đầu tiên do chúng ta thực hiện: Khi gọi `String::from`, phần triển khai của nó
sẽ yêu cầu lượng bộ nhớ cần thiết. Điều này khá phổ biến trong các ngôn ngữ lập trình.

Tuy nhiên, phần thứ hai thì khác. Trong các ngôn ngữ có _bộ thu gom rác
(GC)_, GC theo dõi và dọn dẹp bộ nhớ không còn được sử dụng nữa, nên chúng ta
không cần bận tâm đến việc đó. Trong hầu hết các ngôn ngữ không có GC,
chúng ta có trách nhiệm xác định khi nào bộ nhớ không còn được sử dụng và gọi
mã để giải phóng bộ nhớ một cách tường minh, giống như cách chúng ta đã làm để
yêu cầu bộ nhớ. Thực hiện việc này chính xác vốn là một bài toán lập trình
khó. Nếu quên, chúng ta sẽ lãng phí bộ nhớ. Nếu làm quá sớm, chúng ta sẽ có
một biến không hợp lệ. Nếu làm hai lần, đó cũng là một lỗi. Chúng ta cần ghép
chính xác một `allocate` với chính xác một `free`.

Rust chọn một hướng khác: Bộ nhớ được tự động trả lại khi biến sở hữu nó ra
khỏi phạm vi. Đây là phiên bản ví dụ về phạm vi của chúng ta trong Liệt kê 4-1,
sử dụng `String` thay cho một chuỗi ký tự:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-02-string-scope/src/main.rs:here}}
```

Có một thời điểm tự nhiên để chúng ta trả lại cho bộ cấp phát phần bộ nhớ mà
`String` cần: khi `s` ra khỏi phạm vi. Khi một biến ra khỏi
phạm vi, Rust sẽ gọi một hàm đặc biệt cho chúng ta. Hàm này có tên là
`drop`, và đây là nơi tác giả của `String` có thể đặt
mã để trả lại bộ nhớ. Rust tự động gọi `drop` tại dấu ngoặc nhọn đóng.

> Lưu ý: Trong C++, cách giải phóng tài nguyên khi kết thúc vòng đời của một
> đối tượng này đôi khi được gọi là _Khởi tạo bằng cách thu nhận tài nguyên (RAII)_.
> Hàm `drop` trong Rust sẽ quen thuộc với bạn nếu bạn từng sử dụng các
> mẫu RAII.

Mẫu này ảnh hưởng sâu sắc đến cách viết mã Rust. Có thể hiện tại nó có vẻ
đơn giản, nhưng trong những tình huống phức tạp hơn, hành vi của mã có thể
không như mong đợi khi chúng ta muốn nhiều biến cùng sử dụng dữ liệu đã cấp
phát trên heap. Hãy cùng tìm hiểu một vài tình huống như vậy.

<!-- Old headings. Do not remove or links may break. -->

<a id="ways-variables-and-data-interact-move"></a>

#### Biến và dữ liệu tương tác với Move

Trong Rust, nhiều biến có thể tương tác với cùng một dữ liệu theo những cách
khác nhau. Liệt kê 4-2 cho thấy một ví dụ sử dụng số nguyên.

<Listing number="4-2" caption="Assigning the integer value of variable `x` to `y`">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-02/src/main.rs:here}}
```

</Listing>

Có lẽ chúng ta có thể đoán được đoạn mã này đang làm gì: “Gán giá trị `5` cho `x`; sau đó sao chép
giá trị trong `x` và gán cho `y`.” Giờ đây chúng ta có hai biến, `x`
và `y`, cả hai đều bằng `5`. Quả thực, đó là điều đang xảy ra, vì số nguyên
là các giá trị đơn giản có kích thước cố định đã biết, và hai giá trị `5` này được đẩy
lên stack.

Bây giờ, hãy xem phiên bản `String`:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-03-string-move/src/main.rs:here}}
```

Đoạn mã này trông rất giống, nên chúng ta có thể cho rằng nó hoạt động theo
cách tương tự: tức là dòng thứ hai sẽ sao chép giá trị trong `s1` và gán
cho `s2`. Nhưng thực tế không hẳn như vậy.

Hãy xem Hình 4-1 để biết điều gì đang diễn ra bên trong với `String`. Một `String`
gồm ba phần, được thể hiện ở bên trái: một con trỏ trỏ đến vùng nhớ lưu nội
dung của chuỗi, một độ dài và một sức chứa. Nhóm dữ liệu này được lưu trên
stack. Bên phải là vùng nhớ trên heap lưu nội dung.

<img alt="Two tables: the first table contains the representation of s1 on the
stack, consisting of its length (5), capacity (5), and a pointer to the first
value in the second table. The second table contains the representation of the
string data on the heap, byte by byte." src="img/trpl04-01.svg" class="center"
style="width: 50%;" />

<span class="caption">Hình 4-1: Biểu diễn trong bộ nhớ của một `String`
chứa giá trị `"hello"` được gán cho `s1`</span>

Độ dài cho biết nội dung của `String` hiện đang sử dụng bao nhiêu byte bộ nhớ.
Sức chứa là tổng số byte bộ nhớ mà `String` đã nhận từ bộ cấp phát. Sự khác biệt giữa
độ dài và sức chứa rất quan trọng, nhưng không liên quan đến ngữ cảnh này,
nên hiện tại chúng ta có thể bỏ qua sức chứa.

Khi gán `s1` cho `s2`, dữ liệu `String` được sao chép, nghĩa là chúng ta sao chép
con trỏ, độ dài và sức chứa nằm trên stack. Chúng ta không sao chép dữ liệu
trên heap mà con trỏ trỏ đến. Nói cách khác, cách biểu diễn dữ liệu trong bộ
nhớ trông như Hình 4-2.

<img alt="Three tables: tables s1 and s2 representing those strings on the
stack, respectively, and both pointing to the same string data on the heap."
src="img/trpl04-02.svg" class="center" style="width: 50%;" />

<span class="caption">Hình 4-2: Biểu diễn trong bộ nhớ của biến
`s2`, biến này có bản sao của con trỏ, độ dài và sức chứa của `s1`</span>

Cách biểu diễn này _không_ giống Hình 4-3, là hình minh họa bộ nhớ sẽ trông
như thế nào nếu Rust cũng sao chép dữ liệu trên heap. Nếu Rust làm vậy, thao
tác `s2 = s1` có thể rất tốn kém về hiệu năng runtime nếu dữ liệu trên heap lớn.

<img alt="Four tables: two tables representing the stack data for s1 and s2,
and each points to its own copy of string data on the heap."
src="img/trpl04-03.svg" class="center" style="width: 50%;" />

<span class="caption">Hình 4-3: Một khả năng khác về những gì `s2 = s1` có thể
làm nếu Rust cũng sao chép dữ liệu trên heap</span>

Trước đó, chúng ta đã nói rằng khi một biến ra khỏi phạm vi, Rust sẽ tự động
gọi hàm `drop` và dọn dẹp bộ nhớ heap của biến đó. Nhưng Hình 4-2 cho thấy
cả hai con trỏ dữ liệu đều trỏ đến cùng một vị trí. Đây là một vấn đề: Khi
`s2` và `s1` ra khỏi phạm vi, cả hai đều sẽ cố giải phóng cùng một
vùng nhớ. Lỗi này được gọi là _giải phóng kép_ (double free) và là một trong
những lỗi an toàn bộ nhớ mà chúng ta đã đề cập trước đó. Giải phóng bộ nhớ hai
lần có thể dẫn đến hỏng bộ nhớ, từ đó có khả năng gây ra lỗ hổng bảo mật.

Để đảm bảo an toàn bộ nhớ, sau dòng `let s2 = s1;`, Rust xem `s1` là
không còn hợp lệ. Vì vậy, Rust không cần giải phóng gì khi `s1` ra
khỏi phạm vi. Hãy xem điều gì xảy ra nếu bạn thử sử dụng `s1` sau khi tạo `s2`;
đoạn mã sẽ không hoạt động:

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-04-cant-use-after-move/src/main.rs:here}}
```

Bạn sẽ nhận được lỗi như sau vì Rust ngăn bạn sử dụng tham chiếu đã bị vô hiệu hóa:

```console
{{#include ../listings/ch04-understanding-ownership/no-listing-04-cant-use-after-move/output.txt}}
```

Nếu từng nghe đến các thuật ngữ _shallow copy_ và _deep copy_ khi làm việc với
những ngôn ngữ khác, có lẽ ý tưởng sao chép con trỏ, độ dài và sức chứa mà
không sao chép dữ liệu nghe giống như shallow copy. Nhưng vì Rust cũng vô hiệu
hóa biến đầu tiên, thao tác này không được gọi là shallow copy mà được gọi là
_move_. Trong ví dụ này, chúng ta sẽ nói rằng `s1` đã được _chuyển quyền sở hữu_
sang `s2`. Vậy điều thực sự xảy ra được thể hiện trong Hình 4-4.

<img alt="Three tables: tables s1 and s2 representing those strings on the
stack, respectively, and both pointing to the same string data on the heap.
Table s1 is grayed out because s1 is no longer valid; only s2 can be used to
access the heap data." src="img/trpl04-04.svg" class="center" style="width:
50%;" />

<span class="caption">Hình 4-4: Biểu diễn trong bộ nhớ sau khi `s1` đã
bị vô hiệu hóa</span>

Vấn đề đã được giải quyết! Chỉ có `s2` còn hợp lệ, nên khi biến này ra khỏi phạm vi,
chỉ nó giải phóng bộ nhớ, vậy là xong.

Ngoài ra, điều này còn ngụ ý một lựa chọn thiết kế: Rust sẽ không bao giờ
tự động tạo các bản sao “deep” của dữ liệu. Do đó, có thể xem mọi thao tác
sao chép _tự động_ là không tốn kém về hiệu năng runtime.

#### Phạm vi và phép gán

Điều ngược lại cũng đúng với mối quan hệ giữa phạm vi, quyền sở hữu và việc
giải phóng bộ nhớ thông qua hàm `drop`. Khi gán một giá trị hoàn toàn
mới cho một biến hiện có, Rust sẽ gọi `drop` và giải phóng ngay bộ nhớ của
giá trị ban đầu. Ví dụ, hãy xem đoạn mã sau:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-04b-replacement-drop/src/main.rs:here}}
```

Ban đầu, chúng ta khai báo biến `s` và gán cho nó một `String` có giá trị
`"hello"`. Sau đó, chúng ta lập tức tạo một `String` mới có giá trị `"ahoy"`
và gán nó cho `s`. Lúc này, không còn gì tham chiếu đến giá trị ban đầu
trên heap. Hình 4-5 minh họa dữ liệu trên stack và heap lúc này:

<img alt="One table representing the string value on the stack, pointing to
the second piece of string data (ahoy) on the heap, with the original string
data (hello) grayed out because it cannot be accessed anymore."
src="img/trpl04-05.svg" class="center" style="width: 50%;" />

<span class="caption">Hình 4-5: Biểu diễn trong bộ nhớ sau khi giá trị ban đầu
đã được thay thế hoàn toàn</span>

Vì vậy, chuỗi ban đầu lập tức ra khỏi phạm vi. Rust sẽ chạy hàm `drop`
trên chuỗi đó và bộ nhớ của nó sẽ được giải phóng ngay. Khi in giá trị ở cuối,
kết quả sẽ là `"ahoy, world!"`.

<!-- Old headings. Do not remove or links may break. -->

<a id="ways-variables-and-data-interact-clone"></a>

#### Biến và dữ liệu tương tác với Clone

Nếu muốn sao chép sâu dữ liệu trên heap của `String`, chứ không chỉ dữ liệu trên
stack, chúng ta có thể dùng một phương thức phổ biến có tên là `clone`. Chúng ta sẽ
thảo luận về cú pháp phương thức trong Chương 5, nhưng vì phương thức là một
tính năng phổ biến trong nhiều ngôn ngữ lập trình, có lẽ bạn đã từng thấy chúng.

Đây là ví dụ về phương thức `clone` đang hoạt động:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-05-clone/src/main.rs:here}}
```

Cách này hoạt động tốt và tạo ra một cách tường minh hành vi được thể hiện
trong Hình 4-3, trong đó dữ liệu trên heap _được_ sao chép.

Khi thấy lệnh gọi `clone`, bạn biết rằng một đoạn mã bất kỳ đang được
thực thi, và đoạn mã đó có thể tốn kém. Đây là dấu hiệu trực quan cho thấy có
điều gì đó khác đang diễn ra.

#### Dữ liệu chỉ nằm trên stack: Copy

Còn một điểm chúng ta chưa đề cập. Đoạn mã sau sử dụng số nguyên—một phần của
đoạn mã này đã được trình bày trong Liệt kê 4-2—vẫn hoạt động và hợp lệ:

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/no-listing-06-copy/src/main.rs:here}}
```

Nhưng đoạn mã này có vẻ mâu thuẫn với điều chúng ta vừa tìm hiểu: Chúng ta
không gọi `clone`, nhưng `x` vẫn hợp lệ và không bị chuyển quyền sở hữu sang `y`.

Lý do là các kiểu như số nguyên có kích thước đã biết tại thời điểm biên dịch được lưu hoàn toàn trên stack, vì vậy việc tạo bản sao của các giá trị thực tế diễn ra nhanh chóng. Điều đó có nghĩa là không có lý do gì để ngăn `x` vẫn hợp lệ sau khi chúng ta tạo biến `y`. Nói cách khác, ở đây không có sự khác biệt giữa sao chép sâu và sao chép nông, nên gọi `clone` cũng không tạo ra khác biệt nào so với cách sao chép nông thông thường, và chúng ta có thể bỏ qua lời gọi đó.

Rust có một trait đặc biệt tên là `Copy` mà chúng ta có thể áp dụng cho các kiểu được lưu trên stack, như số nguyên (chúng ta sẽ tìm hiểu thêm về trait trong [Chương 10][traits]<!-- ignore -->). Nếu một kiểu triển khai trait `Copy`, các biến sử dụng kiểu đó sẽ không bị move mà được sao chép một cách đơn giản, nên vẫn hợp lệ sau khi được gán cho một biến khác.

Rust sẽ không cho phép chúng ta áp dụng `Copy` cho một kiểu nếu kiểu đó hoặc bất kỳ thành phần nào của nó đã triển khai trait `Drop`. Nếu kiểu đó cần thực hiện điều gì đó đặc biệt khi giá trị ra khỏi phạm vi và chúng ta thêm chú thích `Copy` cho kiểu đó, chúng ta sẽ gặp lỗi tại thời điểm biên dịch. Để tìm hiểu cách thêm chú thích `Copy` cho kiểu của bạn nhằm triển khai trait này, hãy xem mục [“Các trait có thể tự động triển khai”][derivable-traits]<!-- ignore --> trong Phụ lục C.

Vậy những kiểu nào triển khai trait `Copy`? Bạn có thể xem tài liệu của kiểu tương ứng để chắc chắn, nhưng theo nguyên tắc chung, mọi nhóm giá trị scalar đơn giản đều có thể triển khai `Copy`, còn những kiểu cần cấp phát bộ nhớ hoặc thuộc một dạng tài nguyên nào đó thì không thể triển khai `Copy`. Sau đây là một số kiểu triển khai `Copy`:

- Tất cả các kiểu số nguyên, chẳng hạn như `u32`.
- Kiểu Boolean, `bool`, với các giá trị `true` và `false`.
- Tất cả các kiểu số dấu phẩy động, chẳng hạn như `f64`.
- Kiểu ký tự, `char`.
- Tuple, nếu chúng chỉ chứa các kiểu cũng triển khai `Copy`. Ví dụ,
  `(i32, i32)` triển khai `Copy`, nhưng `(i32, String)` thì không.

### Quyền sở hữu và hàm

Cách truyền một giá trị cho hàm tương tự như cách gán một giá trị cho biến. Truyền một biến cho hàm sẽ thực hiện move hoặc sao chép, giống như khi gán. Ví dụ trong Liệt kê 4-3 có một số chú thích cho biết phạm vi của các biến bắt đầu và kết thúc ở đâu.

<Listing number="4-3" file-name="src/main.rs" caption="Functions with ownership and scope annotated">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-03/src/main.rs}}
```

</Listing>

Nếu chúng ta cố sử dụng `s` sau khi gọi `takes_ownership`, Rust sẽ báo lỗi tại thời điểm biên dịch. Các kiểm tra tĩnh này giúp bảo vệ chúng ta khỏi sai sót. Hãy thử thêm mã vào `main` để sử dụng `s` và `x`, từ đó xem bạn có thể sử dụng chúng ở đâu và quy tắc quyền sở hữu ngăn bạn sử dụng chúng ở đâu.

### Giá trị trả về và phạm vi

Việc trả về giá trị cũng có thể chuyển quyền sở hữu. Liệt kê 4-4 cho thấy ví dụ về một hàm trả về một giá trị, với các chú thích tương tự như trong Liệt kê 4-3.

<Listing number="4-4" file-name="src/main.rs" caption="Transferring ownership of return values">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-04/src/main.rs}}
```

</Listing>

Quyền sở hữu của một biến luôn tuân theo cùng một quy tắc: Gán giá trị cho một biến khác sẽ chuyển quyền sở hữu của giá trị đó. Khi một biến chứa dữ liệu trên heap ra khỏi phạm vi, giá trị sẽ được `drop` dọn dẹp, trừ khi quyền sở hữu dữ liệu đã được chuyển sang một biến khác.

Cách này hoạt động, nhưng việc nhận quyền sở hữu rồi trả lại quyền sở hữu trong mọi hàm khá rườm rà. Nếu muốn hàm sử dụng một giá trị nhưng không nhận quyền sở hữu thì sao? Thật phiền khi mọi thứ chúng ta truyền vào cũng phải được truyền trả lại nếu muốn tiếp tục sử dụng, ngoài mọi dữ liệu từ phần thân hàm mà chúng ta có thể muốn trả về.

Rust cho phép chúng ta trả về nhiều giá trị bằng cách dùng tuple, như trong Liệt kê 4-5.

<Listing number="4-5" file-name="src/main.rs" caption="Returning ownership of parameters">

```rust
{{#rustdoc_include ../listings/ch04-understanding-ownership/listing-04-05/src/main.rs}}
```

</Listing>

Nhưng cách này quá rườm rà và tốn nhiều công sức cho một khái niệm đáng ra phải phổ biến. May mắn là Rust có một tính năng cho phép sử dụng giá trị mà không chuyển quyền sở hữu: tham chiếu.

[data-types]: ch03-02-data-types.html#data-types
[ch8]: ch08-02-strings.html
[traits]: ch10-02-traits.html
[derivable-traits]: appendix-03-derivable-traits.html
[methods]: ch05-03-method-syntax.html#methods
[paths-module-tree]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html