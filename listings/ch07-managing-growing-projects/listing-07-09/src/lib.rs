mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }
}

pub fn eat_at_restaurant() {
    // Gọi một bữa sáng mùa hè với bánh mì lúa mạch đen.
    let mut meal = back_of_house::Breakfast::summer("Rye");
    // Đổi ý về loại bánh mì chúng ta muốn.
    meal.toast = String::from("Wheat");
    println!("I'd like {} toast please", meal.toast);

    // Dòng tiếp theo sẽ không biên dịch nếu bỏ chú thích; chúng ta không được phép
    // xem hoặc sửa đổi trái cây theo mùa đi kèm bữa ăn.
    // meal.seasonal_fruit = String::from("blueberries");
}
