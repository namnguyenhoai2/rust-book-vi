## Đường dẫn dùng để tham chiếu đến một mục trong cây module

Để cho Rust biết nơi tìm một mục trong cây module, ta dùng đường dẫn giống như khi điều hướng trong hệ thống tệp. Để gọi một hàm, ta cần biết đường dẫn của hàm đó.

Đường dẫn có thể có hai dạng:

- _Đường dẫn tuyệt đối_ là đường dẫn đầy đủ bắt đầu từ gốc crate; với mã từ một crate bên ngoài, đường dẫn tuyệt đối bắt đầu bằng tên crate, còn với mã từ crate hiện tại, đường dẫn bắt đầu bằng `crate`.
- _Đường dẫn tương đối_ bắt đầu từ module hiện tại và dùng `self`, `super` hoặc một định danh trong module hiện tại.

Cả đường dẫn tuyệt đối lẫn đường dẫn tương đối đều được theo sau bởi một hoặc nhiều định danh, phân cách bằng dấu hai chấm kép (`::`).

Quay lại Listing 7-1, giả sử ta muốn gọi hàm `add_to_waitlist`. Điều này tương đương với câu hỏi: Đường dẫn của hàm `add_to_waitlist` là gì? Listing 7-3 trình bày Listing 7-1 sau khi lược bỏ một số module và hàm.

Ta sẽ chỉ ra hai cách gọi hàm `add_to_waitlist` từ một hàm mới, `eat_at_restaurant`, được định nghĩa trong gốc crate. Các đường dẫn này đều đúng, nhưng vẫn còn một vấn đề khác khiến ví dụ này chưa thể biên dịch như hiện tại. Ta sẽ giải thích ngay sau đây.

Hàm `eat_at_restaurant` là một phần trong API công khai của library crate, vì vậy ta đánh dấu hàm này bằng từ khóa `pub`. Trong phần [“Hiển thị đường dẫn bằng từ khóa `pub`”][pub]<!-- ignore -->, ta sẽ tìm hiểu chi tiết hơn về `pub`.

<Listing number="7-3" file-name="src/lib.rs" caption="Calling the `add_to_waitlist` function using absolute and relative paths">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-03/src/lib.rs}}
```

</Listing>

Lần đầu gọi hàm `add_to_waitlist` trong `eat_at_restaurant`, ta dùng đường dẫn tuyệt đối. Hàm `add_to_waitlist` được định nghĩa trong cùng crate với `eat_at_restaurant`, nghĩa là ta có thể dùng từ khóa `crate` để bắt đầu một đường dẫn tuyệt đối. Sau đó, ta thêm từng module tiếp theo cho đến khi đến được `add_to_waitlist`. Hãy hình dung một hệ thống tệp có cấu trúc tương tự: ta sẽ chỉ định đường dẫn `/front_of_house/hosting/add_to_waitlist` để chạy chương trình `add_to_waitlist`; dùng tên `crate` để bắt đầu từ gốc crate cũng giống như dùng `/` để bắt đầu từ gốc hệ thống tệp trong shell.

Lần thứ hai gọi `add_to_waitlist` trong `eat_at_restaurant`, ta dùng đường dẫn tương đối. Đường dẫn bắt đầu bằng `front_of_house`, tên của module được định nghĩa cùng cấp trong cây module với `eat_at_restaurant`. Tương đương trong hệ thống tệp là dùng đường dẫn `front_of_house/hosting/add_to_waitlist`. Bắt đầu bằng tên module nghĩa là đường dẫn đó là đường dẫn tương đối.

Việc chọn dùng đường dẫn tương đối hay tuyệt đối tùy thuộc vào dự án của bạn và phụ thuộc vào việc bạn có khả năng di chuyển riêng phần mã định nghĩa mục hay di chuyển cùng với phần mã sử dụng mục đó. Ví dụ, nếu chuyển module `front_of_house` và hàm `eat_at_restaurant` vào một module có tên `customer_experience`, ta sẽ cần cập nhật đường dẫn tuyệt đối thành `add_to_waitlist`, nhưng đường dẫn tương đối vẫn hợp lệ. Tuy nhiên, nếu chuyển riêng hàm `eat_at_restaurant` vào một module có tên `dining`, đường dẫn tuyệt đối đến lời gọi `add_to_waitlist` sẽ giữ nguyên, nhưng ta cần cập nhật đường dẫn tương đối. Nhìn chung, chúng tôi ưu tiên chỉ định đường dẫn tuyệt đối vì nhiều khả năng ta sẽ muốn di chuyển riêng phần định nghĩa mã và phần gọi mục.

Hãy thử biên dịch Listing 7-3 để tìm hiểu vì sao nó vẫn chưa biên dịch được! Các lỗi gặp phải được trình bày trong Listing 7-4.

<Listing number="7-4" caption="Compiler errors from building the code in Listing 7-3">

```console
{{#include ../listings/ch07-managing-growing-projects/listing-07-03/output.txt}}
```

</Listing>

Thông báo lỗi cho biết module `hosting` là private. Nói cách khác, ta đã có đường dẫn đúng đến module `hosting` và hàm `add_to_waitlist`, nhưng Rust không cho phép dùng chúng vì ta không có quyền truy cập vào các phần private. Trong Rust, theo mặc định, mọi mục (hàm, method, struct, enum, module và hằng số) đều là private đối với module cha. Nếu muốn một mục như hàm hoặc struct là private, bạn đặt mục đó trong một module.

Các mục trong module cha không thể sử dụng những mục private bên trong module con, nhưng các mục trong module con có thể sử dụng những mục trong các module tổ tiên. Đó là vì module con bao bọc và ẩn các chi tiết triển khai của chúng, nhưng vẫn nhìn thấy ngữ cảnh nơi chúng được định nghĩa. Tiếp tục với phép ẩn dụ của chúng ta, hãy hình dung các quy tắc quyền riêng tư giống như khu vực phía sau của một nhà hàng: những gì diễn ra ở đó được giữ kín với khách hàng, nhưng người quản lý văn phòng có thể nhìn thấy và thực hiện mọi việc trong nhà hàng mà họ quản lý.

Rust chọn thiết kế hệ thống module theo cách này để mặc định ẩn các chi tiết triển khai bên trong. Nhờ vậy, bạn biết được phần nào của mã bên trong có thể thay đổi mà không làm hỏng mã bên ngoài. Tuy nhiên, Rust cho phép bạn hiển thị các phần bên trong mã của module con cho các module tổ tiên bên ngoài bằng cách dùng từ khóa `pub` để đặt một mục thành public.

### Hiển thị đường dẫn bằng từ khóa `pub`

Hãy quay lại lỗi trong Listing 7-4 cho biết module `hosting` là private. Ta muốn hàm `eat_at_restaurant` trong module cha có thể truy cập hàm `add_to_waitlist` trong module con, vì vậy ta đánh dấu module `hosting` bằng từ khóa `pub`, như minh họa trong Listing 7-5.

<Listing number="7-5" file-name="src/lib.rs" caption="Declaring the `hosting` module as `pub` to use it from `eat_at_restaurant`">

```rust,ignore,does_not_compile
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-05/src/lib.rs:here}}
```

</Listing>

Đáng tiếc là mã trong Listing 7-5 vẫn gây ra lỗi biên dịch, như trình bày trong Listing 7-6.

<Listing number="7-6" caption="Compiler errors from building the code in Listing 7-5">

```console
{{#include ../listings/ch07-managing-growing-projects/listing-07-05/output.txt}}
```

</Listing>

Chuyện gì đã xảy ra? Thêm từ khóa `pub` trước `mod hosting` khiến module trở thành public. Với thay đổi này, nếu truy cập được `front_of_house`, ta có thể truy cập `hosting`. Nhưng _các nội dung_ của `hosting` vẫn là private; việc đặt module thành public không khiến các nội dung bên trong nó trở thành public. Từ khóa `pub` trên một module chỉ cho phép mã trong các module tổ tiên tham chiếu đến module đó, chứ không cho phép truy cập mã bên trong. Vì module là các vùng chứa, chỉ đặt module thành public thì ta chưa làm được nhiều; ta cần tiến thêm một bước và chọn đặt một hoặc nhiều mục bên trong module thành public.

Các lỗi trong Listing 7-6 cho biết hàm `add_to_waitlist` là private. Các quy tắc quyền riêng tư cũng áp dụng cho struct, enum, hàm và method, không chỉ module.

Ta cũng hãy đặt hàm `add_to_waitlist` thành public bằng cách thêm từ khóa `pub` trước phần định nghĩa hàm, như trong Listing 7-7.

<Listing number="7-7" file-name="src/lib.rs" caption="Adding the `pub` keyword to `mod hosting` and `fn add_to_waitlist` lets us call the function from `eat_at_restaurant`.">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-07/src/lib.rs:here}}
```

</Listing>

Giờ đây mã sẽ biên dịch được! Để hiểu vì sao thêm từ khóa `pub` cho phép ta dùng các đường dẫn này trong `eat_at_restaurant` mà không vi phạm các quy tắc quyền riêng tư, hãy xem xét đường dẫn tuyệt đối và đường dẫn tương đối.

Trong đường dẫn tuyệt đối, ta bắt đầu bằng `crate`, gốc của cây module trong crate. Module `front_of_house` được định nghĩa trong gốc crate. Dù `front_of_house` không phải public, nhưng vì hàm `eat_at_restaurant` được định nghĩa trong cùng module với `front_of_house` (tức là `eat_at_restaurant` và `front_of_house` là các module cùng cấp), ta có thể tham chiếu đến `front_of_house` từ `eat_at_restaurant`. Tiếp theo là module `hosting`, được đánh dấu bằng `pub`. Ta có thể truy cập module cha của `hosting`, nên cũng có thể truy cập `hosting`. Cuối cùng, hàm `add_to_waitlist` được đánh dấu bằng `pub`, và ta có thể truy cập module cha của hàm đó, nên lời gọi hàm này hoạt động!

Với đường dẫn tương đối, logic cũng giống như đường dẫn tuyệt đối, chỉ khác ở bước đầu tiên: thay vì bắt đầu từ gốc crate, đường dẫn bắt đầu từ `front_of_house`. Module `front_of_house` được định nghĩa trong cùng module với `eat_at_restaurant`, nên đường dẫn tương đối bắt đầu từ module nơi `eat_at_restaurant` được định nghĩa sẽ hoạt động. Sau đó, vì `hosting` và `add_to_waitlist` được đánh dấu bằng `pub`, phần còn lại của đường dẫn cũng hoạt động và lời gọi hàm này hợp lệ!

Nếu dự định chia sẻ library crate để các dự án khác có thể sử dụng mã của bạn, thì API công khai là bản cam kết của bạn với người dùng crate, quy định cách họ có thể tương tác với mã của bạn. Có nhiều điều cần cân nhắc khi quản lý các thay đổi đối với API công khai để mọi người có thể phụ thuộc vào crate của bạn dễ dàng hơn. Những vấn đề này nằm ngoài phạm vi của cuốn sách; nếu quan tâm đến chủ đề này, hãy xem [Rust API Guidelines][api-guidelines].

> #### Các phương pháp hay nhất cho package có binary và library
>
> Chúng ta đã đề cập rằng một package có thể chứa cả crate binary với root
> _src/main.rs_ và crate library với root _src/lib.rs_, đồng thời theo mặc định,
> cả hai crate đều có tên của package. Thông thường, các package theo kiểu này,
> chứa cả crate library lẫn crate binary, chỉ có đủ code trong crate binary để
> khởi chạy một chương trình thực thi gọi đến code được định nghĩa trong crate
> library. Nhờ vậy, các dự án khác có thể tận dụng được nhiều chức năng nhất mà
> package cung cấp, vì code trong crate library có thể được chia sẻ.
>
> Cây module nên được định nghĩa trong _src/lib.rs_. Sau đó, crate binary có thể
> sử dụng mọi mục công khai bằng cách bắt đầu các đường dẫn bằng tên package.
> Crate binary sử dụng crate library giống như một crate hoàn toàn bên ngoài sử
> dụng crate library: Nó chỉ có thể dùng API công khai. Điều này giúp bạn thiết
> kế một API tốt; bạn không chỉ là tác giả mà còn là người dùng!
>
> Trong [Chương 12][ch12]<!-- ignore -->, chúng ta sẽ minh họa cách tổ chức này
> bằng một chương trình dòng lệnh chứa cả crate binary lẫn crate library.

### Bắt đầu các đường dẫn tương đối bằng `super`

Chúng ta có thể tạo các đường dẫn tương đối bắt đầu từ module cha, thay vì từ
module hiện tại hoặc root của crate, bằng cách dùng `super` ở đầu
đường dẫn. Cách này giống như bắt đầu một đường dẫn hệ thống tệp bằng cú pháp
`..`, nghĩa là đi lên thư mục cha. Dùng `super` cho phép chúng
ta tham chiếu đến một mục mà ta biết nằm trong module cha. Điều này có thể giúp
việc sắp xếp lại cây module dễ dàng hơn khi module có quan hệ mật thiết với
module cha, nhưng module cha có thể được chuyển đến một vị trí khác trong cây
module vào một ngày nào đó.

Hãy xem code trong Danh sách 7-8, mô phỏng tình huống đầu bếp sửa một đơn hàng
bị sai rồi đích thân mang món ăn ra cho khách. Hàm `fix_incorrect_order` được định
nghĩa trong module `back_of_house` gọi hàm `deliver_order` được định nghĩa trong
module cha bằng cách chỉ định đường dẫn đến `deliver_order`, bắt đầu bằng
`super`.

<Listing number="7-8" file-name="src/lib.rs" caption="Calling a function using a relative path starting with `super`">

```rust,noplayground,test_harness
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-08/src/lib.rs}}
```

</Listing>

Hàm `fix_incorrect_order` nằm trong module `back_of_house`, nên chúng ta có thể dùng
`super` để đi lên module cha của `back_of_house`, mà trong trường hợp này
là `crate`, tức root. Từ đó, chúng ta tìm `deliver_order` và thấy nó.
Thành công! Chúng ta cho rằng module `back_of_house` và hàm `deliver_order`
nhiều khả năng sẽ tiếp tục có cùng mối quan hệ với nhau và được di chuyển cùng
nhau nếu chúng ta quyết định sắp xếp lại cây module của crate. Vì vậy, chúng ta
dùng `super` để sau này có ít chỗ cần cập nhật code hơn nếu đoạn code
này được chuyển sang module khác.

### Đặt struct và enum ở chế độ công khai

Chúng ta cũng có thể dùng `pub` để đánh dấu struct và enum là công khai,
nhưng cách dùng `pub` với struct và enum có thêm một vài chi tiết cần
lưu ý. Nếu đặt `pub` trước định nghĩa struct, chúng ta làm cho struct
công khai, nhưng các field của struct vẫn là riêng tư. Chúng ta có thể quyết
định riêng cho từng field xem có đặt nó ở chế độ công khai hay không. Trong
Danh sách 7-9, chúng ta định nghĩa một struct `back_of_house::Breakfast` công khai với
field `toast` công khai nhưng field `seasonal_fruit` riêng tư. Điều này mô
phỏng tình huống ở nhà hàng, nơi khách có thể chọn loại bánh mì ăn kèm bữa ăn,
nhưng đầu bếp sẽ quyết định loại trái cây đi kèm dựa trên những gì đang đúng
mùa và còn hàng. Các loại trái cây sẵn có thay đổi nhanh chóng, vì vậy khách
không thể chọn trái cây, thậm chí cũng không thể biết mình sẽ nhận được loại
nào.

<Listing number="7-9" file-name="src/lib.rs" caption="A struct with some public fields and some private fields">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-09/src/lib.rs}}
```

</Listing>

Vì field `toast` trong struct `back_of_house::Breakfast` là công khai, trong
`eat_at_restaurant` chúng ta có thể ghi và đọc field `toast` bằng cú pháp dấu
chấm. Lưu ý rằng chúng ta không thể dùng field `seasonal_fruit` trong
`eat_at_restaurant`, vì `seasonal_fruit` là riêng tư. Hãy thử bỏ chú thích ở dòng
thay đổi giá trị của field `seasonal_fruit` để xem bạn nhận được lỗi gì!

Ngoài ra, lưu ý rằng vì `back_of_house::Breakfast` có một field riêng tư, struct cần
cung cấp một hàm liên kết công khai để tạo một instance của `Breakfast`
(ở đây chúng ta đặt tên hàm là `summer`). Nếu `Breakfast` không có hàm
như vậy, chúng ta sẽ không thể tạo một instance của `Breakfast` trong
`eat_at_restaurant`, vì không thể đặt giá trị cho field riêng tư
`seasonal_fruit` trong `eat_at_restaurant`.

Ngược lại, nếu chúng ta đặt một enum ở chế độ công khai thì tất cả các variant
của nó cũng sẽ công khai. Chúng ta chỉ cần đặt `pub` trước từ khóa
`enum`, như minh họa trong Danh sách 7-10.

<Listing number="7-10" file-name="src/lib.rs" caption="Designating an enum as public makes all its variants public.">

```rust,noplayground
{{#rustdoc_include ../listings/ch07-managing-growing-projects/listing-07-10/src/lib.rs}}
```

</Listing>

Vì chúng ta đã đặt enum `Appetizer` ở chế độ công khai, nên có thể dùng các
variant `Soup` và `Salad` trong `eat_at_restaurant`.

Enum sẽ không hữu ích lắm nếu các variant của nó không công khai; sẽ thật phiền
phức nếu phải chú thích mọi variant của enum bằng `pub` trong từng
trường hợp, nên mặc định các variant của enum được đặt ở chế độ công khai.
Struct thường hữu ích ngay cả khi các field của nó không công khai, vì vậy
field của struct tuân theo quy tắc chung là mặc định riêng tư, trừ khi được
đánh dấu bằng `pub`.

Còn một trường hợp liên quan đến `pub` mà chúng ta chưa đề cập, đó là
tính năng cuối cùng của hệ thống module: từ khóa `use`. Trước tiên,
chúng ta sẽ tìm hiểu riêng về `use`, sau đó sẽ chỉ cách kết hợp
`pub` với `use`.

[pub]: ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html#exposing-paths-with-the-pub-keyword
[api-guidelines]: https://rust-lang.github.io/api-guidelines/
[ch12]: ch12-00-an-io-project.html