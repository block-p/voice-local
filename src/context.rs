// Shared by the trainer and the phone. Token classes are features, not output tags.
pub const WIDTH: usize = 24;
pub const INPUTS: usize = WIDTH * 5 + 4;
pub const H: usize = 20;
pub const OUT: usize = 6;
#[allow(dead_code)]
pub const BODY: usize = 0;
pub const SHOP: usize = 1;
pub const TODO: usize = 2;
pub const ITEM: usize = 3;
pub const TASK: usize = 4;
pub const NOTE: usize = 5;

// Extra vocabulary and normalized spellings that should take precedence over
// the original compact class table.
pub fn class(w: &str) -> usize {
    match w {
        "ایمیل" | "شستن" | "تعویض" | "آبیاری" | "سفارش" | "پس" | "دادن" | "بردن"
        | "آوردن" | "چیدن" | "گذاشتن" | "بستن" | "برگشتن" | "رسیدگی" | "هماهنگی"
        | "لغو" | "تایید" | "ذخیره" | "اسکن" | "ویرایش" | "تایپ" | "ترجمه" | "چاپ"
        | "ساختن" | "پختن" | "خریدن" | "fix" | "scan" | "return" | "change"
        | "cancel" | "remind" | "deliver" | "drop" | "mail" | "ship" | "pack" | "unpack"
        | "organize" | "sort" | "backup" | "transfer" | "register" | "enroll" | "apply"
        | "replace" | "repair" | "hire" | "invite" | "confirm" | "attend" | "join"
        | "start" | "stop" | "open" | "close" | "lock" | "unlock" | "turn" | "move"
        | "share" | "download" | "upload" | "install" | "delete" | "reserve" | "draft"
        | "edit" | "translate" | "approve" => 10,
        "ها" | "های" | "هایی" | "هام" | "هات" | "هاش" | "هایم" | "هایت" | "هایش" => 22,
        "dates" | "walnuts" | "almonds" | "cashews" | "peanuts" | "raisins" | "blueberries"
        | "strawberries" | "raspberries" | "cranberries" | "spinach" | "kale" | "lettuce"
        | "cabbage" | "broccoli" | "cauliflower" | "zucchini" | "eggplant" | "peppers"
        | "corn" | "peas" | "beans" | "lentils" | "chickpeas" | "avocado" | "avocados"
        | "radishes" | "radish" | "asparagus" | "basil" | "parsley" | "cilantro" | "mint"
        | "dill" | "ginger" | "turmeric" | "cinnamon" | "nutmeg" | "paprika" | "vinegar"
        | "ketchup" | "mustard" | "mayonnaise" | "soup" | "oats" | "granola" | "bagels"
        | "bagel" | "rolls" | "buns" | "tortillas" | "pita" | "muffins" | "donuts"
        | "cookies" | "crackers" | "chips" | "popcorn" | "candy" | "chocolate" | "jam"
        | "syrup" | "lamb" | "pork" | "tuna" | "salmon" | "shrimp" | "prawns" | "bacon"
        | "sausage" | "ham" | "turkey" | "tofu" | "spaghetti" | "noodles" | "sauce"
        | "tomato" | "onion" | "carrot" | "lemon" | "lime" | "limes" | "banana" | "grape"
        | "grapes" | "peach" | "peaches" | "pear" | "pears" | "plum" | "plums" | "apricot"
        | "apricots" | "mango" | "mangoes" | "pineapple" | "melon" | "watermelon"
        | "cantaloupe" | "kiwi" | "berries" | "vegetables" | "veggies" | "salad" | "toast"
        | "spices" | "soda" | "deodorant" | "lotion" | "sunscreen" | "tissues" | "napkins"
        | "wipes" | "detergent" | "cleaner" | "sponge" | "foil" | "wrap" | "bags"
        | "batteries" | "cable" | "shirt" | "pants" | "jacket" | "coat" | "umbrella"
        | "vitamins" | "bandages" | "stamps" | "envelopes" | "stationery"
        | "notebook" | "pen" | "pencil" | "marker" | "glue" | "tape" | "scissors" | "trash"
        | "charcoal" | "lighter" | "candles" | "flowers" | "seeds" | "soil" | "pot"
        | "بادام" | "گردو" | "خرما" | "کشمش" | "تمشک" | "زغالاخته" | "اسفناج" | "کاهو"
        | "کلم" | "بروکلی" | "گلکلم" | "کدو" | "بادمجان" | "ذرت" | "نخود" | "عدس"
        | "لوبیا" | "آووکادو" | "تربچه" | "مارچوبه" | "ریحان" | "جعفری" | "نعناع"
        | "شوید" | "زنجبیل" | "زردچوبه" | "دارچین" | "ادویه" | "سرکه" | "سس" | "کتشاپ"
        | "خردل" | "مایونز" | "سوپ" | "بلغور" | "جو" | "بیسکویت" | "کراکر" | "چیپس"
        | "پاپکورن" | "شکلات" | "کیک" | "کلوچه" | "مربا" | "شیره" | "خامه" | "گوسفند"
        | "بوقلمون" | "میگو" | "بیکن" | "سوسیس" | "کالباس" | "پاستا" | "رشته" | "هلو"
        | "گلابی" | "آلو" | "زردآلو" | "انبه" | "آناناس" | "طالبی" | "کیوی" | "توتفرنگی"
        | "سالاد" | "حوله" | "اسفنج" | "فویل" | "سلفون" | "کیسه" | "باتری" | "کابل"
        | "پاسپورت" | "گذرنامه" | "کلید" | "جوراب" | "پیراهن" | "شلوار" | "کاپشن" | "کت"
        | "چتر" | "ویتامین" | "دارو" | "چسب" | "باند" | "تمبر" | "پاکت" | "دفتر"
        | "مداد" | "خودکار" | "ماژیک" | "قیچی" | "زباله" | "ذغال" | "شمع" | "گل"
        | "بذر" | "خاک" | "گلدان" | "قرص" | "نوشابه" | "زعفران" | "سبزیجات"
        | "خورشت" | "قیمه" | "کوفته" | "فلافل" | "کوکی" | "کرم"
        | "cake" | "cakes" | "omelet" | "omelette" | "lasagna" | "lasagne" | "burger"
        | "burgers" | "cheeseburger" | "cheeseburgers" | "pizza" | "pizzas" | "saffron"
        | "pie" | "pies" | "steak" | "steaks" | "sambar" | "pulav" | "tequila" | "sprite"
        | "coke" | "spicy" | "غذا" | "املت" | "لازانیا" | "آش" | "خبر" | "خامهدار" | "تند"
        | "پیتزا" => 7,
        "fresh" | "dish" | "laundry" | "toilet" | "soy" | "hot" | "whole"
        | "white" | "sour" | "whipped" | "cottage" | "red" | "baby" | "dried" | "canned"
        | "frozen" | "cooking" | "baking" | "maple" | "roll" | "protein" | "energy"
        | "trail" | "mixed" | "sunflower" | "pumpkin" | "chia" | "sesame" | "poppy"
        | "chili" | "chilli" | "garlic" | "curry" | "plastic" | "tin" | "aluminum"
        | "garbage" | "sandwich" | "hand" | "cotton" | "glass" | "مایع" | "دانه"
        | "تن" | "مغز" | "پودر" | "کپسول" | "ژل" | "اسپری" | "ضد" | "رب" => 8,
        "گازدار" | "معدنی" | "ظرفشویی" | "سنگ" | "سرخ" | "کاکائو" | "تلخ"
        | "ترش" | "چکیده" | "یونانی" | "باسماتی" | "قهوهای" | "سوخاری" | "کباب"
        | "چرخکرده" | "چرخ" | "قزل" | "قزلآلا" | "پیچ" | "دلمهای" | "صدفی" | "گیلاسی"
        | "درختی" | "خونی" | "شیرین" | "سویا" | "کاغذ" | "دستشویی" | "لباسشویی"
        | "ماشین" | "آبپز" | "بخارپز" | "کبابی" | "دودی" => 9,
        "on" | "at" | "in" | "off" | "by" | "before" | "after" | "until" | "from"
        | "for" | "under" | "over" | "about" | "without" | "some" | "any" | "تا"
        | "کنار" | "داخل" | "روی" | "توی" | "بین" => 11,
        "car" | "house" | "home" | "kitchen" | "bathroom" | "garden" | "room" | "dishes"
        | "clothes" | "plants" | "windows" | "sheets" | "floor" | "table" | "license"
        | "insurance" | "prescription" | "medicine" | "appointment" | "party" | "birthday"
        | "dinner" | "lunch" | "breakfast" | "trip" | "flight" | "hotel" | "taxi" | "train"
        | "package" | "letter" | "photos" | "pictures" | "docs" | "documents"
        | "forms" | "fees" | "taxes" | "mortgage" | "loan" | "subscription" | "renewal"
        | "registration" | "reservation" | "delivery" | "maintenance" | "cleaning"
        | "اتاق" | "آشپزخانه" | "حمام" | "باغ" | "حیاط" | "لباس" | "ظرف"
        | "ظرفها" | "پنجره" | "پنجرهها" | "ملافه" | "گیاه" | "کتاب" | "کتابها" | "مدرسه"
        | "دانشگاه" | "کلاس" | "تمرین" | "مهمانی" | "تولد" | "شام" | "ناهار" | "صبحانه"
        | "سفر" | "هتل" | "تاکسی" | "قطار" | "بسته" | "مدارک" | "فرم" | "هزینه"
        | "مالیات" | "قسط" | "بیمه" | "نسخه" | "وقت" | "قرار" | "عکس" | "تصاویر"
        | "یوسف" | "پریسا" | "مریم" | "مهدی" | "مهتاب" | "شهاب" | "نادر" | "یاسمین"
        | "تعمیرکار" => 12,
        _ => class_base(w),
    }
}
fn class_base(w: &str) -> usize {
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
