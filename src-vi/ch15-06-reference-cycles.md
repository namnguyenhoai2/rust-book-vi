## Chu trình tham chiếu có thể gây rò rỉ bộ nhớ

Các bảo đảm an toàn bộ nhớ của Rust khiến việc vô tình tạo ra vùng nhớ không bao giờ được giải phóng (được gọi là _rò rỉ bộ nhớ_ (memory leak)) trở nên khó khăn, nhưng không phải là không thể. Ngăn chặn hoàn toàn rò rỉ bộ nhớ không nằm trong các bảo đảm của Rust, nghĩa là rò rỉ bộ nhớ vẫn an toàn về bộ nhớ trong Rust. Ta có thể thấy Rust cho phép rò rỉ bộ nhớ bằng cách dùng `Rc<T>` và `RefCell<T>`: Ta có thể tạo các tham chiếu mà trong đó các phần tử tham chiếu lẫn nhau theo một chu trình. Điều này gây rò rỉ bộ nhớ vì số lượng tham chiếu của mỗi phần tử trong chu trình sẽ không bao giờ bằng 0, nên các giá trị sẽ không bao giờ bị hủy.

### Tạo chu trình tham chiếu

Hãy xem chu trình tham chiếu có thể hình thành như thế nào và cách ngăn chặn, bắt đầu bằng định nghĩa enum `List` và phương thức `tail` trong Listing 15-25.

<Listing number="15-25" file-name="src/main.rs" caption="A cons list definition that holds a `RefCell<T>` so that we can modify what a `Cons` variant is referring to">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-25/src/main.rs:here}}
```

</Listing>

Ta đang dùng một biến thể khác của định nghĩa `List` trong Listing 15-5. Phần tử thứ hai trong biến thể `Cons` hiện là `RefCell<Rc<List>>`, nghĩa là thay vì có thể sửa đổi giá trị `i32` như trong Listing 15-24, ta muốn sửa đổi giá trị `List` mà biến thể `Cons` trỏ đến. Ta cũng thêm phương thức `tail` để tiện truy cập phần tử thứ hai khi có biến thể `Cons`.

Trong Listing 15-26, ta thêm hàm `main` sử dụng các định nghĩa trong Listing 15-25. Đoạn mã này tạo một danh sách trong `a` và một danh sách trong `b` trỏ đến danh sách trong `a`. Sau đó, ta sửa đổi danh sách trong `a` để nó trỏ đến `b`, tạo thành một chu trình tham chiếu. Trong quá trình này, có các câu lệnh `println!` để cho thấy số lượng tham chiếu ở những thời điểm khác nhau.

<Listing number="15-26" file-name="src/main.rs" caption="Creating a reference cycle of two `List` values pointing to each other">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-26/src/main.rs:here}}
```

</Listing>

Ta tạo một thực thể `Rc<List>` chứa giá trị `List` trong biến `a`, với danh sách ban đầu là `5, Nil`. Sau đó, ta tạo một thực thể `Rc<List>` chứa một giá trị `List` khác trong biến `b`. Thực thể này chứa giá trị `10` và trỏ đến danh sách trong `a`.

Ta sửa đổi `a` để nó trỏ đến `b` thay vì `Nil`, qua đó tạo thành một chu trình. Ta làm vậy bằng cách dùng phương thức `tail` để lấy tham chiếu đến `RefCell<Rc<List>>` trong `a`, rồi lưu tham chiếu đó vào biến `link`. Sau đó, ta dùng phương thức `borrow_mut` trên `RefCell<Rc<List>>` để đổi giá trị bên trong từ một `Rc<List>` chứa giá trị `Nil` thành `Rc<List>` trong `b`.

Khi chạy đoạn mã này, tạm thời vẫn chú thích dòng `println!` cuối cùng, ta sẽ nhận được kết quả sau:

```console
{{#include ../listings/ch15-smart-pointers/listing-15-26/output.txt}}
```

Sau khi đổi danh sách trong `a` để nó trỏ đến `b`, số lượng tham chiếu của các thực thể `Rc<List>` trong cả `a` và `b` đều là 2. Khi kết thúc `main`, Rust hủy biến `b`, làm giảm số lượng tham chiếu của thực thể `b` `Rc<List>` từ 2 xuống 1. Bộ nhớ trên heap mà `Rc<List>` đang giữ sẽ không bị giải phóng ở thời điểm này vì số lượng tham chiếu là 1, không phải 0. Tiếp theo, Rust hủy `a`, cũng làm giảm số lượng tham chiếu của thực thể `a` `Rc<List>` từ 2 xuống 1. Bộ nhớ của thực thể này cũng không thể được giải phóng vì thực thể `Rc<List>` còn lại vẫn tham chiếu đến nó. Bộ nhớ cấp phát cho danh sách sẽ không bao giờ được thu hồi. Để minh họa chu trình tham chiếu này, ta đã tạo sơ đồ trong Figure 15-4.

<img alt="A rectangle labeled 'a' that points to a rectangle containing the integer 5. A rectangle labeled 'b' that points to a rectangle containing the integer 10. The rectangle containing 5 points to the rectangle containing 10, and the rectangle containing 10 points back to the rectangle containing 5, creating a cycle." src="img/trpl15-04.svg" class="center" />

<span class="caption">Figure 15-4: Chu trình tham chiếu giữa các danh sách `a` và `b`, mỗi danh sách trỏ đến danh sách còn lại</span>

Nếu bỏ chú thích dòng `println!` cuối cùng rồi chạy chương trình, Rust sẽ cố in chu trình này, trong đó `a` trỏ đến `b`, rồi trỏ đến `a`, cứ thế tiếp diễn cho đến khi tràn stack.

So với một chương trình thực tế, hậu quả của việc tạo chu trình tham chiếu trong ví dụ này không quá nghiêm trọng: Ngay sau khi tạo chu trình tham chiếu, chương trình kết thúc. Tuy nhiên, nếu một chương trình phức tạp hơn cấp phát nhiều bộ nhớ trong một chu trình và giữ lại bộ nhớ đó trong thời gian dài, chương trình sẽ dùng nhiều bộ nhớ hơn mức cần thiết, thậm chí có thể làm hệ thống quá tải và cạn bộ nhớ khả dụng.

Không dễ tạo ra chu trình tham chiếu, nhưng điều đó không phải là không thể. Nếu bạn có các giá trị `RefCell<T>` chứa các giá trị `Rc<T>` hoặc những tổ hợp lồng nhau tương tự giữa các kiểu có tính khả biến nội tại và đếm tham chiếu, bạn phải đảm bảo không tạo chu trình; không thể trông cậy vào Rust để phát hiện chúng. Việc tạo chu trình tham chiếu là một lỗi logic trong chương trình. Bạn nên giảm thiểu nguy cơ này bằng các bài kiểm thử tự động, đánh giá mã và những thực hành phát triển phần mềm khác.

Một cách khác để tránh chu trình tham chiếu là sắp xếp lại cấu trúc dữ liệu sao cho một số tham chiếu thể hiện quyền sở hữu, còn một số thì không. Nhờ vậy, bạn có thể có các chu trình gồm một số quan hệ sở hữu và một số quan hệ không sở hữu; chỉ các quan hệ sở hữu mới ảnh hưởng đến việc một giá trị có thể bị hủy hay không. Trong Listing 15-25, ta luôn muốn các biến thể `Cons` sở hữu danh sách của mình, nên không thể sắp xếp lại cấu trúc dữ liệu. Hãy xem ví dụ về đồ thị gồm các nút cha và nút con để biết khi nào quan hệ không sở hữu là cách phù hợp để ngăn chu trình tham chiếu.

<!-- Old headings. Do not remove or links may break. -->

<a id="preventing-reference-cycles-turning-an-rct-into-a-weakt"></a>

### Ngăn chu trình tham chiếu bằng `Weak<T>`

Cho đến nay, ta đã chứng minh rằng việc gọi `Rc::clone` làm tăng `strong_count` của một thực thể `Rc<T>`, và một thực thể `Rc<T>` chỉ được dọn dẹp nếu `strong_count` của nó bằng 0. Bạn cũng có thể tạo một tham chiếu yếu đến giá trị bên trong thực thể `Rc<T>` bằng cách gọi `Rc::downgrade` và truyền vào một tham chiếu đến `Rc<T>`. *Tham chiếu mạnh* là cách bạn chia sẻ quyền sở hữu một thực thể `Rc<T>`. *Tham chiếu yếu* không thể hiện quan hệ sở hữu, và số lượng tham chiếu yếu không ảnh hưởng đến thời điểm một thực thể `Rc<T>` được dọn dẹp. Chúng không gây ra chu trình tham chiếu, vì mọi chu trình có chứa một số tham chiếu yếu sẽ bị phá vỡ khi số lượng tham chiếu mạnh của các giá trị liên quan bằng 0.

Khi gọi `Rc::downgrade`, bạn nhận được một smart pointer có kiểu `Weak<T>`. Thay vì tăng `strong_count` trong thực thể `Rc<T>` thêm 1, việc gọi `Rc::downgrade` sẽ tăng `weak_count` thêm 1. Kiểu `Rc<T>` dùng `weak_count` để theo dõi số lượng tham chiếu `Weak<T>`, tương tự như `strong_count`. Điểm khác biệt là `weak_count` không cần bằng 0 thì thực thể `Rc<T>` mới được dọn dẹp.

Vì giá trị mà `Weak<T>` tham chiếu có thể đã bị hủy, trước khi làm bất cứ điều gì với giá trị mà `Weak<T>` trỏ đến, bạn phải đảm bảo rằng giá trị đó vẫn còn tồn tại. Hãy làm việc này bằng cách gọi phương thức `upgrade` trên một thực thể `Weak<T>`; phương thức này sẽ trả về một `Option<Rc<T>>`. Bạn sẽ nhận được kết quả `Some` nếu giá trị `Rc<T>` chưa bị hủy, và kết quả `None` nếu giá trị `Rc<T>` đã bị hủy. Vì `upgrade` trả về một `Option<Rc<T>>`, Rust sẽ đảm bảo trường hợp `Some` và trường hợp `None` đều được xử lý, nhờ đó sẽ không có con trỏ không hợp lệ.

Ví dụ, thay vì dùng một danh sách mà mỗi phần tử chỉ biết phần tử tiếp theo, ta sẽ tạo một cây mà mỗi phần tử biết cả các phần tử con _lẫn_ phần tử cha.

<!-- Old headings. Do not remove or links may break. -->

<a id="creating-a-tree-data-structure-a-node-with-child-nodes"></a>

#### Tạo cấu trúc dữ liệu dạng cây

Để bắt đầu, ta sẽ xây dựng một cây có các nút biết về những nút con của chúng. Ta sẽ tạo một struct tên là `Node`, chứa giá trị `i32` của riêng nó cùng với các tham chiếu đến những giá trị `Node` con:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-27/src/main.rs:here}}
```

Ta muốn một `Node` sở hữu các nút con của nó, đồng thời chia sẻ quyền sở hữu đó với các biến để có thể truy cập trực tiếp vào từng `Node` trong cây. Để làm vậy, ta định nghĩa các phần tử `Vec<T>` là những giá trị có kiểu `Rc<Node>`. Ta cũng muốn thay đổi nút nào là con của một nút khác, nên ta bọc `Vec<Rc<Node>>` trong `children` bằng một `RefCell<T>`.

Tiếp theo, ta sẽ dùng định nghĩa struct để tạo một thực thể `Node` tên là `leaf`, có giá trị `3` và không có nút con; cùng một thực thể khác tên là `branch`, có giá trị `5` và `leaf` là một trong các nút con của nó, như minh họa trong Listing 15-27.

<Listing number="15-27" file-name="src/main.rs" caption="Creating a `leaf` node with no children and a `branch` node with `leaf` as one of its children">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-27/src/main.rs:there}}
```

</Listing>

Chúng ta clone `Rc<Node>` trong `leaf` và lưu bản clone đó vào `branch`, nghĩa là
`Node` trong `leaf` giờ có hai chủ sở hữu: `leaf` và `branch`. Chúng ta có thể đi từ
`branch` đến `leaf` thông qua `branch.children`, nhưng không có cách nào đi từ
`leaf` đến `branch`. Nguyên nhân là `leaf` không có tham chiếu đến `branch` và
không biết chúng có liên quan với nhau. Chúng ta muốn `leaf` biết rằng `branch` là
nút cha của nó. Tiếp theo, chúng ta sẽ làm điều đó.

#### Thêm tham chiếu từ nút con đến nút cha

Để nút con biết về nút cha của nó, chúng ta cần thêm trường `parent` vào
định nghĩa struct `Node`. Vấn đề là xác định kiểu của
`parent`. Chúng ta biết kiểu này không thể chứa `Rc<T>`, vì như vậy sẽ
tạo ra một chu trình tham chiếu, trong đó `leaf.parent` trỏ đến `branch` và
`branch.children` trỏ đến `leaf`, khiến các giá trị `strong_count`
của chúng không bao giờ bằng 0.

Nếu nhìn các mối quan hệ theo cách khác, nút cha nên sở hữu các nút con của nó: nếu nút cha bị loại bỏ thì các nút con cũng nên bị loại bỏ. Tuy nhiên, nút con không nên sở hữu nút cha: nếu chúng ta loại bỏ một nút con thì nút cha vẫn nên tồn tại. Đây là trường hợp thích hợp để dùng tham chiếu yếu!

Vì vậy, thay vì dùng `Rc<T>`, chúng ta sẽ để kiểu của `parent` sử dụng `Weak<T>`,
cụ thể là một `RefCell<Weak<Node>>`. Giờ đây, định nghĩa struct `Node` của chúng ta trông
như sau:

<span class="filename">Filename: src/main.rs</span>

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-28/src/main.rs:here}}
```

Một nút có thể tham chiếu đến nút cha của nó nhưng không sở hữu nút cha. Trong
Listing 15-28, chúng ta cập nhật `main` để dùng định nghĩa mới này, nhờ đó nút `leaf`
có thể tham chiếu đến nút cha của nó là `branch`.

<Listing number="15-28" file-name="src/main.rs" caption="A `leaf` node with a weak reference to its parent node, `branch`">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-28/src/main.rs:there}}
```

</Listing>

Việc tạo nút `leaf` tương tự như trong Listing 15-27, ngoại trừ trường
`parent`: ban đầu `leaf` chưa có nút cha, nên chúng ta tạo một thực thể tham chiếu
`Weak<Node>` mới, rỗng.

Ở thời điểm này, khi thử lấy tham chiếu đến nút cha của `leaf` bằng cách dùng
phương thức `upgrade`, chúng ta nhận được giá trị `None`. Ta có thể thấy điều này trong kết quả của câu lệnh
`println!` đầu tiên:

```text
leaf parent = None
```

Khi tạo nút `branch`, nó cũng sẽ có một tham chiếu `Weak<Node>` mới
trong trường `parent`, vì `branch` không có nút cha. Chúng ta vẫn giữ `leaf`
làm một trong các nút con của `branch`. Sau khi có thực thể `Node`
trong `branch`, chúng ta có thể sửa đổi `leaf` để cung cấp cho nó tham chiếu `Weak<Node>`
đến nút cha. Chúng ta dùng phương thức `borrow_mut` trên `RefCell<Weak<Node>>` trong
trường `parent` của `leaf`, rồi dùng hàm `Rc::downgrade` để
tạo tham chiếu `Weak<Node>` đến `branch` từ `Rc<Node>` trong `branch`.

Khi in lại nút cha của `leaf`, lần này chúng ta sẽ nhận được một biến thể `Some`
chứa `branch`: giờ đây `leaf` có thể truy cập nút cha của nó! Khi in `leaf`, chúng ta
cũng tránh được chu trình vốn sẽ dẫn đến tràn ngăn xếp như trong
Listing 15-26; các tham chiếu `Weak<Node>` được in dưới dạng `(Weak)`:

```text
leaf parent = Some(Node { value: 5, parent: RefCell { value: (Weak) },
children: RefCell { value: [Node { value: 3, parent: RefCell { value: (Weak) },
children: RefCell { value: [] } }] } })
```

Việc không có đầu ra vô hạn cho thấy đoạn mã này không tạo ra chu trình tham chiếu.
Chúng ta cũng có thể xác nhận điều này bằng cách xem các giá trị nhận được khi gọi
`Rc::strong_count` và `Rc::weak_count`.

#### Trực quan hóa các thay đổi của `strong_count` và `weak_count`

Hãy xem các giá trị `strong_count` và `weak_count` của các thực thể
`Rc<Node>` thay đổi như thế nào bằng cách tạo một phạm vi bên trong mới và chuyển phần tạo
`branch` vào phạm vi đó. Nhờ vậy, chúng ta có thể thấy điều gì xảy ra khi tạo
`branch` rồi sau đó loại bỏ nó khi nó ra khỏi phạm vi. Các thay đổi được trình bày
trong Listing 15-29.

<Listing number="15-29" file-name="src/main.rs" caption="Creating `branch` in an inner scope and examining strong and weak reference counts">

```rust
{{#rustdoc_include ../listings/ch15-smart-pointers/listing-15-29/src/main.rs:here}}
```

</Listing>

Sau khi tạo `leaf`, `Rc<Node>` của nó có số lượng tham chiếu mạnh là 1 và số lượng tham chiếu yếu là 0. Trong phạm vi bên trong, chúng ta tạo `branch` và liên kết nó với
`leaf`. Khi đó, nếu in các số lượng này, `Rc<Node>` trong `branch`
sẽ có số lượng tham chiếu mạnh là 1 và số lượng tham chiếu yếu là 1 (do `leaf.parent` trỏ
đến `branch` bằng một `Weak<Node>`). Khi in các số lượng trong `leaf`, chúng ta sẽ thấy
nó có số lượng tham chiếu mạnh là 2, vì `branch` hiện có một bản clone của
`Rc<Node>` thuộc `leaf` được lưu trong `branch.children`, nhưng số lượng tham chiếu yếu vẫn là 0.

Khi phạm vi bên trong kết thúc, `branch` ra khỏi phạm vi và số lượng tham chiếu mạnh của
`Rc<Node>` giảm về 0, nên `Node` của nó bị loại bỏ. Số lượng tham chiếu yếu bằng 1
của `leaf.parent` không ảnh hưởng đến việc `Node` có bị loại bỏ hay không, vì vậy
chúng ta không bị rò rỉ bộ nhớ!

Nếu thử truy cập nút cha của `leaf` sau khi phạm vi kết thúc, chúng ta lại nhận được
`None`. Khi chương trình kết thúc, `Rc<Node>` trong `leaf` có số lượng tham chiếu mạnh là 1
và số lượng tham chiếu yếu là 0, vì biến `leaf` giờ đây lại là tham chiếu duy nhất
đến `Rc<Node>`.

Toàn bộ logic quản lý số lượng tham chiếu và việc loại bỏ giá trị được tích hợp trong
`Rc<T>` và `Weak<T>`, cùng với phần triển khai trait `Drop` của chúng. Bằng cách
chỉ định trong định nghĩa `Node` rằng mối quan hệ từ nút con đến nút cha nên dùng tham chiếu
`Weak<T>`, bạn có thể để các nút cha trỏ đến nút con và ngược lại mà không tạo ra chu trình tham chiếu
hay rò rỉ bộ nhớ.

## Tóm tắt

Chương này trình bày cách dùng con trỏ thông minh (smart pointer) để tạo ra các đảm bảo và sự đánh đổi khác với những gì Rust mặc định cung cấp bằng các tham chiếu thông thường. Kiểu `Box<T>` có kích thước xác định và trỏ đến dữ liệu được cấp phát trên heap. Kiểu
`Rc<T>` theo dõi số lượng tham chiếu đến dữ liệu trên heap để dữ liệu đó có thể có nhiều chủ sở hữu. Kiểu `RefCell<T>` với tính khả biến nội tại (interior mutability) cung cấp cho chúng ta một kiểu có thể dùng khi cần một kiểu bất biến nhưng vẫn cần thay đổi giá trị bên trong kiểu đó; kiểu này cũng thực thi các quy tắc mượn tại runtime thay vì tại thời điểm biên dịch.

Chương này cũng đề cập đến các trait `Deref` và `Drop`, vốn hỗ trợ nhiều chức năng của con trỏ thông minh. Chúng ta đã tìm hiểu các chu trình tham chiếu có thể gây rò rỉ bộ nhớ và cách ngăn chúng bằng `Weak<T>`.

Nếu chương này khơi gợi sự quan tâm của bạn và bạn muốn tự triển khai con trỏ thông minh, hãy xem [“The Rustonomicon”][nomicon] để biết thêm thông tin hữu ích.

Tiếp theo, chúng ta sẽ nói về tính đồng thời trong Rust. Bạn thậm chí sẽ tìm hiểu thêm một vài con trỏ thông minh mới.

[nomicon]: ../nomicon/index.html