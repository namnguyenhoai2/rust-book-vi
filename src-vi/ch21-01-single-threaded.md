## Xây dựng máy chủ web đơn luồng

Trước tiên, chúng ta sẽ làm cho một máy chủ web đơn luồng hoạt động. Trước khi bắt đầu,
hãy cùng xem tổng quan nhanh về các giao thức liên quan đến việc xây dựng máy chủ web.
Chi tiết về các giao thức này nằm ngoài phạm vi của cuốn sách, nhưng phần tổng quan ngắn
gọn sẽ cung cấp cho bạn những thông tin cần thiết.

Hai giao thức chính liên quan đến máy chủ web là _Hypertext Transfer
Protocol_ _(HTTP)_ và _Transmission Control Protocol_ _(TCP)_. Cả hai giao thức đều
là giao thức _request-response_, nghĩa là một _client_ khởi tạo các request và một
_server_ lắng nghe các request rồi gửi phản hồi cho client. Nội dung của các request
và phản hồi đó được xác định bởi các giao thức.

TCP là giao thức cấp thấp hơn, mô tả chi tiết cách thông tin được truyền từ máy chủ này
sang máy chủ khác nhưng không quy định thông tin đó là gì. HTTP được xây dựng trên TCP
bằng cách xác định nội dung của các request và phản hồi. Về mặt kỹ thuật, có thể dùng
HTTP với các giao thức khác, nhưng trong phần lớn trường hợp, HTTP gửi dữ liệu qua TCP.
Chúng ta sẽ làm việc với các byte thô của các request và phản hồi TCP và HTTP.

### Lắng nghe kết nối TCP

Máy chủ web của chúng ta cần lắng nghe một kết nối TCP, vì vậy đây là phần đầu tiên
chúng ta sẽ thực hiện. Thư viện chuẩn cung cấp một module `std::net` cho phép chúng ta làm
điều này. Hãy tạo một project mới theo cách thông thường:

```console
$ cargo new hello
     Created binary (application) `hello` project
$ cd hello
```

Giờ hãy nhập mã trong Listing 21-1 vào _src/main.rs_ để bắt đầu. Mã này sẽ
lắng nghe các TCP stream đến tại địa chỉ cục bộ `127.0.0.1:7878`. Khi nhận được một
stream đến, chương trình sẽ in ra `Connection established!`.

<Listing number="21-1" file-name="src/main.rs" caption="Listening for incoming streams and printing a message when we receive a stream">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-01/src/main.rs}}
```

</Listing>

Dùng `TcpListener`, chúng ta có thể lắng nghe các kết nối TCP tại địa chỉ
`127.0.0.1:7878`. Trong địa chỉ này, phần trước dấu hai chấm là địa chỉ IP
đại diện cho máy tính của bạn (địa chỉ này giống nhau trên mọi máy tính và không
đại diện riêng cho máy tính của các tác giả), còn `7878` là cổng. Chúng ta
chọn cổng này vì hai lý do: HTTP thường không được chấp nhận trên cổng này, nên máy
chủ của chúng ta ít có khả năng xung đột với bất kỳ máy chủ web nào khác đang chạy
trên máy của bạn; và 7878 là từ _rust_ khi gõ trên bàn phím điện thoại.

Trong trường hợp này, hàm `bind` hoạt động giống như hàm `new` ở chỗ nó
trả về một instance `TcpListener` mới. Hàm này có tên là `bind`
vì trong mạng máy tính, việc kết nối đến một cổng để lắng nghe được gọi là “binding
to a port”.

Hàm `bind` trả về một `Result<T, E>`, cho biết thao tác binding có thể thất bại,
chẳng hạn nếu chúng ta chạy hai instance của chương trình và có hai chương trình cùng
lắng nghe trên một cổng. Vì đang viết một máy chủ cơ bản chỉ nhằm mục đích học tập,
chúng ta sẽ không lo xử lý những lỗi này; thay vào đó, chúng ta dùng `unwrap` để
dừng chương trình nếu xảy ra lỗi.

Phương thức `incoming` trên `TcpListener` trả về một iterator cung cấp cho chúng ta
một chuỗi các stream (cụ thể hơn là các stream có kiểu `TcpStream`). Một
_stream_ biểu diễn một kết nối đang mở giữa client và máy chủ. _Connection_ là tên gọi
cho toàn bộ quá trình request và phản hồi, trong đó client kết nối với máy chủ, máy
chủ tạo phản hồi rồi đóng kết nối. Vì vậy, chúng ta sẽ đọc từ `TcpStream` để xem
client đã gửi gì, sau đó ghi phản hồi vào stream để gửi dữ liệu lại cho client. Nhìn
chung, vòng lặp `for` này sẽ lần lượt xử lý từng kết nối và tạo ra một chuỗi
stream để chúng ta xử lý.

Hiện tại, việc xử lý stream chỉ gồm gọi `unwrap` để kết thúc chương trình nếu
stream có lỗi; nếu không có lỗi, chương trình sẽ in một thông báo. Chúng ta sẽ bổ sung
chức năng cho trường hợp thành công trong listing tiếp theo. Lý do phương thức
`incoming` có thể trả về lỗi khi client kết nối đến máy chủ là vì chúng ta thực ra
không lặp qua các kết nối. Thay vào đó, chúng ta lặp qua các _lần thử kết nối_. Kết
nối có thể không thành công vì nhiều lý do, trong đó có nhiều lý do phụ thuộc vào hệ
điều hành. Ví dụ, nhiều hệ điều hành giới hạn số lượng kết nối đang mở đồng thời mà
chúng có thể hỗ trợ; các lần thử kết nối mới vượt quá giới hạn đó sẽ gây ra lỗi cho
đến khi một số kết nối đang mở được đóng lại.

Hãy thử chạy đoạn mã này! Gọi `cargo run` trong terminal rồi mở
_127.0.0.1:7878_ trong trình duyệt web. Trình duyệt sẽ hiển thị thông báo lỗi
như “Connection reset” vì máy chủ hiện chưa gửi lại dữ liệu nào. Nhưng khi nhìn vào
terminal, bạn sẽ thấy một số thông báo được in ra khi trình duyệt kết nối với máy chủ!

```text
     Running `target/debug/hello`
Connection established!
Connection established!
Connection established!
```

Đôi khi bạn sẽ thấy nhiều thông báo được in ra cho một request của trình duyệt; có thể
là do trình duyệt đang gửi request cho trang cũng như request cho các tài nguyên khác,
chẳng hạn biểu tượng _favicon.ico_ xuất hiện trên tab trình duyệt.

Cũng có thể trình duyệt đang thử kết nối với máy chủ nhiều lần vì máy chủ không gửi
lại dữ liệu nào. Khi `stream` ra khỏi phạm vi và bị loại bỏ ở cuối vòng lặp, kết nối
sẽ đóng lại như một phần của phần cài đặt `drop`. Đôi khi trình duyệt xử lý các
kết nối bị đóng bằng cách thử lại, vì vấn đề có thể chỉ là tạm thời.

Đôi khi trình duyệt cũng mở nhiều kết nối đến máy chủ mà không gửi request nào, để nếu
sau đó chúng *có* gửi request thì các request đó có thể được xử lý nhanh hơn. Khi điều
này xảy ra, máy chủ của chúng ta sẽ thấy từng kết nối, bất kể có request nào được gửi
qua kết nối đó hay không. Chẳng hạn, nhiều phiên bản trình duyệt dựa trên Chrome làm
điều này; bạn có thể tắt tính năng tối ưu hóa đó bằng cách dùng chế độ duyệt web riêng
tư hoặc dùng trình duyệt khác.

Điều quan trọng là chúng ta đã lấy được handle đến một kết nối TCP!

Hãy nhớ dừng chương trình bằng cách nhấn <kbd>ctrl</kbd>-<kbd>C</kbd> khi
chạy xong một phiên bản mã cụ thể. Sau đó, khởi động lại chương trình bằng cách gọi
lệnh `cargo run` sau mỗi lần thay đổi mã để đảm bảo bạn đang chạy phiên bản mã mới
nhất.

### Đọc request

Hãy triển khai chức năng đọc request từ trình duyệt! Để tách biệt việc thiết lập kết
nối ban đầu với việc thực hiện một hành động nào đó trên kết nối, chúng ta sẽ tạo một
hàm mới để xử lý các kết nối. Trong hàm `handle_connection` mới này, chúng ta sẽ đọc dữ
liệu từ TCP stream rồi in ra để có thể xem dữ liệu trình duyệt gửi đến. Hãy sửa mã để
trông như Listing 21-2.

<Listing number="21-2" file-name="src/main.rs" caption="Reading from the `TcpStream` and printing the data">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-02/src/main.rs}}
```

</Listing>

Chúng ta đưa `std::io::BufReader` và `std::io::prelude` vào phạm vi để truy cập
các trait và kiểu cho phép đọc từ cũng như ghi vào stream. Trong vòng lặp `for`
ở hàm `main`, thay vì in thông báo cho biết chúng ta đã tạo kết nối, giờ
đây chúng ta gọi hàm `handle_connection` mới và truyền `stream` cho hàm đó.

Trong hàm `handle_connection`, chúng ta tạo một instance `BufReader` mới, bao bọc một
tham chiếu đến `stream`. `BufReader` bổ sung buffering bằng cách quản lý
các lần gọi đến những phương thức của trait `std::io::Read` thay cho chúng ta.

Chúng ta tạo một biến có tên `http_request` để thu thập các dòng trong request mà
trình duyệt gửi đến máy chủ. Chúng ta cho biết muốn thu thập các dòng này vào một
vector bằng cách thêm chú thích kiểu `Vec<_>`.

`BufReader` triển khai trait `std::io::BufRead`, trait này cung cấp phương thức `lines`.
Phương thức `lines` trả về một iterator gồm các `Result<String,
std::io::Error>` bằng cách tách stream dữ liệu mỗi khi gặp byte newline. Để lấy từng
`String`, chúng ta `map` và `unwrap` từng `Result`. `Result`
có thể là lỗi nếu dữ liệu không phải UTF-8 hợp lệ hoặc nếu xảy ra vấn đề khi đọc từ
stream. Một lần nữa, chương trình dùng trong thực tế nên xử lý các lỗi này một cách
nhẹ nhàng hơn, nhưng để đơn giản, chúng ta chọn dừng chương trình khi có lỗi.

Trình duyệt báo hiệu kết thúc một HTTP request bằng cách gửi liên tiếp hai ký tự
newline, vì vậy để lấy một request từ stream, chúng ta lấy các dòng cho đến khi gặp
một dòng là chuỗi rỗng. Sau khi thu thập các dòng vào vector, chúng ta in chúng ra bằng
định dạng debug dễ đọc để có thể xem các chỉ thị mà trình duyệt web gửi đến máy chủ.

Hãy thử đoạn mã này! Khởi động chương trình rồi gửi request bằng trình duyệt web một
lần nữa. Lưu ý rằng trình duyệt vẫn sẽ hiển thị trang lỗi, nhưng kết quả của chương
trình trong terminal giờ đây sẽ tương tự như sau:

<!-- manual-regeneration
cd listings/ch21-web-server/listing-21-02
cargo run
make a request to 127.0.0.1:7878
Can't automate because the output depends on making requests
-->

```console
$ cargo run
   Compiling hello v0.1.0 (file:///projects/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s
     Running `target/debug/hello`
Request: [
    "GET / HTTP/1.1",
    "Host: 127.0.0.1:7878",
    "User-Agent: Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:99.0) Gecko/20100101 Firefox/99.0",
    "Accept: text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8",
    "Accept-Language: en-US,en;q=0.5",
    "Accept-Encoding: gzip, deflate, br",
    "DNT: 1",
    "Connection: keep-alive",
    "Upgrade-Insecure-Requests: 1",
    "Sec-Fetch-Dest: document",
    "Sec-Fetch-Mode: navigate",
    "Sec-Fetch-Site: none",
    "Sec-Fetch-User: ?1",
    "Cache-Control: max-age=0",
]
```

Tùy vào trình duyệt, kết quả bạn nhận được có thể hơi khác. Giờ đây khi in dữ liệu
request, chúng ta có thể thấy lý do vì sao một request của trình duyệt tạo ra nhiều
kết nối bằng cách xem đường dẫn sau `GET` ở dòng đầu tiên của request. Nếu
các kết nối lặp lại đều yêu cầu _/_, chúng ta biết trình duyệt đang cố tải _/_ nhiều
lần vì không nhận được phản hồi từ chương trình.

Hãy phân tích dữ liệu request này để hiểu trình duyệt đang yêu cầu chương trình của
chúng ta điều gì.

<!-- Old headings. Do not remove or links may break. -->

<a id="a-closer-look-at-an-http-request"></a>
<a id="looking-closer-at-an-http-request"></a>

### Tìm hiểu kỹ hơn về một HTTP request

HTTP là một giao thức dựa trên văn bản và một request có định dạng như sau:

```text
Method Request-URI HTTP-Version CRLF
headers CRLF
message-body
```

Dòng đầu tiên là _request line_, chứa thông tin về yêu cầu của client. Phần đầu tiên của request line cho biết method được sử dụng, chẳng hạn như `GET` hoặc `POST`, mô tả cách client gửi request này. Client của chúng ta đã sử dụng request `GET`, nghĩa là client đang yêu cầu thông tin.

Phần tiếp theo của request line là _/_, cho biết _uniform resource identifier_ _(URI)_ mà client yêu cầu: URI gần giống, nhưng không hoàn toàn giống với _uniform resource locator_ _(URL)_. Sự khác biệt giữa URI và URL không quan trọng trong phạm vi chương này, nhưng đặc tả HTTP dùng thuật ngữ _URI_, vì vậy ở đây ta có thể hiểu _URL_ thay cho _URI_.

Phần cuối cùng là phiên bản HTTP mà client sử dụng, sau đó request line kết thúc bằng chuỗi CRLF. (_CRLF_ là viết tắt của _carriage return_ và _line feed_, những thuật ngữ có từ thời máy đánh chữ!) Chuỗi CRLF cũng có thể được viết là `\r\n`, trong đó `\r` là carriage return và `\n` là line feed. _Chuỗi CRLF_ phân tách request line với phần dữ liệu còn lại của request. Lưu ý rằng khi CRLF được in ra, ta thấy dòng mới bắt đầu thay vì `\r\n`.

Quan sát dữ liệu request line nhận được khi chạy chương trình đến thời điểm này, ta thấy `GET` là method, _/_ là URI của request và `HTTP/1.1` là phiên bản.

Sau request line, các dòng còn lại, bắt đầu từ `Host:`, là header. Các request `GET` không có body.

Hãy thử gửi request từ một trình duyệt khác hoặc yêu cầu một địa chỉ khác, chẳng hạn _127.0.0.1:7878/test_, để xem dữ liệu request thay đổi như thế nào.

Giờ ta đã biết trình duyệt đang yêu cầu gì, hãy gửi lại một số dữ liệu!

### Viết response

Chúng ta sẽ triển khai việc gửi dữ liệu để phản hồi request của client.
Response có định dạng như sau:

```text
HTTP-Version Status-Code Reason-Phrase CRLF
headers CRLF
message-body
```

Dòng đầu tiên là _status line_, chứa phiên bản HTTP được dùng trong response, một mã trạng thái dạng số tóm tắt kết quả của request và một cụm từ mô tả cung cấp phần giải thích bằng văn bản cho mã trạng thái. Sau chuỗi CRLF là các header, một chuỗi CRLF khác và body của response.

Sau đây là ví dụ về response sử dụng HTTP phiên bản 1.1, có mã trạng thái 200 và cụm từ mô tả OK, không có header và không có body:

```text
HTTP/1.1 200 OK\r\n\r\n
```

Mã trạng thái 200 là response thành công tiêu chuẩn. Phần văn bản này là một response HTTP thành công rất ngắn. Hãy ghi nội dung này vào stream để làm response cho một request thành công! Trong hàm `handle_connection`, hãy xóa `println!` đang in dữ liệu request và thay bằng đoạn mã trong Listing 21-3.

<Listing number="21-3" file-name="src/main.rs" caption="Writing a tiny successful HTTP response to the stream">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-03/src/main.rs:here}}
```

</Listing>

Dòng mới đầu tiên định nghĩa biến `response` chứa dữ liệu của thông báo thành công. Tiếp theo, ta gọi `as_bytes` trên `response` để chuyển dữ liệu chuỗi thành byte. Phương thức `write_all` trên `stream` nhận một `&[u8]` và gửi trực tiếp các byte đó qua kết nối. Vì thao tác `write_all` có thể thất bại, như trước đây, ta dùng `unwrap` cho mọi kết quả lỗi. Một lần nữa, trong ứng dụng thực tế, bạn sẽ bổ sung xử lý lỗi ở đây.

Sau khi thực hiện những thay đổi này, hãy chạy mã và gửi một request. Chúng ta không còn in dữ liệu ra terminal nữa, vì vậy sẽ không thấy đầu ra nào ngoài đầu ra từ Cargo. Khi mở _127.0.0.1:7878_ trong trình duyệt web, bạn sẽ thấy một trang trống thay vì lỗi. Bạn vừa tự viết mã để nhận một HTTP request và gửi response!

### Trả về HTML thực tế

Hãy triển khai chức năng trả về nội dung thay vì chỉ một trang trống. Tạo tệp mới _hello.html_ trong thư mục gốc của dự án, không phải trong thư mục _src_. Bạn có thể nhập bất kỳ HTML nào mình muốn; Listing 21-4 đưa ra một ví dụ.

<Listing number="21-4" file-name="hello.html" caption="A sample HTML file to return in a response">

```html
{{#include ../listings/ch21-web-server/listing-21-05/hello.html}}
```

</Listing>

Đây là một tài liệu HTML5 tối giản, có tiêu đề và một ít văn bản. Để trả về nội dung này từ server khi nhận được request, ta sẽ chỉnh sửa `handle_connection` như trong Listing 21-5 để đọc tệp HTML, thêm nội dung vào response dưới dạng body rồi gửi đi.

<Listing number="21-5" file-name="src/main.rs" caption="Sending the contents of *hello.html* as the body of the response">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-05/src/main.rs:here}}
```

</Listing>

Ta đã thêm `fs` vào câu lệnh `use` để đưa module filesystem của thư viện chuẩn vào phạm vi sử dụng. Đoạn mã đọc nội dung tệp vào một chuỗi hẳn trông quen thuộc; ta đã dùng đoạn mã này khi đọc nội dung tệp cho dự án I/O trong Listing 12-4.

Tiếp theo, ta dùng `format!` để thêm nội dung tệp làm body của response thành công. Để đảm bảo response HTTP hợp lệ, ta thêm header `Content-Length`, đặt giá trị bằng kích thước body của response—trong trường hợp này là kích thước của `hello.html`.

Chạy mã này bằng `cargo run` rồi mở _127.0.0.1:7878_ trong trình duyệt; bạn sẽ thấy HTML được hiển thị!

Hiện tại, chúng ta đang bỏ qua dữ liệu request trong `http_request` và luôn gửi lại nội dung của tệp HTML. Điều đó có nghĩa là nếu bạn thử yêu cầu _127.0.0.1:7878/something-else_ trong trình duyệt, bạn vẫn sẽ nhận được cùng response HTML này. Hiện giờ, server của chúng ta còn rất hạn chế và không hoạt động như hầu hết web server. Ta muốn tùy chỉnh response tùy theo request và chỉ gửi lại tệp HTML khi nhận được request đúng định dạng cho _/_.

### Xác thực request và phản hồi có chọn lọc

Hiện tại, web server sẽ trả về nội dung trong tệp HTML bất kể client yêu cầu gì. Hãy bổ sung chức năng kiểm tra xem trình duyệt có yêu cầu _/_ hay không trước khi trả về tệp HTML, và trả về lỗi nếu trình duyệt yêu cầu nội dung khác. Để làm vậy, ta cần chỉnh sửa `handle_connection` như trong Listing 21-6. Đoạn mã mới này kiểm tra nội dung của request nhận được so với định dạng ta biết là request cho _/_ và thêm các khối `if` cùng `else` để xử lý các request khác nhau.

<Listing number="21-6" file-name="src/main.rs" caption="Handling requests to */* differently from other requests">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-06/src/main.rs:here}}
```

</Listing>

Ta chỉ xem dòng đầu tiên của HTTP request, vì vậy thay vì đọc toàn bộ request vào một vector, ta gọi `next` để lấy phần tử đầu tiên từ iterator. `unwrap` đầu tiên xử lý trường hợp `Option` và dừng chương trình nếu iterator không có phần tử nào. `unwrap` thứ hai xử lý trường hợp `Result` và có tác dụng tương tự như `unwrap` trong `map` đã thêm ở Listing 21-2.

Tiếp theo, ta kiểm tra `request_line` để xem nó có bằng request line của một GET request đến đường dẫn _/_ hay không. Nếu có, khối `if` sẽ trả về nội dung tệp HTML.

Nếu `request_line` _không_ bằng GET request đến đường dẫn _/_, điều đó có nghĩa là ta đã nhận được một request khác. Lát nữa, ta sẽ thêm mã vào khối `else` để phản hồi tất cả các request khác.

Bây giờ hãy chạy mã này và yêu cầu _127.0.0.1:7878_; bạn sẽ nhận được HTML trong _hello.html_. Nếu bạn gửi request khác, chẳng hạn _127.0.0.1:7878/something-else_, bạn sẽ gặp lỗi kết nối tương tự như lỗi đã thấy khi chạy mã trong Listing 21-1 và Listing 21-2.

Giờ hãy thêm đoạn mã trong Listing 21-7 vào khối `else` để trả về response có mã trạng thái 404, báo hiệu rằng không tìm thấy nội dung được yêu cầu. Ta cũng sẽ trả về một số HTML để trình duyệt hiển thị, cho người dùng cuối biết response là gì.

<Listing number="21-7" file-name="src/main.rs" caption="Responding with status code 404 and an error page if anything other than */* was requested">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-07/src/main.rs:here}}
```

</Listing>

Ở đây, response của ta có status line với mã trạng thái 404 và cụm từ mô tả `NOT FOUND`. Body của response sẽ là HTML trong tệp _404.html_. Bạn cần tạo tệp _404.html_ bên cạnh _hello.html_ để làm trang báo lỗi; một lần nữa, bạn có thể dùng bất kỳ HTML nào mình muốn hoặc dùng HTML mẫu trong Listing 21-8.

<Listing number="21-8" file-name="404.html" caption="Sample content for the page to send back with any 404 response">

```html
{{#include ../listings/ch21-web-server/listing-21-07/404.html}}
```

</Listing>

Sau khi thực hiện những thay đổi này, hãy chạy lại server. Yêu cầu _127.0.0.1:7878_ sẽ trả về nội dung của _hello.html_, còn mọi request khác, chẳng hạn _127.0.0.1:7878/foo_, sẽ trả về HTML báo lỗi trong _404.html_.

<!-- Các tiêu đề cũ. Đừng xóa, nếu không liên kết có thể bị hỏng. -->

<a id="a-touch-of-refactoring"></a>

### Tái cấu trúc

Hiện tại, các khối `if` và `else` có nhiều đoạn lặp lại: Cả hai đều đọc tệp và ghi nội dung tệp vào stream. Điểm khác biệt duy nhất là status line và tên tệp. Hãy làm cho mã ngắn gọn hơn bằng cách tách những phần khác biệt này thành các dòng `if` và `else` riêng biệt để gán giá trị của status line và tên tệp cho các biến; sau đó, ta có thể dùng các biến này trong mã đọc tệp và ghi response mà không cần điều kiện. Listing 21-9 cho thấy mã sau khi thay thế các khối `if` và `else` dài dòng.

<Listing number="21-9" file-name="src/main.rs" caption="Refactoring the `if` and `else` blocks to contain only the code that differs between the two cases">

```rust,no_run
{{#rustdoc_include ../listings/ch21-web-server/listing-21-09/src/main.rs:here}}
```

</Listing>

Giờ đây, các khối `if` và `else` chỉ trả về các giá trị thích hợp cho status line và tên tệp trong một tuple; sau đó, ta dùng destructuring để gán hai giá trị này cho `status_line` và `filename` bằng một pattern trong câu lệnh `let`, như đã thảo luận ở Chương 19.

Đoạn mã bị lặp trước đây hiện nằm ngoài các khối `if` và `else`, đồng thời sử dụng các biến `status_line` và `filename`. Nhờ vậy, chúng ta dễ thấy sự khác biệt giữa hai trường hợp hơn, đồng thời chỉ cần cập nhật mã ở một nơi nếu muốn thay đổi cách đọc tệp và ghi phản hồi. Mã trong Liệt kê 21-9 sẽ có hành vi giống với mã trong Liệt kê 21-7.

Tuyệt! Giờ đây, chúng ta đã có một web server đơn giản chỉ với khoảng 40 dòng mã Rust, có thể phản hồi một yêu cầu bằng một trang nội dung và phản hồi tất cả yêu cầu khác bằng phản hồi 404.

Hiện tại, server của chúng ta chạy trên một luồng duy nhất, nghĩa là mỗi lần chỉ có thể phục vụ một yêu cầu. Hãy xem điều này có thể gây ra vấn đề như thế nào bằng cách mô phỏng một số yêu cầu chậm. Sau đó, chúng ta sẽ khắc phục để server có thể xử lý nhiều yêu cầu cùng lúc.