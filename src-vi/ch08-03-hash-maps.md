## Lưu trữ khóa cùng giá trị liên kết trong hash map

Kiểu `HashMap<K, V>` lưu ánh xạ từ các khóa có kiểu `K` đến các giá trị có kiểu `V` bằng cách sử dụng một _hàm băm_, hàm này xác định cách các khóa và giá trị được đặt trong bộ nhớ. Nhiều ngôn ngữ lập trình hỗ trợ cấu trúc dữ liệu này, nhưng thường dùng những tên gọi khác nhau, chẳng hạn như _hash_, _map_, _object_, _hash table_, _dictionary_ hoặc _associative array_, chỉ kể tên một vài loại.

Hash map rất hữu ích khi bạn muốn tra cứu dữ liệu không phải bằng chỉ mục như với vector, mà bằng khóa có thể thuộc bất kỳ kiểu nào. Ví dụ, trong một trò chơi, bạn có thể theo dõi điểm số của từng đội trong một hash map, trong đó mỗi khóa là tên một đội và mỗi giá trị là điểm số của đội đó. Khi có tên đội, bạn có thể lấy ra điểm số của đội ấy.

Trong phần này, chúng ta sẽ tìm hiểu API cơ bản của hash map, nhưng thư viện chuẩn còn có nhiều hàm hữu ích khác được định nghĩa trên `HashMap<K, V>`. Như mọi khi, hãy xem tài liệu thư viện chuẩn để biết thêm thông tin.

### Tạo một hash map mới

Một cách để tạo hash map rỗng là dùng `new` rồi thêm các phần tử bằng `insert`. Trong Listing 8-20, chúng ta theo dõi điểm số của hai đội có tên _Blue_ và _Yellow_. Đội Blue bắt đầu với 10 điểm, còn đội Yellow bắt đầu với 50 điểm.

<Listing number="8-20" caption="Creating a new hash map and inserting some keys and values">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-20/src/main.rs:here}}
```

</Listing>

Lưu ý rằng trước tiên chúng ta cần `use` `HashMap` từ phần collections của thư viện chuẩn. Trong ba collection phổ biến, collection này ít được dùng nhất, nên không nằm trong số các tính năng được tự động đưa vào phạm vi sử dụng trong prelude. Hash map cũng được thư viện chuẩn hỗ trợ ít hơn; chẳng hạn, không có macro dựng sẵn để tạo hash map.

Giống như vector, hash map lưu trữ dữ liệu trên heap. `HashMap` này có khóa kiểu `String` và giá trị kiểu `i32`. Cũng như vector, hash map có kiểu đồng nhất: Tất cả các khóa phải cùng kiểu, và tất cả các giá trị cũng phải cùng kiểu.

### Truy cập giá trị trong hash map

Chúng ta có thể lấy một giá trị từ hash map bằng cách truyền khóa tương ứng cho phương thức `get`, như minh họa trong Listing 8-21.

<Listing number="8-21" caption="Accessing the score for the Blue team stored in the hash map">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-21/src/main.rs:here}}
```

</Listing>

Ở đây, `score` sẽ có giá trị được liên kết với đội Blue, và kết quả sẽ là `10`. Phương thức `get` trả về một `Option<&V>`; nếu trong hash map không có giá trị cho khóa đó, `get` sẽ trả về `None`. Chương trình này xử lý trường hợp `Option` bằng cách gọi `copied` để lấy một `Option<i32>` thay vì một `Option<&i32>`, rồi dùng `unwrap_or` để đặt `score` thành 0 nếu `scores` không có mục nào cho khóa đó.

Chúng ta có thể lặp qua từng cặp khóa-giá trị trong hash map tương tự như khi làm với vector, bằng vòng lặp `for`:

```rust
{{#rustdoc_include ../listings/ch08-common-collections/no-listing-03-iterate-over-hashmap/src/main.rs:here}}
```

Đoạn mã này sẽ in từng cặp theo thứ tự bất kỳ:

```text
Yellow: 50
Blue: 10
```

<!-- Old headings. Do not remove or links may break. -->

<a id="hash-maps-and-ownership"></a>

### Quản lý quyền sở hữu trong hash map

Với các kiểu triển khai trait `Copy`, chẳng hạn như `i32`, giá trị sẽ được sao chép vào hash map. Với các giá trị sở hữu như `String`, giá trị sẽ được chuyển vào hash map, và hash map sẽ là chủ sở hữu của những giá trị đó, như minh họa trong Listing 8-22.

<Listing number="8-22" caption="Showing that keys and values are owned by the hash map once they’re inserted">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-22/src/main.rs:here}}
```

</Listing>

Chúng ta không thể sử dụng các biến `field_name` và `field_value` sau khi chúng đã được chuyển vào hash map bằng lời gọi `insert`.

Nếu chèn các tham chiếu đến giá trị vào hash map, các giá trị đó sẽ không được chuyển vào hash map. Các giá trị mà tham chiếu trỏ đến phải còn hợp lệ ít nhất trong khoảng thời gian hash map còn hợp lệ. Chúng ta sẽ tìm hiểu thêm về những vấn đề này trong [“Xác thực tham chiếu bằng lifetime”][validating-references-with-lifetimes]<!-- ignore --> ở Chương 10.

### Cập nhật hash map

Mặc dù số lượng cặp khóa-giá trị có thể tăng lên, mỗi khóa duy nhất chỉ có thể liên kết với một giá trị tại một thời điểm (nhưng không phải ngược lại: Ví dụ, cả đội Blue và đội Yellow đều có thể có giá trị `10` được lưu trong hash map `scores`).

Khi muốn thay đổi dữ liệu trong hash map, bạn phải quyết định cách xử lý trường hợp khóa đã được gán giá trị. Bạn có thể thay giá trị cũ bằng giá trị mới và bỏ qua hoàn toàn giá trị cũ. Bạn có thể giữ giá trị cũ và bỏ qua giá trị mới, chỉ thêm giá trị mới nếu khóa _chưa_ có giá trị. Hoặc bạn có thể kết hợp giá trị cũ với giá trị mới. Hãy cùng xem cách thực hiện từng việc!

#### Ghi đè giá trị

Nếu chèn một khóa và giá trị vào hash map, rồi chèn lại chính khóa đó với giá trị khác, giá trị được liên kết với khóa ấy sẽ bị thay thế. Mặc dù đoạn mã trong Listing 8-23 gọi `insert` hai lần, hash map chỉ chứa một cặp khóa-giá trị vì cả hai lần chúng ta đều chèn giá trị cho khóa của đội Blue.

<Listing number="8-23" caption="Replacing a value stored with a particular key">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-23/src/main.rs:here}}
```

</Listing>

Đoạn mã này sẽ in `{"Blue": 25}`. Giá trị ban đầu của `10` đã bị ghi đè.

<!-- Old headings. Do not remove or links may break. -->

<a id="only-inserting-a-value-if-the-key-has-no-value"></a>

#### Chỉ thêm khóa và giá trị nếu khóa chưa tồn tại

Thông thường, bạn sẽ kiểm tra xem một khóa cụ thể đã tồn tại trong hash map cùng với một giá trị hay chưa, rồi thực hiện các thao tác sau: Nếu khóa đã tồn tại trong hash map, hãy giữ nguyên giá trị hiện có; nếu khóa chưa tồn tại, hãy thêm khóa cùng một giá trị cho khóa đó.

Hash map có một API đặc biệt cho việc này, gọi là `entry`, nhận khóa bạn muốn kiểm tra làm tham số. Giá trị trả về của phương thức `entry` là một enum có tên `Entry`, biểu thị một giá trị có thể tồn tại hoặc không. Giả sử chúng ta muốn kiểm tra xem khóa của đội Yellow đã có giá trị liên kết hay chưa. Nếu chưa, chúng ta muốn chèn giá trị `50`, và làm tương tự với đội Blue. Dùng API `entry`, đoạn mã sẽ như trong Listing 8-24.

<Listing number="8-24" caption="Using the `entry` method to only insert if the key does not already have a value">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-24/src/main.rs:here}}
```

</Listing>

Phương thức `or_insert` trên `Entry` được định nghĩa để trả về một tham chiếu có thể thay đổi đến giá trị tương ứng với khóa `Entry` nếu khóa đó tồn tại. Nếu không, phương thức sẽ chèn tham số làm giá trị mới cho khóa này rồi trả về một tham chiếu có thể thay đổi đến giá trị mới. Cách này gọn gàng hơn nhiều so với việc tự viết logic, đồng thời cũng tương thích tốt hơn với borrow checker.

Chạy đoạn mã trong Listing 8-24 sẽ in `{"Yellow": 50, "Blue": 10}`. Lần gọi `entry` đầu tiên sẽ chèn khóa của đội Yellow cùng giá trị `50` vì đội Yellow chưa có giá trị. Lần gọi `entry` thứ hai sẽ không thay đổi hash map, vì đội Blue đã có giá trị `10`.

#### Cập nhật giá trị dựa trên giá trị cũ

Một trường hợp sử dụng hash map phổ biến khác là tra cứu giá trị của một khóa rồi cập nhật giá trị đó dựa trên giá trị cũ. Chẳng hạn, Listing 8-25 cho thấy đoạn mã đếm số lần mỗi từ xuất hiện trong một đoạn văn bản. Chúng ta dùng các từ làm khóa trong hash map và tăng giá trị để theo dõi số lần đã gặp từ đó. Nếu đây là lần đầu tiên gặp một từ, trước tiên chúng ta sẽ chèn giá trị `0`.

<Listing number="8-25" caption="Counting occurrences of words using a hash map that stores words and counts">

```rust
{{#rustdoc_include ../listings/ch08-common-collections/listing-08-25/src/main.rs:here}}
```

</Listing>

Đoạn mã này sẽ in `{"world": 2, "hello": 1, "wonderful": 1}`. Bạn có thể thấy các cặp khóa-giá trị được in theo thứ tự khác: Hãy nhớ lại từ [“Truy cập giá trị trong hash map”][access]<!-- ignore --> rằng việc lặp qua hash map diễn ra theo thứ tự bất kỳ.

Phương thức `split_whitespace` trả về một iterator qua các lát con, được phân tách bằng khoảng trắng, của giá trị trong `text`. Phương thức `or_insert` trả về một tham chiếu có thể thay đổi (`&mut V`) đến giá trị của khóa được chỉ định. Ở đây, chúng ta lưu tham chiếu có thể thay đổi đó trong biến `count`, nên để gán cho giá trị ấy, trước tiên phải giải tham chiếu `count` bằng dấu sao (`*`). Tham chiếu có thể thay đổi sẽ ra khỏi phạm vi ở cuối vòng lặp `for`, vì vậy mọi thay đổi này đều an toàn và được các quy tắc mượn cho phép.

### Hàm băm

Theo mặc định, `HashMap` sử dụng một hàm băm có tên _SipHash_, có thể chống lại các cuộc tấn công từ chối dịch vụ (DoS) nhắm vào hash table[^siphash]<!-- ignore -->. Đây không phải là thuật toán băm nhanh nhất hiện có, nhưng sự đánh đổi hiệu năng để có được bảo mật tốt hơn là xứng đáng. Nếu profiling mã cho thấy hàm băm mặc định quá chậm so với nhu cầu, bạn có thể chuyển sang một hàm khác bằng cách chỉ định một hasher khác. _Hasher_ là một kiểu triển khai trait `BuildHasher`. Chúng ta sẽ tìm hiểu về trait và cách triển khai chúng trong [Chương 10][traits]<!-- ignore -->. Bạn không nhất thiết phải tự viết hasher từ đầu; [crates.io](https://crates.io/)<!-- ignore --> có các thư viện do những người dùng Rust khác chia sẻ, cung cấp các hasher triển khai nhiều thuật toán băm phổ biến.

[^siphash]: [https://en.wikipedia.org/wiki/SipHash](https://en.wikipedia.org/wiki/SipHash)

## Tóm tắt

Vector, chuỗi và hash map cung cấp nhiều chức năng cần thiết cho chương trình khi bạn cần lưu trữ, truy cập và chỉnh sửa dữ liệu. Sau đây là một số bài tập mà giờ đây bạn đã có đủ kiến thức để giải:

1. Cho một danh sách số nguyên, hãy dùng vector để trả về trung vị (giá trị ở vị trí chính giữa khi danh sách đã được sắp xếp) và mode (giá trị xuất hiện nhiều nhất; hash map sẽ hữu ích trong trường hợp này) của danh sách.
1. Chuyển các chuỗi sang Pig Latin. Phụ âm đầu tiên của mỗi từ được chuyển xuống cuối từ, sau đó thêm _ay_, vì vậy _first_ trở thành _irst-fay_. Các từ bắt đầu bằng nguyên âm sẽ được thêm _hay_ vào cuối (_apple_ trở thành _apple-hay_). Hãy lưu ý đến các chi tiết về mã hóa UTF-8!
1. Dùng hash map và vector để tạo giao diện văn bản cho phép người dùng thêm tên nhân viên vào một phòng ban trong công ty; ví dụ: “Add Sally to Engineering” hoặc “Add Amir to Sales.” Sau đó, cho phép người dùng lấy danh sách tất cả mọi người trong một phòng ban hoặc danh sách tất cả mọi người trong công ty theo từng phòng ban, được sắp xếp theo thứ tự bảng chữ cái.

Tài liệu API của thư viện chuẩn mô tả các phương thức của vector, chuỗi và hash map sẽ hữu ích cho những bài tập này!

Chúng ta sắp bắt đầu tìm hiểu các chương trình phức tạp hơn, trong đó các thao tác có thể thất bại, nên đây là thời điểm hoàn hảo để bàn về xử lý lỗi. Tiếp theo, chúng ta sẽ tìm hiểu chủ đề đó!

[validating-references-with-lifetimes]: ch10-03-lifetime-syntax.html#validating-references-with-lifetimes
[access]: #accessing-values-in-a-hash-map
[traits]: ch10-02-traits.html