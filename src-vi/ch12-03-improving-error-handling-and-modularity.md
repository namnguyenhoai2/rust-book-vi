## Tái cấu trúc để cải thiện tính mô-đun và xử lý lỗi

Để cải thiện chương trình, chúng ta sẽ khắc phục bốn vấn đề liên quan đến cấu trúc chương trình và cách chương trình xử lý các lỗi tiềm ẩn. Trước tiên, hàm `main` hiện thực hiện hai nhiệm vụ: phân tích đối số và đọc tệp. Khi chương trình phát triển, số lượng nhiệm vụ riêng biệt mà hàm `main` xử lý sẽ tăng lên. Khi một hàm đảm nhận thêm trách nhiệm, việc suy luận về hàm sẽ khó hơn, việc kiểm thử cũng khó hơn, và việc thay đổi hàm mà không làm hỏng một phần nào đó sẽ khó hơn. Tốt nhất là tách riêng các chức năng để mỗi hàm chỉ chịu trách nhiệm cho một nhiệm vụ.

Vấn đề này cũng liên quan đến vấn đề thứ hai: Mặc dù `query` và `file_path` là các biến cấu hình của chương trình, nhưng những biến như `contents` lại được dùng để thực thi logic của chương trình. Hàm `main` càng dài thì chúng ta càng cần đưa nhiều biến vào phạm vi; càng có nhiều biến trong phạm vi thì càng khó theo dõi mục đích của từng biến. Tốt nhất là nhóm các biến cấu hình vào một cấu trúc để làm rõ mục đích của chúng.

Vấn đề thứ ba là chúng ta đã dùng `expect` để in thông báo lỗi khi đọc tệp thất bại, nhưng thông báo lỗi đó chỉ in `Should have been able to read the file`. Việc đọc tệp có thể thất bại vì nhiều lý do: chẳng hạn, tệp có thể không tồn tại hoặc chúng ta có thể không có quyền mở tệp. Hiện tại, dù xảy ra tình huống nào, chúng ta cũng sẽ in cùng một thông báo lỗi, khiến người dùng không nhận được thông tin hữu ích nào!

Thứ tư, chúng ta dùng `expect` để xử lý lỗi, và nếu người dùng chạy chương trình mà không chỉ định đủ đối số, họ sẽ nhận được một lỗi `index out of bounds` từ Rust nhưng không giải thích rõ vấn đề. Tốt hơn hết là đặt toàn bộ mã xử lý lỗi vào cùng một nơi, để những người bảo trì sau này chỉ cần xem một chỗ trong mã nếu cần thay đổi logic xử lý lỗi. Việc đặt toàn bộ mã xử lý lỗi vào cùng một nơi cũng sẽ đảm bảo chúng ta in ra những thông báo có ý nghĩa với người dùng cuối.

Hãy giải quyết bốn vấn đề này bằng cách tái cấu trúc dự án.

<!-- Các tiêu đề cũ. Đừng xóa chúng, nếu không các liên kết có thể bị hỏng. -->

<a id="separation-of-concerns-for-binary-projects"></a>

### Tách biệt các mối quan tâm trong dự án nhị phân

Vấn đề tổ chức trách nhiệm xử lý nhiều nhiệm vụ cho hàm `main` thường gặp trong nhiều dự án nhị phân. Vì vậy, nhiều lập trình viên Rust thấy hữu ích khi tách riêng các mối quan tâm trong một chương trình nhị phân khi hàm `main` bắt đầu trở nên lớn. Quy trình này gồm các bước sau:

- Tách chương trình thành tệp _main.rs_ và tệp _lib.rs_, rồi chuyển logic của chương trình vào _lib.rs_.
- Miễn là logic phân tích dòng lệnh còn đơn giản, bạn có thể để nó trong hàm `main`.
- Khi logic phân tích dòng lệnh bắt đầu trở nên phức tạp, hãy tách logic đó khỏi hàm `main` và đưa vào các hàm hoặc kiểu khác.

Sau quy trình này, hàm `main` chỉ nên còn những trách nhiệm sau:

- Gọi logic phân tích dòng lệnh với các giá trị đối số
- Thiết lập mọi cấu hình khác
- Gọi hàm `run` trong _lib.rs_
- Xử lý lỗi nếu `run` trả về lỗi

Mẫu này nhằm tách biệt các mối quan tâm: _main.rs_ xử lý việc chạy chương trình, còn _lib.rs_ xử lý toàn bộ logic của nhiệm vụ cần thực hiện. Vì bạn không thể kiểm thử trực tiếp hàm `main`, cấu trúc này cho phép bạn kiểm thử toàn bộ logic của chương trình bằng cách chuyển logic đó ra khỏi hàm `main`. Phần mã còn lại trong hàm `main` sẽ đủ ngắn để bạn có thể xác minh tính đúng đắn bằng cách đọc. Hãy chỉnh sửa lại chương trình theo quy trình này.

#### Tách bộ phân tích đối số

Chúng ta sẽ tách chức năng phân tích đối số vào một hàm mà `main` sẽ gọi. Liệt kê 12-5 cho thấy phần đầu mới của hàm `main`, hàm này gọi một hàm mới là `parse_config`, mà chúng ta sẽ định nghĩa trong _src/main.rs_.

<Listing number="12-5" file-name="src/main.rs" caption="Extracting a `parse_config` function from `main`">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-05/src/main.rs:here}}
```

</Listing>

Chúng ta vẫn gom các đối số dòng lệnh vào một vector, nhưng thay vì gán giá trị đối số ở chỉ mục 1 cho biến `query` và giá trị đối số ở chỉ mục 2 cho biến `file_path` bên trong hàm `main`, chúng ta truyền toàn bộ vector cho hàm `parse_config`. Sau đó, hàm `parse_config` chứa logic xác định đối số nào được đưa vào biến nào và truyền các giá trị trở lại cho `main`. Chúng ta vẫn tạo các biến `query` và `file_path` trong `main`, nhưng `main` không còn chịu trách nhiệm xác định mối tương ứng giữa các đối số dòng lệnh và các biến nữa.

Việc chỉnh sửa này có thể có vẻ quá mức cần thiết đối với chương trình nhỏ của chúng ta, nhưng chúng ta đang tái cấu trúc bằng những bước nhỏ, tăng dần. Sau khi thực hiện thay đổi này, hãy chạy lại chương trình để xác minh rằng việc phân tích đối số vẫn hoạt động. Kiểm tra tiến độ thường xuyên là việc nên làm, vì giúp xác định nguyên nhân của vấn đề khi chúng phát sinh.

#### Nhóm các giá trị cấu hình

Chúng ta có thể thực hiện thêm một bước nhỏ để cải thiện hàm `parse_config`. Hiện tại, chúng ta trả về một tuple, nhưng ngay sau đó lại tách tuple ấy thành các phần riêng lẻ. Đây là dấu hiệu cho thấy có lẽ chúng ta vẫn chưa tìm được abstraction phù hợp.

Một dấu hiệu khác cho thấy còn chỗ để cải thiện là phần `config` của `parse_config`, hàm ý rằng hai giá trị chúng ta trả về có liên quan với nhau và đều thuộc về một giá trị cấu hình. Hiện tại, ngoài việc nhóm hai giá trị vào một tuple, cấu trúc dữ liệu chưa thể hiện ý nghĩa này. Thay vào đó, chúng ta sẽ đưa hai giá trị vào một struct và đặt tên có ý nghĩa cho từng trường của struct. Làm vậy sẽ giúp những người bảo trì mã sau này hiểu rõ hơn mối liên hệ giữa các giá trị và mục đích của chúng.

Liệt kê 12-6 cho thấy những cải tiến đối với hàm `parse_config`.

<Listing number="12-6" file-name="src/main.rs" caption="Refactoring `parse_config` to return an instance of a `Config` struct">

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-06/src/main.rs:here}}
```

</Listing>

Chúng ta đã thêm một struct có tên `Config`, với các trường tên là `query` và `file_path`. Chữ ký của `parse_config` giờ cho biết hàm này trả về một giá trị `Config`. Trong thân hàm `parse_config`, trước đây chúng ta trả về các lát cắt chuỗi tham chiếu đến các giá trị `String` trong `args`, còn bây giờ chúng ta định nghĩa `Config` để chứa các giá trị `String` có quyền sở hữu. Biến `args` trong `main` sở hữu các giá trị đối số và chỉ cho hàm `parse_config` mượn chúng; điều đó có nghĩa là chúng ta sẽ vi phạm quy tắc mượn của Rust nếu `Config` cố lấy quyền sở hữu các giá trị trong `args`.

Có nhiều cách để quản lý dữ liệu `String`; cách dễ nhất, dù có phần kém hiệu quả, là gọi phương thức `clone` trên các giá trị. Cách này tạo một bản sao đầy đủ của dữ liệu để thực thể `Config` sở hữu, tốn nhiều thời gian và bộ nhớ hơn so với việc lưu một tham chiếu đến dữ liệu chuỗi. Tuy nhiên, việc sao chép dữ liệu cũng giúp mã của chúng ta đơn giản hơn nhiều vì không cần quản lý vòng đời của các tham chiếu; trong trường hợp này, đánh đổi một chút hiệu năng để có được sự đơn giản là hoàn toàn đáng giá.

> ### Đánh đổi khi sử dụng `clone`
>
> Nhiều Rustacean có xu hướng tránh dùng `clone` để khắc phục vấn đề về quyền sở hữu vì chi phí runtime của nó. Trong
> [Chương 13][ch13]<!-- bỏ qua -->, bạn sẽ học cách sử dụng những phương pháp hiệu quả hơn trong tình huống này. Nhưng hiện tại, sao chép một vài chuỗi để tiếp tục tiến triển là hoàn toàn ổn, vì bạn chỉ sao chép chúng một lần và đường dẫn tệp cùng chuỗi truy vấn của bạn rất ngắn. Có một chương trình chạy được dù hơi kém hiệu quả vẫn tốt hơn là cố tối ưu hóa quá mức ngay từ lần đầu viết mã. Khi có thêm kinh nghiệm với Rust, bạn sẽ dễ bắt đầu bằng giải pháp hiệu quả nhất hơn; nhưng hiện tại, gọi `clone` là hoàn toàn chấp nhận được.

Chúng ta đã cập nhật `main` để đặt thực thể `Config` do `parse_config` trả về vào một biến có tên `config`, đồng thời cập nhật mã trước đây dùng riêng các biến `query` và `file_path` để giờ sử dụng các trường trong struct `Config`.

Giờ đây, mã của chúng ta thể hiện rõ hơn rằng `query` và `file_path` có liên quan với nhau, và mục đích của chúng là cấu hình cách chương trình hoạt động. Mọi đoạn mã sử dụng các giá trị này đều biết rằng có thể tìm thấy chúng trong thực thể `config`, tại các trường được đặt tên theo mục đích của chúng.

#### Tạo hàm khởi tạo cho `Config`

Cho đến nay, chúng ta đã tách logic chịu trách nhiệm phân tích đối số dòng lệnh khỏi `main` và đặt nó vào hàm `parse_config`. Việc này giúp chúng ta nhận ra rằng các giá trị `query` và `file_path` có liên quan với nhau, và mối liên hệ đó nên được thể hiện trong mã. Sau đó, chúng ta thêm struct `Config` để đặt tên cho mục đích chung của `query` và `file_path`, đồng thời có thể trả về các giá trị với tên tương ứng là tên trường của struct từ hàm `parse_config`.

Vậy, giờ đây khi mục đích của hàm `parse_config` là tạo một instance `Config`, chúng ta có thể đổi `parse_config` từ một hàm thông thường thành hàm có tên `new` và được liên kết với struct `Config`. Thay đổi này sẽ giúp code đúng phong cách hơn. Chúng ta có thể tạo instance của các kiểu trong thư viện chuẩn, chẳng hạn như `String`, bằng cách gọi `String::new`. Tương tự, bằng cách đổi `parse_config` thành một hàm `new` được liên kết với `Config`, chúng ta sẽ có thể tạo instance của `Config` bằng cách gọi `Config::new`. Listing 12-7 cho thấy những thay đổi cần thực hiện.

<Listing number="12-7" file-name="src/main.rs" caption="Changing `parse_config` into `Config::new`">

```rust,should_panic,noplayground
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-07/src/main.rs:here}}
```

</Listing>

Chúng ta đã cập nhật `main` để thay vì gọi `parse_config`, giờ sẽ gọi `Config::new`. Chúng ta đã đổi tên `parse_config` thành `new` và chuyển hàm này vào trong một block `impl`, qua đó liên kết hàm `new` với `Config`. Hãy thử biên dịch lại code này để đảm bảo code hoạt động.

### Sửa lỗi xử lý lỗi

Bây giờ, chúng ta sẽ sửa phần xử lý lỗi. Hãy nhớ rằng việc cố truy cập các giá trị trong vector `args` tại chỉ mục 1 hoặc chỉ mục 2 sẽ khiến chương trình panic nếu vector có ít hơn ba phần tử. Hãy thử chạy chương trình mà không có đối số nào; kết quả sẽ như sau:

```console
{{#include ../listings/ch12-an-io-project/listing-12-07/output.txt}}
```

Dòng `index out of bounds: the len is 1 but the index is 1` là thông báo lỗi dành cho lập trình viên. Thông báo này không giúp người dùng cuối hiểu họ nên làm gì. Hãy sửa điều đó ngay bây giờ.

#### Cải thiện thông báo lỗi

Trong Listing 12-8, chúng ta thêm một bước kiểm tra vào hàm `new` để xác minh slice đủ dài trước khi truy cập chỉ mục 1 và chỉ mục 2. Nếu slice không đủ dài, chương trình sẽ panic và hiển thị thông báo lỗi tốt hơn.

<Listing number="12-8" file-name="src/main.rs" caption="Adding a check for the number of arguments">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-08/src/main.rs:here}}
```

</Listing>

Code này tương tự [hàm `Guess::new` mà chúng ta đã viết trong Listing 9-13][ch9-custom-types]<!-- ignore -->, nơi chúng ta gọi `panic!` khi đối số `value` nằm ngoài phạm vi giá trị hợp lệ. Thay vì kiểm tra phạm vi giá trị ở đây, chúng ta kiểm tra xem độ dài của `args` có ít nhất là `3` hay không; phần còn lại của hàm có thể giả định rằng điều kiện này đã được đáp ứng. Nếu `args` có ít hơn ba phần tử, điều kiện này sẽ là `true`, và chúng ta gọi macro `panic!` để kết thúc chương trình ngay lập tức.

Sau khi thêm vài dòng code vào `new`, hãy chạy lại chương trình mà không có đối số nào để xem thông báo lỗi trông ra sao:

```console
{{#include ../listings/ch12-an-io-project/listing-12-08/output.txt}}
```

Kết quả này tốt hơn: giờ chúng ta có một thông báo lỗi hợp lý. Tuy nhiên, kết quả vẫn chứa thông tin thừa mà chúng ta không muốn hiển thị cho người dùng. Có lẽ kỹ thuật được dùng trong Listing 9-13 không phải là lựa chọn tốt nhất ở đây: gọi `panic!` phù hợp hơn với lỗi lập trình chứ không phải lỗi sử dụng, [như đã thảo luận trong Chapter 9][ch9-error-guidelines]<!-- ignore -->. Thay vào đó, chúng ta sẽ dùng kỹ thuật còn lại đã học trong Chapter 9—[trả về một `Result`][ch9-result]<!-- ignore --> để biểu thị thành công hoặc lỗi.

<!-- Old headings. Do not remove or links may break. -->

<a id="returning-a-result-from-new-instead-of-calling-panic"></a>

#### Trả về `Result` thay vì gọi `panic!`

Thay vào đó, chúng ta có thể trả về một giá trị `Result`, trong trường hợp thành công sẽ chứa một instance `Config`, còn trong trường hợp lỗi sẽ mô tả vấn đề. Chúng ta cũng sẽ đổi tên hàm từ `new` thành `build`, vì nhiều lập trình viên kỳ vọng các hàm `new` không bao giờ thất bại. Khi `Config::build` thông báo cho `main`, chúng ta có thể dùng kiểu `Result` để báo hiệu rằng đã xảy ra vấn đề. Sau đó, chúng ta có thể thay đổi `main` để chuyển một biến thể `Err` thành thông báo lỗi thiết thực hơn cho người dùng, mà không kèm theo văn bản xung quanh `thread
'main'` and `RUST_BACKTRACE` that a call to `panic!` causes.

Listing 12-9 cho thấy những thay đổi cần thực hiện đối với giá trị trả về của hàm mà giờ đây chúng ta gọi là `Config::build`, cũng như phần thân hàm cần thiết để trả về một `Result`. Lưu ý rằng code này sẽ không biên dịch cho đến khi chúng ta cập nhật cả `main`, việc này sẽ được thực hiện trong listing tiếp theo.

<Listing number="12-9" file-name="src/main.rs" caption="Returning a `Result` from `Config::build`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-09/src/main.rs:here}}
```

</Listing>

Hàm `build` trả về một `Result`, chứa một instance `Config` trong trường hợp thành công và một string literal trong trường hợp lỗi. Các giá trị lỗi của chúng ta sẽ luôn là string literal có lifetime `'static`.

Chúng ta đã thực hiện hai thay đổi trong phần thân hàm: Thay vì gọi `panic!` khi người dùng không truyền đủ đối số, giờ chúng ta trả về một giá trị `Err`; đồng thời, chúng ta bọc giá trị trả về `Config` trong một `Ok`. Những thay đổi này giúp hàm tuân theo chữ ký kiểu mới.

Việc trả về một giá trị `Err` từ `Config::build` cho phép hàm `main` xử lý giá trị `Result` được trả về từ hàm `build` và thoát chương trình gọn gàng hơn khi xảy ra lỗi.

<!-- Old headings. Do not remove or links may break. -->

<a id="calling-confignew-and-handling-errors"></a>

#### Gọi `Config::build` và xử lý lỗi

Để xử lý trường hợp lỗi và in thông báo thân thiện với người dùng, chúng ta cần cập nhật `main` để xử lý `Result` được trả về bởi `Config::build`, như minh họa trong Listing 12-10. Chúng ta cũng sẽ bỏ trách nhiệm thoát khỏi công cụ dòng lệnh với mã lỗi khác 0 khỏi `panic!` và tự triển khai việc này. Trạng thái thoát khác 0 là quy ước dùng để báo cho process đã gọi chương trình của chúng ta biết rằng chương trình đã kết thúc trong trạng thái lỗi.

<Listing number="12-10" file-name="src/main.rs" caption="Exiting with an error code if building a `Config` fails">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-10/src/main.rs:here}}
```

</Listing>

Trong listing này, chúng ta đã dùng một method chưa tìm hiểu chi tiết: `unwrap_or_else`, được thư viện chuẩn định nghĩa trên `Result<T, E>`. Dùng `unwrap_or_else` cho phép chúng ta định nghĩa cách xử lý lỗi tùy chỉnh, không phải `panic!`. Nếu `Result` là giá trị `Ok`, hành vi của method này tương tự như `unwrap`: Nó trả về giá trị bên trong được `Ok` bọc lại. Tuy nhiên, nếu giá trị là `Err`, method này sẽ gọi code trong closure—một hàm ẩn danh mà chúng ta định nghĩa rồi truyền làm đối số cho `unwrap_or_else`.
Chúng ta sẽ tìm hiểu chi tiết hơn về closure trong [Chapter 13][ch13]<!-- ignore -->. Hiện tại, bạn chỉ cần biết rằng `unwrap_or_else` sẽ truyền giá trị bên trong của `Err`, trong trường hợp này là string tĩnh `"not enough arguments"` mà chúng ta đã thêm trong Listing 12-9, vào closure thông qua đối số `err` nằm giữa hai dấu gạch đứng. Sau đó, code trong closure có thể dùng giá trị `err` khi được thực thi.

Chúng ta đã thêm một dòng `use` mới để đưa `process` từ thư viện chuẩn vào phạm vi. Code trong closure sẽ được chạy khi xảy ra lỗi và chỉ gồm hai dòng: Chúng ta in giá trị `err`, rồi gọi `process::exit`. Hàm `process::exit` sẽ dừng chương trình ngay lập tức và trả về số được truyền vào làm mã trạng thái thoát. Cách này tương tự cách xử lý dựa trên `panic!` được dùng trong Listing 12-8, nhưng không còn xuất ra toàn bộ thông tin thừa. Hãy thử chạy:

```console
{{#include ../listings/ch12-an-io-project/listing-12-10/output.txt}}
```

Tuyệt! Kết quả này thân thiện với người dùng hơn nhiều.

<!-- Old headings. Do not remove or links may break. -->

<a id="extracting-logic-from-the-main-function"></a>

### Tách logic khỏi `main`

Giờ đây, khi đã hoàn tất việc tái cấu trúc phần phân tích cấu hình, hãy chuyển sang logic của chương trình. Như đã nêu trong [“Tách biệt các mối quan tâm trong dự án nhị phân”](#separation-of-concerns-for-binary-projects)<!-- ignore -->, chúng ta sẽ tách một hàm tên là `run` để chứa toàn bộ logic hiện có trong hàm `main` mà không liên quan đến việc thiết lập cấu hình hoặc xử lý lỗi. Sau khi hoàn tất, hàm `main` sẽ ngắn gọn và dễ kiểm tra bằng cách xem xét, đồng thời chúng ta sẽ có thể viết test cho toàn bộ logic còn lại.

Listing 12-11 cho thấy cải tiến nhỏ, từng bước bằng cách tách một hàm `run`.

<Listing number="12-11" file-name="src/main.rs" caption="Extracting a `run` function containing the rest of the program logic">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-11/src/main.rs:here}}
```

</Listing>

Hàm `run` hiện chứa toàn bộ logic còn lại từ `main`, bắt đầu từ việc đọc file. Hàm `run` nhận instance `Config` làm đối số.

<!-- Old headings. Do not remove or links may break. -->

<a id="returning-errors-from-the-run-function"></a>

#### Trả về lỗi từ `run`

Khi phần logic còn lại của chương trình đã được tách vào hàm `run`, chúng ta có thể cải thiện cách xử lý lỗi, như đã làm với `Config::build` trong Liệt kê 12-9. Thay vì để chương trình panic bằng cách gọi `expect`, hàm `run` sẽ trả về một `Result<T, E>` khi có sự cố. Nhờ vậy, chúng ta có thể tiếp tục tập trung logic xử lý lỗi vào `main` theo cách thân thiện với người dùng. Liệt kê 12-12 cho thấy những thay đổi cần thực hiện đối với chữ ký và phần thân của `run`.

<Listing number="12-12" file-name="src/main.rs" caption="Changing the `run` function to return `Result`">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-12/src/main.rs:here}}
```

</Listing>

Ở đây, chúng ta đã thực hiện ba thay đổi quan trọng. Thứ nhất, chúng ta thay đổi kiểu trả về của hàm `run` thành `Result<(), Box<dyn Error>>`. Trước đây, hàm này trả về kiểu unit, `()`, và chúng ta vẫn giữ giá trị đó làm giá trị trả về trong trường hợp `Ok`.

Đối với kiểu lỗi, chúng ta dùng đối tượng trait (trait object) `Box<dyn Error>` (và đưa `std::error::Error` vào phạm vi bằng một câu lệnh `use` ở đầu tệp). Chúng ta sẽ tìm hiểu về đối tượng trait trong [Chương 18][ch18]<!-- ignore -->. Còn bây giờ, bạn chỉ cần biết rằng `Box<dyn Error>` có nghĩa là hàm sẽ trả về một kiểu triển khai trait `Error`, nhưng chúng ta không cần chỉ định chính xác kiểu nào sẽ được trả về. Điều này cho phép chúng ta linh hoạt trả về các giá trị lỗi có thể thuộc những kiểu khác nhau trong các trường hợp lỗi khác nhau. Từ khóa `dyn` là dạng viết tắt của _dynamic_.

Thứ hai, chúng ta đã bỏ lời gọi `expect` để dùng toán tử `?`, như đã đề cập trong [Chương 9][ch9-question-mark]<!-- ignore -->. Thay vì `panic!` khi gặp lỗi, `?` sẽ trả về giá trị lỗi từ hàm hiện tại để bên gọi xử lý.

Thứ ba, hàm `run` hiện trả về giá trị `Ok` trong trường hợp thành công. Chúng ta đã khai báo kiểu thành công của hàm `run` là `()` trong chữ ký, nghĩa là cần bọc giá trị kiểu unit trong giá trị `Ok`. Cú pháp `Ok(())` này thoạt nhìn có thể hơi lạ. Nhưng dùng `()` theo cách này là cách viết chuẩn để biểu thị rằng chúng ta chỉ gọi `run` nhằm tạo ra các hiệu ứng phụ; hàm không trả về giá trị nào mà chúng ta cần.

Khi chạy đoạn mã này, chương trình sẽ biên dịch được nhưng hiển thị cảnh báo:

```console
{{#include ../listings/ch12-an-io-project/listing-12-12/output.txt}}
```

Rust cho biết mã của chúng ta đã bỏ qua giá trị `Result`, và giá trị `Result` có thể cho biết đã xảy ra lỗi. Tuy nhiên, chúng ta không kiểm tra xem có lỗi hay không, nên trình biên dịch nhắc rằng có lẽ chúng ta cần thêm mã xử lý lỗi ở đây! Bây giờ, hãy khắc phục vấn đề đó.

#### Xử lý lỗi được trả về từ `run` trong `main`

Chúng ta sẽ kiểm tra và xử lý lỗi bằng kỹ thuật tương tự như cách đã dùng với `Config::build` trong Liệt kê 12-10, nhưng có một điểm khác biệt nhỏ:

<span class="filename">Filename: src/main.rs</span>

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/no-listing-01-handling-errors-in-main/src/main.rs:here}}
```

Chúng ta dùng `if let` thay vì `unwrap_or_else` để kiểm tra xem `run` có trả về giá trị `Err` hay không và gọi `process::exit(1)` nếu có. Hàm `run` không trả về giá trị nào mà chúng ta muốn `unwrap` theo cách tương tự như khi `Config::build` trả về instance `Config`. Vì `run` trả về `()` trong trường hợp thành công, chúng ta chỉ quan tâm đến việc phát hiện lỗi. Do đó, không cần `unwrap_or_else` trả về giá trị đã được mở gói, vốn chỉ là `()`.

Phần thân của hai hàm `if let` và `unwrap_or_else` đều giống nhau trong cả hai trường hợp: In lỗi rồi thoát chương trình.

### Tách mã thành một crate thư viện

Dự án `minigrep` của chúng ta đến giờ trông khá ổn! Bây giờ, chúng ta sẽ tách tệp _src/main.rs_ và chuyển một phần mã vào tệp _src/lib.rs_. Nhờ đó, chúng ta có thể kiểm thử mã và giữ cho tệp _src/main.rs_ đảm nhiệm ít việc hơn.

Hãy đặt mã phụ trách tìm kiếm văn bản trong _src/lib.rs_ thay vì trong _src/main.rs_. Như vậy, chúng ta (hoặc bất kỳ ai khác dùng thư viện `minigrep` của mình) có thể gọi hàm tìm kiếm từ nhiều ngữ cảnh hơn so với chỉ từ binary `minigrep` của chúng ta.

Trước tiên, hãy định nghĩa chữ ký hàm `search` trong _src/lib.rs_ như minh họa ở Liệt kê 12-13, với phần thân gọi macro `unimplemented!`. Chúng ta sẽ giải thích kỹ hơn về chữ ký này khi hoàn thiện phần triển khai.

<Listing number="12-13" file-name="src/lib.rs" caption="Defining the `search` function in *src/lib.rs*">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-13/src/lib.rs}}
```

</Listing>

Chúng ta đã dùng từ khóa `pub` trong phần định nghĩa hàm để chỉ định rằng `search` là một phần trong public API của crate thư viện. Giờ đây, chúng ta đã có một crate thư viện có thể dùng từ binary crate và có thể kiểm thử!

Tiếp theo, chúng ta cần đưa mã được định nghĩa trong _src/lib.rs_ vào phạm vi của binary crate trong _src/main.rs_ rồi gọi mã đó, như minh họa ở Liệt kê 12-14.

<Listing number="12-14" file-name="src/main.rs" caption="Using the `minigrep` library crate’s `search` function in *src/main.rs*">

```rust,ignore
{{#rustdoc_include ../listings/ch12-an-io-project/listing-12-14/src/main.rs:here}}
```

</Listing>

Chúng ta thêm một dòng `use minigrep::search` để đưa hàm `search` từ crate thư viện vào phạm vi của binary crate. Sau đó, trong hàm `run`, thay vì in nội dung của tệp, chúng ta gọi hàm `search` và truyền các giá trị `config.query` và `contents` làm đối số. Tiếp theo, `run` sẽ dùng vòng lặp `for` để in từng dòng do `search` trả về có khớp với truy vấn. Đây cũng là lúc thích hợp để xóa các lời gọi `println!` trong hàm `main` vốn hiển thị truy vấn và đường dẫn tệp, để chương trình chỉ in kết quả tìm kiếm (nếu không xảy ra lỗi).

Lưu ý rằng hàm tìm kiếm sẽ thu thập tất cả kết quả vào một vector rồi trả về trước khi bắt đầu in. Cách triển khai này có thể hiển thị kết quả chậm khi tìm trong các tệp lớn, vì kết quả không được in ngay khi tìm thấy. Chúng ta sẽ thảo luận một cách có thể khắc phục vấn đề này bằng iterator trong Chương 13.

Phù! Chúng ta đã phải làm khá nhiều việc, nhưng giờ đã tạo được nền tảng tốt cho những bước tiếp theo. Việc xử lý lỗi đã dễ dàng hơn nhiều, và mã cũng được mô-đun hóa tốt hơn. Từ đây trở đi, gần như toàn bộ công việc sẽ được thực hiện trong _src/lib.rs_.

Hãy tận dụng tính mô-đun mới này để làm một việc khó thực hiện với mã cũ nhưng lại dễ dàng với mã mới: viết một số bài kiểm thử!

[ch13]: ch13-00-functional-features.html
[ch9-custom-types]: ch09-03-to-panic-or-not-to-panic.html#creating-custom-types-for-validation
[ch9-error-guidelines]: ch09-03-to-panic-or-not-to-panic.html#guidelines-for-error-handling
[ch9-result]: ch09-02-recoverable-errors-with-result.html
[ch18]: ch18-00-oop.html
[ch9-question-mark]: ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator