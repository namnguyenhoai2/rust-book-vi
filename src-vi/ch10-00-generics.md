# Kiểu generic, trait và lifetime

Mọi ngôn ngữ lập trình đều có các công cụ giúp xử lý hiệu quả việc lặp lại các khái niệm. Trong Rust, một công cụ như vậy là _generic_: các đại diện trừu tượng thay cho kiểu cụ thể hoặc các thuộc tính khác. Ta có thể mô tả hành vi của generic hoặc cách chúng liên hệ với các generic khác mà không cần biết khi biên dịch và chạy mã thì chúng sẽ được thay thế bằng gì.

Hàm có thể nhận tham số thuộc một kiểu generic nào đó thay vì kiểu cụ thể như `i32` hoặc `String`, tương tự như cách hàm nhận các tham số có giá trị chưa biết để chạy cùng một đoạn mã trên nhiều giá trị cụ thể. Trên thực tế, ta đã dùng generic ở Chương 6 với `Option<T>`, ở Chương 8 với `Vec<T>` và `HashMap<K, V>`, và ở Chương 9 với `Result<T, E>`. Trong chương này, bạn sẽ tìm hiểu cách định nghĩa các kiểu, hàm và phương thức của riêng mình bằng generic!

Trước tiên, ta sẽ ôn lại cách tách một hàm để giảm việc lặp lại mã. Sau đó, ta sẽ áp dụng kỹ thuật tương tự để tạo một hàm generic từ hai hàm chỉ khác nhau về kiểu của các tham số. Ta cũng sẽ giải thích cách dùng kiểu generic trong định nghĩa struct và enum.

Tiếp theo, bạn sẽ học cách dùng trait để định nghĩa hành vi theo cách tổng quát. Bạn có thể kết hợp trait với kiểu generic để giới hạn kiểu generic chỉ chấp nhận những kiểu có một hành vi nhất định, thay vì chấp nhận bất kỳ kiểu nào.

Cuối cùng, ta sẽ thảo luận về _lifetime_: một dạng generic cung cấp cho compiler thông tin về cách các tham chiếu liên hệ với nhau. Lifetime giúp ta cung cấp cho compiler đủ thông tin về các giá trị được mượn để nó có thể đảm bảo rằng các tham chiếu hợp lệ trong nhiều tình huống hơn so với khi không có sự trợ giúp của ta.

## Loại bỏ mã lặp bằng cách tách hàm

Generic cho phép ta thay thế các kiểu cụ thể bằng một ký hiệu giữ chỗ đại diện cho nhiều kiểu, nhằm loại bỏ mã lặp. Trước khi tìm hiểu cú pháp generic, trước tiên hãy xem cách loại bỏ mã lặp mà không cần dùng kiểu generic: ta sẽ tách một hàm, thay thế các giá trị cụ thể bằng một ký hiệu giữ chỗ đại diện cho nhiều giá trị. Sau đó, ta sẽ áp dụng kỹ thuật tương tự để tách một hàm generic! Khi tìm hiểu cách nhận diện đoạn mã lặp có thể tách thành hàm, bạn sẽ bắt đầu nhận ra những đoạn mã lặp có thể dùng generic.

Ta sẽ bắt đầu với chương trình ngắn trong Liệt kê 10-1, chương trình này tìm số lớn nhất trong một danh sách.

<Listing number="10-1" file-name="src/main.rs" caption="Finding the largest number in a list of numbers">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-01/src/main.rs:here}}
```

</Listing>

Ta lưu một danh sách số nguyên trong biến `number_list` và đặt tham chiếu đến số đầu tiên trong danh sách vào biến có tên `largest`. Sau đó, ta duyệt qua tất cả các số trong danh sách. Nếu số hiện tại lớn hơn số được lưu trong `largest`, ta thay tham chiếu trong biến đó bằng tham chiếu đến số hiện tại. Tuy nhiên, nếu số hiện tại nhỏ hơn hoặc bằng số lớn nhất đã gặp cho đến lúc đó, biến này không thay đổi và mã tiếp tục xét số tiếp theo trong danh sách. Sau khi xét tất cả các số trong danh sách, `largest` sẽ tham chiếu đến số lớn nhất, trong trường hợp này là 100.

Giờ đây, ta được giao nhiệm vụ tìm số lớn nhất trong hai danh sách số khác nhau. Để làm vậy, ta có thể sao chép mã trong Liệt kê 10-1 và dùng cùng một logic ở hai vị trí khác nhau trong chương trình, như minh họa trong Liệt kê 10-2.

<Listing number="10-2" file-name="src/main.rs" caption="Code to find the largest number in *two* lists of numbers">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-02/src/main.rs}}
```

</Listing>

Mặc dù đoạn mã này hoạt động, việc sao chép mã rất tẻ nhạt và dễ gây lỗi. Ta cũng phải nhớ cập nhật mã ở nhiều nơi khi muốn thay đổi.

Để loại bỏ phần mã lặp này, ta sẽ tạo một phép trừu tượng bằng cách định nghĩa một hàm hoạt động trên bất kỳ danh sách số nguyên nào được truyền vào làm tham số. Giải pháp này giúp mã rõ ràng hơn và cho phép ta diễn đạt một cách trừu tượng khái niệm tìm số lớn nhất trong một danh sách.

Trong Liệt kê 10-3, ta tách đoạn mã tìm số lớn nhất thành một hàm có tên `largest`. Sau đó, ta gọi hàm này để tìm số lớn nhất trong hai danh sách ở Liệt kê 10-2. Ta cũng có thể dùng hàm này với bất kỳ danh sách giá trị `i32` nào khác mà sau này ta có.

<Listing number="10-3" file-name="src/main.rs" caption="Abstracted code to find the largest number in two lists">

```rust
{{#rustdoc_include ../listings/ch10-generic-types-traits-and-lifetimes/listing-10-03/src/main.rs:here}}
```

</Listing>

Hàm `largest` có một tham số tên là `list`, đại diện cho bất kỳ slice cụ thể nào gồm các giá trị `i32` mà ta có thể truyền vào hàm. Vì vậy, khi gọi hàm, mã sẽ chạy trên các giá trị cụ thể mà ta truyền vào.

Tóm lại, sau đây là các bước ta đã thực hiện để chuyển mã từ Liệt kê 10-2 sang Liệt kê 10-3:

1. Xác định đoạn mã bị lặp.
1. Tách đoạn mã lặp vào phần thân hàm, rồi chỉ rõ đầu vào và giá trị trả về của đoạn mã đó trong chữ ký hàm.
1. Cập nhật hai đoạn mã bị lặp để thay bằng lời gọi hàm.

Tiếp theo, ta sẽ áp dụng những bước tương tự với generic để giảm mã lặp. Tương tự như cách phần thân hàm có thể hoạt động trên một `list` trừu tượng thay vì các giá trị cụ thể, generic cho phép mã hoạt động trên các kiểu trừu tượng.

Ví dụ, giả sử ta có hai hàm: một hàm tìm phần tử lớn nhất trong một slice gồm các giá trị `i32`, và một hàm tìm phần tử lớn nhất trong một slice gồm các giá trị `char`. Làm thế nào để loại bỏ phần mã lặp đó? Hãy cùng tìm hiểu!