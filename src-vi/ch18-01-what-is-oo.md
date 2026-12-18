## Đặc điểm của ngôn ngữ hướng đối tượng

Trong cộng đồng lập trình, chưa có sự thống nhất về những tính năng mà một ngôn ngữ phải có để được xem là hướng đối tượng. Rust chịu ảnh hưởng của nhiều mô hình lập trình, trong đó có OOP; chẳng hạn, ở Chương 13, chúng ta đã tìm hiểu các tính năng có nguồn gốc từ lập trình hàm. Có thể nói rằng các ngôn ngữ OOP có chung một số đặc điểm nhất định—cụ thể là đối tượng, tính đóng gói và tính kế thừa. Hãy cùng tìm hiểu ý nghĩa của từng đặc điểm này và xem Rust có hỗ trợ chúng hay không.

### Đối tượng chứa dữ liệu và hành vi

Cuốn sách _Design Patterns: Elements of Reusable Object-Oriented Software_ của Erich Gamma, Richard Helm, Ralph Johnson và John Vlissides (Addison-Wesley, 1994), thường được gọi thân mật là cuốn sách _Gang of Four_, là tuyển tập các mẫu thiết kế hướng đối tượng. Cuốn sách định nghĩa OOP như sau:

> Các chương trình hướng đối tượng được tạo thành từ những đối tượng. Một **đối tượng** gói gọn cả dữ liệu lẫn các thủ tục thao tác trên dữ liệu đó. Các thủ tục này thường được gọi là **phương thức** hoặc **thao tác**.

Theo định nghĩa này, Rust là ngôn ngữ hướng đối tượng: Struct và enum chứa dữ liệu, còn các khối `impl` cung cấp phương thức cho struct và enum. Dù struct và enum có phương thức không được _gọi là_ đối tượng, chúng vẫn cung cấp chức năng tương tự, theo định nghĩa về đối tượng của Gang of Four.

### Tính đóng gói che giấu chi tiết triển khai

Một khía cạnh khác thường gắn liền với OOP là ý tưởng về _tính đóng gói_, nghĩa là mã sử dụng một đối tượng không thể truy cập các chi tiết triển khai của đối tượng đó. Vì vậy, cách duy nhất để tương tác với đối tượng là thông qua API công khai của nó; mã sử dụng đối tượng không nên có khả năng can thiệp vào phần bên trong và trực tiếp thay đổi dữ liệu hoặc hành vi. Nhờ đó, lập trình viên có thể thay đổi và tái cấu trúc phần bên trong của đối tượng mà không cần sửa đổi mã sử dụng đối tượng đó.

Ở Chương 7, chúng ta đã thảo luận cách kiểm soát tính đóng gói: Có thể dùng từ khóa `pub` để quyết định những module, kiểu, hàm và phương thức nào trong mã nên được công khai; theo mặc định, mọi thứ khác đều là riêng tư. Chẳng hạn, chúng ta có thể định nghĩa một struct `AveragedCollection` có một trường chứa vector các giá trị `i32`. Struct này cũng có thể có một trường chứa giá trị trung bình của các giá trị trong vector, nhờ đó không cần tính lại giá trị trung bình mỗi khi có người cần đến. Nói cách khác, `AveragedCollection` sẽ lưu vào bộ nhớ đệm giá trị trung bình đã tính cho chúng ta. Listing 18-1 định nghĩa struct `AveragedCollection`.

<Listing number="18-1" file-name="src/lib.rs" caption="An `AveragedCollection` struct that maintains a list of integers and the average of the items in the collection">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-01/src/lib.rs}}
```

</Listing>

Struct được đánh dấu là `pub` để mã khác có thể sử dụng, nhưng các trường bên trong struct vẫn là riêng tư. Điều này rất quan trọng trong trường hợp này vì chúng ta muốn đảm bảo rằng mỗi khi có giá trị được thêm vào hoặc xóa khỏi danh sách, giá trị trung bình cũng được cập nhật. Chúng ta làm điều này bằng cách triển khai các phương thức `add`, `remove` và `average` trên struct, như minh họa trong Listing 18-2.

<Listing number="18-2" file-name="src/lib.rs" caption="Implementations of the public methods `add`, `remove`, and `average` on `AveragedCollection`">

```rust,noplayground
{{#rustdoc_include ../listings/ch18-oop/listing-18-02/src/lib.rs:here}}
```

</Listing>

Các phương thức công khai `add`, `remove` và `average` là những cách duy nhất để truy cập hoặc sửa đổi dữ liệu trong một thực thể của `AveragedCollection`. Khi một phần tử được thêm vào `list` bằng phương thức `add` hoặc bị xóa bằng phương thức `remove`, phần triển khai của mỗi phương thức sẽ gọi phương thức riêng tư `update_average` để xử lý việc cập nhật cả trường `average`.

Chúng ta để các trường `list` và `average` ở trạng thái riêng tư để mã bên ngoài không thể trực tiếp thêm hoặc xóa phần tử khỏi trường `list`; nếu không, trường `average` có thể bị mất đồng bộ khi `list` thay đổi. Phương thức `average` trả về giá trị trong trường `average`, cho phép mã bên ngoài đọc `average` nhưng không sửa đổi nó.

Vì đã đóng gói các chi tiết triển khai của struct `AveragedCollection`, nên sau này chúng ta có thể dễ dàng thay đổi một số khía cạnh, chẳng hạn như cấu trúc dữ liệu. Ví dụ, chúng ta có thể dùng `HashSet<i32>` thay cho `Vec<i32>` cho trường `list`. Miễn là chữ ký của các phương thức công khai `add`, `remove` và `average` vẫn giữ nguyên, mã sử dụng `AveragedCollection` sẽ không cần thay đổi. Nếu thay vào đó, chúng ta công khai `list`, thì chưa chắc điều này còn đúng: `HashSet<i32>` và `Vec<i32>` có các phương thức thêm và xóa phần tử khác nhau, nên mã bên ngoài có thể sẽ phải thay đổi nếu trực tiếp thao tác với `list`.

Nếu tính đóng gói là yêu cầu bắt buộc để một ngôn ngữ được xem là hướng đối tượng, thì Rust đáp ứng yêu cầu đó. Việc có thể chọn dùng `pub` hay không cho các phần khác nhau của mã cho phép đóng gói các chi tiết triển khai.

### Tính kế thừa trong hệ thống kiểu và chia sẻ mã

_Tính kế thừa_ là cơ chế cho phép một đối tượng kế thừa các thành phần từ định nghĩa của một đối tượng khác, nhờ đó có được dữ liệu và hành vi của đối tượng cha mà không cần định nghĩa lại chúng.

Nếu một ngôn ngữ phải có tính kế thừa mới được xem là hướng đối tượng, thì Rust không phải là ngôn ngữ như vậy. Không có cách nào định nghĩa một struct kế thừa các trường và phần triển khai phương thức của struct cha mà không dùng macro.

Tuy nhiên, nếu bạn đã quen đưa tính kế thừa vào bộ công cụ lập trình của mình, thì tùy vào lý do ban đầu khiến bạn muốn dùng tính kế thừa, bạn có thể sử dụng các giải pháp khác trong Rust.

Có hai lý do chính để chọn tính kế thừa. Một là để tái sử dụng mã: Bạn có thể triển khai một hành vi cụ thể cho một kiểu, rồi dùng tính kế thừa để tái sử dụng phần triển khai đó cho một kiểu khác. Trong mã Rust, bạn có thể làm điều này ở mức độ hạn chế bằng cách dùng các phần triển khai phương thức mặc định của trait. Bạn đã thấy cách này trong Listing 10-14, khi chúng ta thêm phần triển khai mặc định cho phương thức `summarize` trên trait `Summary`. Bất kỳ kiểu nào triển khai trait `Summary` đều có thể dùng phương thức `summarize` mà không cần thêm mã nào khác. Cách này tương tự như khi một lớp cha có phần triển khai của một phương thức và lớp con kế thừa cũng có phần triển khai của phương thức đó. Khi triển khai trait `Summary`, chúng ta cũng có thể ghi đè phần triển khai mặc định của phương thức `summarize`, tương tự như lớp con ghi đè phần triển khai của một phương thức được kế thừa từ lớp cha.

Lý do còn lại để dùng tính kế thừa liên quan đến hệ thống kiểu: cho phép kiểu con được dùng ở cùng những nơi với kiểu cha. Điều này còn được gọi là _tính đa hình_ (polymorphism), nghĩa là bạn có thể thay thế các đối tượng cho nhau trong lúc chạy nếu chúng có chung một số đặc điểm nhất định.

> ### Tính đa hình
>
> Với nhiều người, tính đa hình đồng nghĩa với tính kế thừa. Nhưng thực ra, đây là một khái niệm tổng quát hơn, chỉ mã có thể làm việc với dữ liệu thuộc nhiều kiểu khác nhau. Trong trường hợp kế thừa, các kiểu đó thường là lớp con.
>
> Thay vào đó, Rust dùng generics để trừu tượng hóa các kiểu có thể có khác nhau và dùng các ràng buộc trait để đặt ra điều kiện về những gì các kiểu đó phải cung cấp. Cách này đôi khi được gọi là _đa hình tham số có giới hạn_ (bounded parametric polymorphism).

Rust chọn một tập hợp đánh đổi khác khi không cung cấp tính kế thừa. Tính kế thừa thường có nguy cơ chia sẻ nhiều mã hơn mức cần thiết. Lớp con không phải lúc nào cũng nên chia sẻ mọi đặc điểm của lớp cha, nhưng tính kế thừa sẽ khiến chúng chia sẻ như vậy. Điều này có thể làm cho thiết kế chương trình kém linh hoạt hơn. Nó cũng tạo ra khả năng gọi các phương thức trên lớp con mà không hợp lý hoặc gây lỗi vì các phương thức đó không áp dụng cho lớp con. Ngoài ra, một số ngôn ngữ chỉ cho phép _kế thừa đơn_ (nghĩa là một lớp con chỉ có thể kế thừa từ một lớp), càng hạn chế tính linh hoạt trong thiết kế chương trình.

Vì những lý do này, Rust chọn cách tiếp cận khác: dùng trait object thay vì tính kế thừa để đạt được tính đa hình lúc chạy. Hãy cùng tìm hiểu cách trait object hoạt động.