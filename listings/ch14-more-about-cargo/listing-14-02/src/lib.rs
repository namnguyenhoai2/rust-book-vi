// ANCHOR: here
//! # Crate của tôi
//!
//! `my_crate` là tập hợp các tiện ích giúp thực hiện một số phép tính
//! thuận tiện hơn.

/// Cộng thêm một vào số đã cho.
// --snip--
// ANCHOR_END: here
///
/// # Ví dụ
///
/// ```
/// let arg = 5;
/// let answer = my_crate::add_one(arg);
///
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}
