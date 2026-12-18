use proc_macro::TokenStream;
use quote::quote;

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
    // Tạo biểu diễn của mã Rust dưới dạng cây cú pháp
    // để chúng ta có thể thao tác.
    let ast = syn::parse(input).unwrap();

    // Tạo phần triển khai trait.
    impl_hello_macro(&ast)
}
