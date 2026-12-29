// Shared by the trainer and the phone. Token classes are features, not output tags.
pub const WIDTH: usize = 24;
pub const INPUTS: usize = WIDTH * 5 + 4;
pub const H: usize = 20;
pub const OUT: usize = 6;
pub const BODY: usize = 0;
pub const SHOP: usize = 1;
pub const TODO: usize = 2;
pub const ITEM: usize = 3;
pub const TASK: usize = 4;
pub const NOTE: usize = 5;

pub fn class(w: &str) -> usize {
    match w {
        "shopping" | "grocery" | "packing" | "لیست" | "فهرست" => 1,
        "list" | "خریدم" | "خرید" => 2,
        "tasks" | "errands" | "کارها" | "کارهای" | "کارای" | "وظایف" | "وظایفم" => {
            3
        }
        "today" | "tomorrow" | "امروز" | "فردا" | "هفته" | "امشب" | "روزانه" | "من" => {
            4
        }
        "action" | "to-do" | "todo" => 5,
        "items" | "کار" | "کارام" => 6,
        "milk" | "bread" | "cheese" | "tea" | "coffee" | "egg" | "eggs" | "water" | "rice"
        | "yogurt" | "butter" | "apples" | "apple" | "oranges" | "bananas" | "tomatoes"
        | "potatoes" | "onions" | "salt" | "pepper" | "sugar" | "flour" | "honey" | "pasta"
        | "chicken" | "fish" | "meat" | "beef" | "fruit" | "juice" | "oil" | "soap"
        | "toothpaste" | "shampoo" | "towels" | "socks" | "shoes" | "charger" | "passport"
        | "wallet" | "keys" | "laptop" | "cucumber" | "cucumbers" | "carrots" | "lemons"
        | "snacks" | "cereal" | "شیر" | "نان" | "نون" | "پنیر" | "تخممرغ" | "ماست" | "آب"
        | "سیب" | "موز" | "پرتقال" | "خیار" | "گوجه" | "پیاز" | "روغن" | "برنج" | "کره"
        | "گوشت" | "مرغ" | "ماهی" | "قارچ" | "هویج" | "انگور" | "هندوانه" | "نمک" | "فلفل"
        | "شکر" | "قند" | "قهوه" | "چای" | "عسل" | "آرد" | "ماکارونی" | "میوه" | "سبزی"
        | "صابون" | "شامپو" | "مسواک" | "شارژر" | "کیف" | "کفش" | "لپتاپ" | "گوشی" | "آبلیمو"
        | "لیمو" | "سیبزمینی" => 7,
        "تخم" | "olive" | "peanut" | "orange" | "cream" | "green" | "black" | "brown"
        | "almond" | "oat" | "ice" | "sweet" | "sparkling" | "paper" | "خمیر" | "دستمال"
        | "آبمیوه" => 8,
        "زمینی" | "فرنگی" | "زیتون" | "دندان" | "کاغذی" | "سفید" | "سیاه" | "سبز" | "تازه"
        | "قرمز" | "محلی" | "سنگک" | "پرچرب" | "کمچرب" => 9,
        "call" | "send" | "pay" | "email" | "book" | "buy" | "check" | "visit" | "meet"
        | "write" | "finish" | "prepare" | "review" | "schedule" | "clean" | "wash" | "order"
        | "pick" | "update" | "submit" | "renew" | "collect" | "print" | "make" | "take"
        | "read" | "get" | "contact" | "تماس" | "پرداخت" | "ارسال" | "فرستادن" | "تحویل"
        | "رزرو" | "آمادهسازی" | "نوشتن" | "بررسی" | "رفتن" | "گرفتن" | "دیدار" | "پیگیری"
        | "تمدید" | "تهیه" | "ثبت" | "انجام" | "زنگ" | "مراجعه" | "خواندن" | "پاسخ" | "تمیز" => {
            10
        }
        "with" | "the" | "a" | "an" | "my" | "to" | "up" | "با" | "به" | "از" | "برای" | "رو"
        | "را" | "در" => 11,
        "bill" | "bills" | "invoice" | "tickets" | "ticket" | "report" | "electricity"
        | "dentist" | "rent" | "mom" | "client" | "meeting" | "slides" | "office" | "team"
        | "گزارش" | "قبض" | "برق" | "تلفن" | "بلیت" | "بلیط" | "دکتر" | "جلسه" | "ایمیل"
        | "بانک" | "پروژه" | "پیام" | "نامه" | "علی" | "خانه" => 12,
        "and" | "و" => 13,
        "important" | "نکته" | "حتما" | "حتماً" | "remember" | "توجه" => 14,
        "note" | "مهم" | "قبل" | "باشید" | "کنید" | "that" => 15,
        "i" | "we" | "they" | "this" | "that’s" | "then" | "anyway" | "however" | "it" | "ما"
        | "این" | "حالا" | "اما" | "راستی" | "بعدش" | "خب" | "بعد" => 16,
        "was" | "went" | "talked" | "discussed" | "is" | "have" | "like" | "are" | "forgot"
        | "about" | "بود" | "کردم" | "کردیم" | "درباره" | "صحبت" | "داریم" | "دارم" | "هست"
        | "است" | "شد" | "میشه" => 17,
        "first" | "second" | "third" | "اول" | "دوم" | "سوم" => 18,
        "groceries" | "خریدها" | "خریدهای" => 19,
        "today's" | "tomorrow's" | "todays" | "tomorrows" => 20,
        "your" | "our" | "their" | "اون" | "اینها" => 21,
        _ => 0,
    }
}
pub fn input(c: &[usize], i: usize, state: usize) -> [usize; 7] {
    let mut x = [0; 7];
    for k in 0..5 {
        x[k] = WIDTH * k + c.get((i + k).wrapping_sub(2)).copied().unwrap_or(23);
    }
    x[5] = WIDTH * 5 + state;
    x[6] = INPUTS - 1;
    x
}
