## Xử lý một loạt mục bằng iterator

Mẫu iterator cho phép bạn lần lượt thực hiện một tác vụ trên một chuỗi các mục. Iterator chịu trách nhiệm xử lý logic lặp qua từng mục và xác định khi nào chuỗi đã kết thúc. Khi sử dụng iterator, bạn không cần tự triển khai lại logic đó.

Trong Rust, iterator là _lazy_, nghĩa là chúng không có tác dụng gì cho đến khi bạn gọi các phương thức tiêu thụ iterator để dùng hết nó. Ví dụ, mã trong Listing 13-10 tạo một iterator trên các mục trong vector `v1` bằng cách gọi phương thức `iter` được định nghĩa trên `Vec<T>`. Bản thân đoạn mã này không làm được điều gì hữu ích.

<Listing number="13-10" file-name="src/main.rs" caption="Creating an iterator">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-10/src/main.rs:here}}
```

</Listing>

Iterator được lưu trong biến `v1_iter`. Sau khi tạo iterator, chúng ta có thể sử dụng nó theo nhiều cách. Trong Listing 3-5, chúng ta lặp qua một mảng bằng vòng lặp `for` để thực thi một số mã trên từng mục của mảng. Bên dưới, thao tác này ngầm tạo rồi tiêu thụ một iterator, nhưng đến tận bây giờ chúng ta mới tìm hiểu chính xác cách nó hoạt động.

Trong ví dụ ở Listing 13-11, chúng ta tách riêng việc tạo iterator và việc sử dụng iterator trong vòng lặp `for`. Khi vòng lặp `for` được gọi với iterator trong `v1_iter`, mỗi phần tử trong iterator được sử dụng trong một lượt lặp, và giá trị của từng phần tử được in ra.

<Listing number="13-11" file-name="src/main.rs" caption="Using an iterator in a `for` loop">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-11/src/main.rs:here}}
```

</Listing>

Trong các ngôn ngữ không cung cấp iterator trong thư viện chuẩn, có lẽ bạn sẽ viết chức năng tương tự bằng cách khởi tạo một biến có giá trị chỉ mục 0, dùng biến đó để truy cập vector và lấy một giá trị, rồi tăng giá trị biến trong một vòng lặp cho đến khi đạt tổng số mục trong vector.

Iterator xử lý toàn bộ logic đó thay bạn, giúp giảm bớt lượng mã lặp đi lặp lại mà bạn có thể vô tình viết sai. Iterator cho phép bạn linh hoạt sử dụng cùng một logic với nhiều loại chuỗi khác nhau, chứ không chỉ các cấu trúc dữ liệu có thể truy cập bằng chỉ mục như vector. Hãy cùng tìm hiểu cách iterator làm được điều đó.

### Trait `Iterator` và phương thức `next`

Tất cả iterator đều triển khai một trait có tên là `Iterator`, được định nghĩa trong thư viện chuẩn. Định nghĩa của trait này như sau:

```rust
pub trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;

    // methods with default implementations elided
}
```

Hãy chú ý định nghĩa này sử dụng một số cú pháp mới: `type Item` và `Self::Item`, dùng để định nghĩa một kiểu liên kết (associated type) trong trait này. Chúng ta sẽ tìm hiểu sâu về kiểu liên kết ở Chapter 20. Hiện tại, bạn chỉ cần biết rằng đoạn mã này cho biết việc triển khai trait `Iterator` đòi hỏi bạn cũng phải định nghĩa một kiểu `Item`, và kiểu `Item` này được dùng trong kiểu trả về của phương thức `next`. Nói cách khác, kiểu `Item` sẽ là kiểu được iterator trả về.

Trait `Iterator` chỉ yêu cầu bên triển khai định nghĩa một phương thức: phương thức `next`, trả về từng mục của iterator một, được bọc trong `Some`, và trả về `None` khi quá trình lặp kết thúc.

Chúng ta có thể gọi trực tiếp phương thức `next` trên iterator; Listing 13-12 minh họa các giá trị được trả về qua nhiều lần gọi `next` trên iterator được tạo từ vector.

<Listing number="13-12" file-name="src/lib.rs" caption="Calling the `next` method on an iterator">

```rust,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-12/src/lib.rs:here}}
```

</Listing>

Lưu ý rằng chúng ta cần khai báo `v1_iter` là mutable: Việc gọi phương thức `next` trên iterator sẽ thay đổi trạng thái nội bộ mà iterator sử dụng để theo dõi vị trí hiện tại trong chuỗi. Nói cách khác, đoạn mã này _tiêu thụ_ iterator, tức là dùng hết iterator. Mỗi lần gọi `next` sẽ lấy đi một mục khỏi iterator. Chúng ta không cần khai báo `v1_iter` là mutable khi dùng vòng lặp `for`, vì vòng lặp nhận quyền sở hữu `v1_iter` và ngầm khai báo nó là mutable.

Cũng lưu ý rằng các giá trị nhận được từ những lần gọi `next` là các tham chiếu bất biến đến những giá trị trong vector. Phương thức `iter` tạo ra một iterator trên các tham chiếu bất biến. Nếu muốn tạo một iterator nhận quyền sở hữu `v1` và trả về các giá trị thuộc sở hữu của iterator, chúng ta có thể gọi `into_iter` thay vì `iter`. Tương tự, nếu muốn lặp qua các tham chiếu mutable, chúng ta có thể gọi `iter_mut` thay vì `iter`.

### Các phương thức tiêu thụ iterator

Trait `Iterator` có nhiều phương thức khác nhau được thư viện chuẩn cung cấp phần triển khai mặc định; bạn có thể tìm hiểu các phương thức này trong tài liệu API thư viện chuẩn của trait `Iterator`. Một số phương thức gọi phương thức `next` trong phần định nghĩa, đó là lý do bạn phải triển khai phương thức `next` khi triển khai trait `Iterator`.

Các phương thức gọi `next` được gọi là _adapter tiêu thụ_ (consuming adapter), vì việc gọi chúng sẽ dùng hết iterator. Một ví dụ là phương thức `sum`, nhận quyền sở hữu iterator và lặp qua các mục bằng cách gọi lặp lại `next`, qua đó tiêu thụ iterator. Trong quá trình lặp, phương thức cộng mỗi mục vào một tổng tích lũy và trả về tổng khi quá trình lặp hoàn tất. Listing 13-13 có một bài kiểm tra minh họa cách sử dụng phương thức `sum`.

<Listing number="13-13" file-name="src/lib.rs" caption="Calling the `sum` method to get the total of all items in the iterator">

```rust,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-13/src/lib.rs:here}}
```

</Listing>

Chúng ta không thể sử dụng `v1_iter` sau khi gọi `sum`, vì `sum` nhận quyền sở hữu iterator mà chúng ta gọi nó trên đó.

### Các phương thức tạo ra iterator khác

_Adapter iterator_ là các phương thức được định nghĩa trên trait `Iterator` nhưng không tiêu thụ iterator. Thay vào đó, chúng tạo ra iterator khác bằng cách thay đổi một khía cạnh nào đó của iterator ban đầu.

Listing 13-14 cho thấy ví dụ gọi phương thức adapter iterator `map`, nhận một closure để gọi trên mỗi mục trong quá trình lặp. Phương thức `map` trả về iterator mới tạo ra các mục đã được biến đổi. Closure ở đây tạo một iterator mới, trong đó mỗi mục lấy từ vector sẽ được tăng thêm 1.

<Listing number="13-14" file-name="src/main.rs" caption="Calling the iterator adapter `map` to create a new iterator">

```rust,not_desired_behavior
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-14/src/main.rs:here}}
```

</Listing>

Tuy nhiên, đoạn mã này tạo ra một cảnh báo:

```console
{{#include ../listings/ch13-functional-features/listing-13-14/output.txt}}
```

Đoạn mã trong Listing 13-14 không làm gì cả; closure chúng ta chỉ định chưa bao giờ được gọi. Cảnh báo nhắc chúng ta về lý do: Adapter iterator là lazy, nên chúng ta cần tiêu thụ iterator ở đây.

Để khắc phục cảnh báo này và tiêu thụ iterator, chúng ta sẽ dùng phương thức `collect`, mà chúng ta đã sử dụng với `env::args` trong Listing 12-1. Phương thức này tiêu thụ iterator và thu thập các giá trị thu được vào một kiểu dữ liệu tập hợp.

Trong Listing 13-15, chúng ta thu thập vào một vector kết quả của việc lặp qua iterator được trả về từ lời gọi `map`. Vector này sẽ chứa từng mục trong vector ban đầu sau khi được tăng thêm 1.

<Listing number="13-15" file-name="src/main.rs" caption="Calling the `map` method to create a new iterator, and then calling the `collect` method to consume the new iterator and create a vector">

```rust
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-15/src/main.rs:here}}
```

</Listing>

Vì `map` nhận một closure, chúng ta có thể chỉ định bất kỳ thao tác nào muốn thực hiện trên từng mục. Đây là ví dụ tuyệt vời cho thấy closure giúp bạn tùy chỉnh một số hành vi trong khi tái sử dụng hành vi lặp do trait `Iterator` cung cấp.

Bạn có thể nối chuỗi nhiều lời gọi adapter iterator để thực hiện các thao tác phức tạp theo cách dễ đọc. Tuy nhiên, vì tất cả iterator đều là lazy, bạn phải gọi một trong các phương thức adapter tiêu thụ để nhận được kết quả từ những lời gọi adapter iterator.

<!-- Các tiêu đề cũ. Không xóa, nếu không liên kết có thể bị hỏng. -->

<a id="using-closures-that-capture-their-environment"></a>

### Closure capture môi trường của chúng

Nhiều adapter iterator nhận closure làm đối số, và những closure chúng ta thường chỉ định làm đối số cho adapter iterator sẽ là closure capture môi trường của chúng.

Trong ví dụ này, chúng ta sẽ dùng phương thức `filter`, vốn nhận một closure. Closure nhận một mục từ iterator và trả về `bool`. Nếu closure trả về `true`, giá trị đó sẽ được đưa vào iterator do `filter` tạo ra. Nếu closure trả về `false`, giá trị đó sẽ không được đưa vào.

Trong Listing 13-16, chúng ta dùng `filter` với một closure capture biến `shoe_size` từ môi trường của nó để lặp qua một tập hợp các thực thể struct `Shoe`. Phương thức này chỉ trả về những chiếc giày có kích cỡ được chỉ định.

<Listing number="13-16" file-name="src/lib.rs" caption="Using the `filter` method with a closure that captures `shoe_size`">

```rust,noplayground
{{#rustdoc_include ../listings/ch13-functional-features/listing-13-16/src/lib.rs}}
```

</Listing>

Hàm `shoes_in_size` nhận một vector giày và kích cỡ giày làm tham số. Hàm trả về một vector chỉ chứa những chiếc giày có kích cỡ được chỉ định.

Trong phần thân của `shoes_in_size`, chúng ta gọi `into_iter` để tạo một iterator nhận quyền sở hữu vector. Sau đó, chúng ta gọi `filter` để chuyển đổi iterator đó thành một iterator mới chỉ chứa các phần tử mà closure trả về `true`.

Closure capture tham số `shoe_size` từ môi trường và so sánh giá trị này với kích cỡ của từng chiếc giày, chỉ giữ lại những chiếc có kích cỡ được chỉ định. Cuối cùng, việc gọi `collect` thu thập các giá trị do iterator đã chuyển đổi trả về vào một vector, rồi hàm trả về vector đó.

Bài kiểm tra cho thấy khi gọi `shoes_in_size`, chúng ta chỉ nhận lại những chiếc giày có kích cỡ trùng với giá trị đã chỉ định.