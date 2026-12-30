use super::*;
#[path = "intent.rs"]
mod intent;
fn role(ws: &[String]) -> (usize, f32) {
    intent::predict(include_bytes!("intent.bin"), ws)
}
pub fn phrase(ws: &[String]) -> Kind {
    if ws.len() < 3 || ws.len() > 24 {
        return Body;
    }
    let (kind, p) = role(ws);
    match kind {
        1 if p > 0.975 => Task,
        2 if p > 0.985
            && (matches!(
                ws[0].as_str(),
                "what"
                    | "which"
                    | "where"
                    | "when"
                    | "why"
                    | "how"
                    | "who"
                    | "is"
                    | "are"
                    | "will"
                    | "did"
                    | "does"
                    | "can"
                    | "could"
                    | "do"
                    | "آیا"
                    | "چطور"
                    | "چرا"
                    | "چند"
                    | "کی"
                    | "چه"
                    | "کجا"
            ) || ws.iter().any(|w| {
                matches!(
                    w.as_str(),
                    "چنده" | "چطوره" | "کجاست" | "چیه" | "میشه" | "کیه" | "چقدر"
                )
            })) =>
        {
            Question
        }
        _ => Body,
    }
}
#[path = "context.rs"]
mod context;
use context::*;
include!(concat!(env!("OUT_DIR"), "/network.rs"));

fn predict(c: &[usize], i: usize, state: usize) -> (usize, f32) {
    let mut h = [0f32; H];
    for k in input(c, i, state) {
        for (v, w) in h.iter_mut().zip(A[k]) {
            *v += w as f32 / 4096.;
        }
    }
    let mut z = [0f32; OUT];
    for (v, row) in h.into_iter().zip(B) {
        let t = v.tanh();
        for (score, w) in z.iter_mut().zip(row) {
            *score += t * w as f32 / 4096.;
        }
    }
    let tag = (0..OUT).max_by(|&a, &b| z[a].total_cmp(&z[b])).unwrap();
    (tag, 1. / z.iter().map(|s| (s - z[tag]).exp()).sum::<f32>())
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Hint {
    pub head: usize,
    pub chain: usize,
    pub kind: Option<Kind>,
    pub split: bool,
    pub stop: bool,
    pub compound: bool,
}

fn compound_pair(a: &str, b: &str) -> bool {
    matches!(
        (a, b),
        ("coffee", "beans" | "bean")
            | ("green" | "black" | "herbal" | "iced", "tea")
            | ("olive" | "vegetable" | "canola" | "sesame" | "coconut" | "peanut" | "cooking", "oil")
            | ("peanut" | "almond" | "nut" | "apple" | "sunflower", "butter")
            | ("apple" | "orange" | "lemon" | "tomato" | "grape" | "cranberry" | "carrot", "juice")
            | ("ice", "cream")
            | ("cream" | "cottage" | "blue" | "cheddar" | "goat" | "swiss", "cheese")
            | ("sour" | "whipped" | "heavy", "cream")
            | ("paper", "towels" | "napkins" | "plates" | "cups" | "rolls")
            | ("toilet", "paper")
            | ("phone", "charger" | "case" | "number")
            | ("yellow", "cheese")
            | ("spinach", "leaves")
            | ("light" | "low" | "fat" | "fat-free", "cheese" | "yogurt" | "milk")
            | ("travel", "pillow" | "adapter" | "insurance")
            | ("dish", "soap")
            | ("laundry", "detergent" | "soap")
            | ("dishwasher", "tablets" | "detergent")
            | ("tooth", "paste")
            | ("tooth", "brush")
            | ("mouth", "wash")
            | ("body", "wash")
            | ("hand", "soap")
            | ("hair", "spray")
            | ("sun", "screen")
            | ("sparkling" | "mineral" | "bottled" | "tap" | "coconut", "water")
            | ("almond" | "oat" | "soy" | "whole" | "skim", "milk")
            | ("brown" | "white" | "basmati" | "jasmine" | "wild" | "fried", "rice")
            | ("soy" | "hot" | "tomato" | "pasta" | "pizza" | "fish" | "chili" | "chilli" | "bbq" | "barbecue", "sauce")
            | ("salad" | "ranch", "dressing")
            | ("fresh" | "whole" | "wheat" | "white" | "sourdough" | "garlic" | "pita" | "corn" | "banana", "bread")
            | ("chocolate", "chip" | "chips")
            | ("chicken", "breast" | "thigh")
            | ("ground", "beef" | "turkey")
            | ("green", "beans" | "peppers" | "onions")
            | ("red" | "yellow" | "bell", "peppers" | "onions")
            | ("sweet", "potatoes" | "corn")
            | ("cherry" | "roma" | "grape" | "canned", "tomatoes")
            | ("baby", "carrots" | "spinach")
            | ("romaine" | "iceberg", "lettuce")
            | ("mixed", "greens" | "nuts")
            | ("dried", "fruit" | "beans")
            | ("canned", "tuna")
            | ("frozen", "vegetables" | "fruit")
            | ("baking", "soda" | "powder")
            | ("vanilla", "extract")
            | ("maple" | "corn", "syrup")
            | ("soy" | "black" | "kidney" | "pinto" | "lima", "beans")
            | ("chick", "peas")
            | ("hot", "chocolate" | "dog" | "dogs")
            | ("breakfast", "cereal")
            | ("rolled", "oats")
            | ("granola" | "protein" | "energy", "bars")
            | ("rice", "cakes")
            | ("tortilla" | "potato" | "corn", "chips")
            | ("trail", "mix")
            | ("sunflower" | "pumpkin" | "chia" | "sesame" | "poppy", "seeds")
            | ("black" | "red" | "cayenne", "pepper")
            | ("chili", "powder")
            | ("garlic" | "onion" | "curry", "powder")
            | ("plastic", "wrap")
            | ("tin" | "aluminum", "foil")
            | ("trash" | "garbage" | "sandwich", "bags")
            | ("cotton", "swabs" | "balls")
            | ("toilet", "brush" | "cleaner")
            | ("glass" | "floor", "cleaner")
            | ("chocolate", "cake" | "cakes" | "muffins" | "pudding" | "mousse" | "milk" | "sauce")
            | ("soft", "cheese" | "bread" | "tofu" | "rolls")
            | (
                "boiled" | "fried" | "baked" | "grilled" | "roasted" | "steamed" | "mashed"
                | "stuffed" | "smoked" | "sliced" | "chopped" | "shredded" | "minced"
                | "diced" | "scrambled" | "poached" | "pickled",
                "vegetables" | "vegetable" | "potatoes" | "potato" | "rice" | "egg" | "eggs"
                | "chicken" | "fish" | "meat" | "beef" | "pork" | "turkey" | "peppers"
                | "mushrooms" | "onions" | "tomatoes" | "cheese" | "bread" | "beans"
                | "noodles" | "tofu" | "shrimp" | "salmon" | "bacon" | "sausage"
                | "cabbage" | "spinach" | "carrots" | "corn" | "oats" | "wings"
                | "dumplings" | "olives" | "salad" | "pasta" | "soup",
            )
            | ("oatmeal", "cookies" | "bread" | "porridge" | "oats" | "pancakes")
            | ("fish", "soup" | "curry" | "sandwich" | "tacos" | "cakes" | "fillets" | "sticks" | "stock" | "broth")
            | ("chicken", "soup" | "curry" | "salad" | "sandwich" | "wings" | "broth" | "stock" | "tikka" | "nuggets" | "alfredo")
            | ("vegetable" | "vegetarian", "soup" | "lasagna" | "lasagne" | "curry" | "broth" | "stock" | "oil" | "fried")
            | ("butter", "chicken" | "cream" | "beans" | "lettuce")
            | ("gluten", "free")
            | ("free", "bread" | "range" | "yogurt" | "milk" | "pasta" | "cookies" | "snacks" | "biscuits")
            | ("pasta", "salad" | "al")
            | ("al", "dente")
            | ("red", "velvet")
            | ("velvet", "cake")
            | ("cheese", "sandwich" | "pizza" | "burger" | "omelet" | "omelette" | "cake" | "sauce" | "souffle" | "fries")
            | ("chip", "cookies" | "cookie")
            | ("apple" | "cherry" | "blueberry" | "pumpkin" | "pecan" | "banana" | "lemon", "pie" | "sauce" | "cider" | "vinegar")
            | ("tomato", "soup" | "paste")
            | ("carrot", "soup" | "cake")
            | ("french", "toast" | "fries" | "bread")
            | ("sweet", "tea" | "potato" | "pepper")
            | ("brown" | "white" | "powdered", "sugar")
            | ("whole", "chicken" | "turkey")
            | ("pork", "loin" | "chops" | "belly")
            | ("beef", "steak" | "stew" | "broth" | "jerky")
            | ("lamb", "chops" | "curry" | "kebab")
            | ("tuna", "salad" | "sandwich" | "casserole" | "melt")
            | ("macaroni", "cheese")
            | ("pepperoni" | "margherita", "pizza")
            | ("welsh", "rarebit")
            | ("spaghetti", "squash")
            | ("veg", "pulav" | "pulao" | "biryani" | "fried" | "noodles" | "curry")
            | ("poor", "boy")
            | ("boy", "sandwich")
            | ("shakin", "bacon")
            | ("lamb", "pathia")
            | ("without", "sweetener" | "sugar" | "salt" | "gluten" | "dairy" | "meat" | "onion" | "garlic" | "spice" | "preservatives" | "additives" | "caffeine" | "alcohol")
            | ("دانه", "قهوه")
            | ("مایع", "ظرفشویی" | "دستشویی")
            | ("پس", "دادن")
            | ("خرید", "بلیت" | "بلیط" | "تمبر" | "کیک" | "هدیه" | "نان")
            | ("سفارش", "کیک" | "غذا" | "پیتزا" | "قهوه" | "چای")
            | ("آبیاری", "گلدان" | "گیاه" | "باغچه")
            | ("تعویض", "ملافه" | "روغن" | "فیلتر")
            | ("بررسی", "نامه" | "نقشه" | "قرارداد" | "حساب")
            | ("تمیز", "کردن")
            | ("تن", "ماهی")
            | ("روغن", "زیتون" | "نارگیل" | "کنجد" | "مایع")
            | ("آب", "گازدار" | "معدنی" | "پرتقال" | "سیب" | "انار" | "هویج" | "لیمو")
            | ("پنیر", "زرد" | "سفید" | "کم" | "پر")
            | ("برگ", "اسفناج" | "کاهو" | "موز" | "چای")
            | ("چای", "سبز" | "سیاه" | "سرد")
            | ("شیر", "کم" | "پر" | "کمچرب" | "پرچرب")
            | ("کم", "چرب")
            | ("تخم", "مرغ")
            | ("سیب", "زمینی" | "سبز" | "قرمز" | "درختی")
            | ("گوجه", "فرنگی" | "گیلاسی")
            | ("کره", "بادام" | "مغز")
            | ("مغز", "گردو" | "بادام" | "پسته")
            | ("پنیر", "محلی" | "خامهای" | "پیتزا")
            | ("خامه", "ترش")
            | ("ماست", "چکیده" | "یونانی")
            | ("نان", "تازه" | "سنگک" | "بربری" | "لواش" | "تست" | "جو")
            | ("برنج", "ایرانی" | "باسماتی" | "قهوهای")
            | ("مرغ", "سوخاری" | "کباب")
            | ("گوشت", "قرمز" | "سفید" | "چرخکرده" | "چرخ")
            | ("ماهی", "آزاد" | "قزل" | "قزلآلا")
            | ("سبزی", "خوردن" | "آش" | "سرخکردنی")
            | ("کاهو", "پیچ")
            | ("فلفل", "دلمهای" | "سیاه" | "قرمز" | "سبز")
            | ("قارچ", "صدفی")
            | ("لیمو", "شیرین" | "ترش")
            | ("سرکه", "سیب" | "سفید")
            | ("سس", "مایونز" | "کتشاپ" | "سویا" | "تند")
            | ("رب", "گوجه")
            | ("قند", "سنگ")
            | ("پودر", "قند" | "کاکائو" | "لباسشویی" | "ظرفشویی")
            | ("کاکائو", "تلخ")
            | ("دستمال", "کاغذی" | "کاغذ")
            | ("خمیر", "دندان")
            | ("کپسول", "ظرفشویی")
            | ("قرص", "ماشین")
            | ("ماشین", "ظرفشویی")
            | ("کیسه", "زباله")
            | ("کیف", "پول")
            | ("کارت", "بانک")
            | ("شارژر", "گوشی")
            | ("ضد", "آفتاب")
            | ("ژل", "دندان" | "مو")
            | ("اسپری", "مو")
            | ("سبزیجات", "آبپز" | "سرخ" | "بخارپز" | "منجمد" | "تازه")
            | ("کیک", "شکلاتی" | "مخملی" | "وانیلی" | "سیبی" | "هویجی" | "پنیری" | "یزدی")
            | ("مخملی", "قرمز")
            | ("خورشت", "قیمه" | "سبزی" | "بامیه" | "قورمه" | "فسنجان" | "کرفس" | "قارچ")
            | ("قورمه" | "قیمه", "سبزی")
            | ("ماهی", "تن" | "سفید" | "سرخ" | "کبابی" | "دودی")
            | ("پنیر", "نرم" | "سفت" | "برشته" | "رندهشده" | "پنیری")
            | ("نان", "بدون" | "گلوتن" | "سبوسدار" | "کامل")
            | ("بدون", "گلوتن" | "شیرین" | "شکر" | "قند" | "چربی" | "لاکتوز" | "نمک")
            | ("شیرین", "کننده")
            | ("کوکی", "جو" | "کره" | "شکلاتی" | "ها")
            | ("جو", "دوسر")
            | ("کرم", "کارامل" | "شکلاتی" | "خامهای")
            | ("کارامل", "نمکی")
            | ("مرغ", "ترش" | "آبپز" | "پخته" | "سرخ" | "شکمپر" | "منجمد")
            | ("بیکینگ", "پودر")
            | ("جوش", "شیرین")
            | ("لازانیا", "سبزیجات" | "گوشت" | "گیاهی")
            | ("فلفل", "شکم")
            | ("شکم", "پر")
            | ("ساندویج" | "ساندویچ", "فلافل" | "مرغ" | "گوشت" | "پنیر" | "ژامبون")
            | ("کوفته", "تبریزی" | "قورمه")
            | ("کوکا", "کولا")
            | ("بال", "خردل" | "مرغ" | "کبابی")
            | ("خردل", "عسلی" | "زرد")
            | ("کدو", "سبز" | "حلوایی")
            | ("زرشک" | "سبزی" | "مرغ", "پلو")
            | ("آش", "رشته")
            | ("مرغ", "تند")
            | ("ماهی", "تند")
    )
}

fn stop_after_intro(w: &str) -> bool {
    matches!(
        w,
        "is" | "was" | "are" | "were" | "be" | "been" | "being" | "has" | "have" | "had"
            | "do" | "does" | "did" | "can" | "will" | "would" | "should" | "could"
            | "contains" | "includes" | "needs" | "says" | "means" | "on" | "in" | "at"
            | "for" | "from" | "to" | "of" | "with" | "about" | "after"
            | "before" | "under" | "over" | "by" | "into" | "onto" | "the" | "a" | "an"
            | "my" | "our" | "your" | "their" | "and" | "or" | "but" | "رو" | "را" | "است"
            | "بود" | "هست" | "شد" | "میشه" | "داره" | "دارد" | "داریم" | "دارم" | "کردم"
            | "کردیم" | "کرد" | "کرده" | "انجام" | "تمام" | "روی" | "توی" | "در" | "به"
            | "از" | "با" | "برای" | "که" | "من" | "ما" | "این" | "اون" | "یکی" | "چرا"
            | "چه" | "کجا" | "کی" | "آیا" | "شامل" | "یعنی" | "بودم" | "بودی" | "بودیم"
            | "بودن" | "میکنم" | "میکنیم" | "دارند" | "دارید" | "هستند" | "نیست"
            | "نیستند" | "باید" | "میخوام" | "میخواهم" | "لطفا"
    )
}

const SHOP_HEADINGS: &[&str] = &[
    "shopping list",
    "grocery list",
    "packing list",
    "packing checklist",
    "my shopping list",
    "the shopping list",
    "our shopping list",
    "your shopping list",
    "my grocery list",
    "the grocery list",
    "our grocery list",
    "things to buy",
    "things to pack",
    "what to buy",
    "items to buy",
    "supplies for the trip",
    "shopping list for today",
    "shopping list for tomorrow",
    "grocery list for today",
    "grocery list for tomorrow",
    "groceries",
    "لیست خرید",
    "فهرست خرید",
    "لیست خریدم",
    "فهرست خریدم",
    "خریدهای امروز",
    "خریدهای فردا",
    "خریدای امروز",
    "خریدای فردا",
    "خرید امروز",
    "خرید فردا",
    "خرید هفته",
    "خریدهای هفته",
    "خریدها",
    "وسایل سفر",
    "وسایل لازم سفر",
    "لیست وسایل",
    "لوازم سفر",
    "وسایل لازم",
    "چیزهایی که باید بخرم",
    "چیزایی که باید بخرم",
    "مواد لازم",
    "چکلیست سفر",
];

const TODO_HEADINGS: &[&str] = &[
    "tasks",
    "tasks today",
    "tasks tomorrow",
    "my tasks",
    "today's tasks",
    "tomorrow's tasks",
    "action items",
    "my action items",
    "to do list",
    "todo list",
    "to-do list",
    "my to do list",
    "things to do",
    "things to do today",
    "things to do tomorrow",
    "today's checklist",
    "tomorrow's checklist",
    "checklist",
    "errands",
    "next steps",
    "plan for today",
    "plan for tomorrow",
    "کارها",
    "کارهای من",
    "کارام",
    "کارای من",
    "کارهای امروز",
    "کارای امروز",
    "کارهای فردا",
    "کارای فردا",
    "کارهای امشب",
    "کارای امشب",
    "کارهای هفته",
    "لیست کارها",
    "لیست کارام",
    "فهرست کارها",
    "فهرست کارام",
    "وظایف امروز",
    "وظایف فردا",
    "وظایف من",
    "برنامه امروز",
    "برنامه فردا",
    "برنامه امشب",
    "برنامه روزانه",
    "مراحل بعدی",
    "اقدامات بعدی",
    "کارهایی که باید انجام بدم",
];

fn heading_len(words: &[String], i: usize, at_boundary: bool) -> Option<(usize, usize)> {
    let mut best: Option<(usize, usize)> = None;
    for (phrases, state) in [(SHOP_HEADINGS, SHOP), (TODO_HEADINGS, TODO)] {
        for phrase in phrases {
            let parts = phrase.split_whitespace().collect::<Vec<_>>();
            if parts.len() == 1 && !at_boundary {
                continue;
            }
            if i + parts.len() >= words.len() {
                continue;
            }
            if parts.iter().enumerate().all(|(k, p)| words.get(i + k).map(String::as_str) == Some(*p))
                && !stop_after_intro(&words[i + parts.len()])
                && best.is_none_or(|(len, _)| parts.len() > len)
            {
                best = Some((parts.len(), state));
            }
        }
    }
    best
}
fn context_class(words: &[String], i: usize) -> usize {
    if words[i] == "ایمیل"
        && i > 0
        && matches!(
            words[i - 1].as_str(),
            "ارسال" | "فرستادن" | "پاسخ" | "دریافت" | "خواندن" | "بررسی" | "نوشتن" | "زدن" | "اسکن"
        )
    {
        12
    } else {
        class(&words[i])
    }
}
pub fn analyze(words: &[String], raw: &str, offsets: &[Range<usize>]) -> Vec<Hint> {
    let mut c = (0..words.len()).map(|i| context_class(words, i)).collect::<Vec<_>>();
    for i in 1..c.len() {
        if words[i] == "email"
            && matches!(
                words[i - 1].as_str(),
                "an" | "the" | "my" | "your" | "send" | "check"
            )
        {
            c[i] = 12;
        }
    }
    let mut state = 0;
    let mut next = 0;
    let mut hints = vec![Hint::default(); c.len()];
    for i in 0..c.len() {
        let gap = |k: usize| &raw[offsets[k - 1].end..offsets[k].start];
        if i > 0 && gap(i).contains("\n\n") {
            state = 0;
            next = i
        }
        if i < next {
            continue;
        }
        let word = words[i].as_str();
        let second = words.get(i + 1).map_or("", String::as_str);
        let at_boundary = i == 0
            || gap(i).contains('\n')
            || raw[offsets[i - 1].clone()].ends_with(['.', '?', '!', '؟', '؛', ';', ':', '…']);
        if let Some((len, st)) = heading_len(words, i, at_boundary) {
            if at_boundary || state != 0 {
                hints[i].head = len;
                hints[i].kind = Some(if st == SHOP { Bullet } else { Task });
                state = st;
                next = i + len;
                continue;
            }
        }
        if matches!(word, "my" | "the")
            && matches!(second, "shopping" | "grocery" | "packing")
            && i + 3 < c.len()
            && words[i + 2] == "list"
            && matches!(c[i + 3], 7 | 8)
            && !raw[offsets[i].end..offsets[i + 3].start].contains("\n\n")
        {
            hints[i].head = 3;
            hints[i].kind = Some(Bullet);
            state = SHOP;
            next = i + 3;
            continue;
        }
        let pair = match (word, second) {
            ("shopping" | "grocery" | "packing", "list") | ("لیست" | "فهرست", "خرید" | "خریدم") => {
                (2, SHOP)
            }
            ("action", "items")
            | ("to-do" | "todo", "list")
            | ("لیست" | "فهرست", "کارها" | "کارام")
            | ("today's" | "tomorrow's" | "my", "tasks")
            | ("کارهای" | "کارای" | "وظایف", "فردا" | "امروز" | "امشب" | "هفته" | "من")
            | ("tasks", "today" | "tomorrow") => (2, TODO),
            ("groceries", _) => (1, SHOP),
            ("tasks" | "errands" | "کارها", _) => (1, TODO),
            _ => (0, 0),
        };
        if pair.0 > 1 && gap(i + 1).contains("\n\n") {
            continue;
        }
        if state == SHOP && c[i] == 0 && !word.is_empty() {
            let (food, p) = role(&words[i..i + 1]);
            if food == 3 && p > 0.9 {
                c[i] = 7;
            }
        }
        let (tag, confidence) = predict(&c, i, state);
        let hint = &mut hints[i];
        if pair.0 > 0
            && (at_boundary || state != 0)
            && i + pair.0 < c.len()
            && !gap(i + pair.0).contains("\n\n")
        {
            let follows = c[i + pair.0];
            let supported = tag == pair.1 && confidence >= 0.65;
            let evidence = if pair.1 == SHOP {
                matches!(follows, 7 | 8)
            } else {
                matches!(follows, 10 | 2)
            };
            let repeated = i + 2 * pair.0 < c.len()
                && words[i..i + pair.0] == words[i + pair.0..i + 2 * pair.0];
            if (repeated || supported || evidence || state != 0 && pair.0 == 2)
                && !matches!(follows, 17)
                && !matches!(
                    words[i + pair.0].as_str(),
                    "رو" | "را" | "were" | "yesterday"
                )
            {
                hint.head = pair.0;
                hint.kind = Some(if pair.1 == SHOP { Bullet } else { Task });
                state = pair.1;
                next = i + pair.0;
                continue;
            }
        }
        if at_boundary
            && ((tag == NOTE && confidence > 0.8 && c[i] == 14 && c.get(i + 1) == Some(&15))
                || matches!(
                    (word, second),
                    ("حتما" | "حتماً", "قبل" | "بعد" | "یادت")
                ))
        {
            hint.kind = Some(Important);
            hint.stop = true;
            state = 0;
            continue;
        }
        if at_boundary
            && matches!(
                (word, second),
                ("به", "نظرت" | "نظرتون" | "نظرشما")
                    | ("آیا", _)
                    | ("do", "you")
                    | ("can", "we")
                    | ("what", "do")
                    | ("how", "can")
            )
        {
            hint.kind = Some(Question);
            hint.stop = true;
            state = 0;
            continue;
        }
        if state == 0 {
            continue;
        }
        let prev = if i > 0 { c[i - 1] } else { 23 };
        if i > next
            && (matches!(c[i], 16 | 18)
                || matches!(word, "برای" | "for") && matches!(second, "انجام" | "the" | "this")
                || matches!(word, "به" | "what") && matches!(second, "نظرت" | "do"))
        {
            hint.stop = true;
            state = 0;
            continue;
        }
        let compound = i > 0 && compound_pair(&words[i - 1], word);
        let starts_compound = second != "" && compound_pair(word, second);
        hint.compound = compound;
        hint.split = !compound
            && i >= next
            && match state {
                SHOP => {
                    (matches!(c[i], 7 | 8) || starts_compound)
                        && (prev != 8 || i == next)
                        && tag == ITEM
                        && confidence > 0.50
                }
                TODO => {
                    matches!(c[i], 10 | 2)
                        && (prev != 11 || i == next)
                        && ((tag == TASK && confidence > 0.58)
                            || (c[i] == 10 && c.get(i + 1) == Some(&12)))
                }
                _ => false,
            };
    }
    refine(words, raw, offsets, &mut hints);
    hints
}

#[path = "bigru.rs"]
mod bigru;
// Never carry context between recordings. Explicit markers and known compounds
// keep priority over recurrent predictions.
fn refine(words: &[String], raw: &str, offsets: &[Range<usize>], hints: &mut [Hint]) {
    let mut base = 0;
    while base < words.len() {
        let end = (base + 1..words.len())
            .find(|&i| raw[offsets[i - 1].end..offsets[i].start].contains("\n\n"))
            .unwrap_or(words.len());
        let w = &words[base..end];
        let h = &mut hints[base..end];
        let ids = w
            .iter()
            .enumerate()
            .map(|(i, s)| {
                bigru::ids(
                    s,
                    class(s),
                    if i == 0 {
                        ""
                    } else {
                        &raw[offsets[base + i - 1].clone()]
                    },
                )
            })
            .collect::<Vec<_>>();
        let pred = bigru::predict(&ids);
        let mut active = 0;
        let mut first = 0;
        for i in 0..w.len() {
            let (tag, p) = pred[i];
            if i < first {
                continue;
            }
            let pair_compound = i > 0 && compound_pair(&w[i - 1], &w[i]);
            if pair_compound {
                h[i].compound = true;
                h[i].split = false;
            }
            let at_boundary = i == 0
                || raw[offsets[base + i - 1].clone()]
                    .ends_with(['.', '?', '!', '؟', '؛', ';', ':', '…'])
                || raw[offsets[base + i - 1].end..offsets[base + i].start].contains('\n');
            if at_boundary && h[i].head == 0 && matches!(tag, 1 | 2) && p > 0.92 {
                // A new heading must be followed by multiple predicted items of its type.
                let want = tag + 2;
                let mut items = (i + 1..w.len().min(i + 20))
                    .take_while(|&k| !matches!(pred[k].0, 1 | 2 | 5 | 7))
                    .filter(|&k| pred[k].0 == want && pred[k].1 > 0.78);
                if let (Some(a), Some(_)) = (items.next(), items.next()) {
                    if a - i <= 6 {
                        let title = w[i..a].join(" ");
                        let spoken = matches!(
                            title.as_str(),
                            "فردا باید"
                                | "امروز باید"
                                | "باید"
                                | "یادم باشه"
                                | "i need to"
                                | "we need to"
                                | "today i have to"
                                | "tomorrow i need to"
                                | "remember to"
                        );
                        let list = matches!(
                            w[i].as_str(),
                            "shopping"
                                | "grocery"
                                | "packing"
                                | "groceries"
                                | "things"
                                | "what"
                                | "supplies"
                                | "items"
                                | "خریدهای"
                                | "خریدای"
                                | "وسایل"
                                | "چیزهایی"
                                | "چیزایی"
                                | "لیست"
                                | "فهرست"
                                | "خرید"
                        );
                        let jobs = matches!(
                            w[i].as_str(),
                            "tasks"
                                | "action"
                                | "today's"
                                | "tomorrow's"
                                | "errands"
                                | "checklist"
                                | "to"
                                | "things"
                                | "plan"
                                | "next"
                                | "کارای"
                                | "کارهای"
                                | "کارها"
                                | "کارام"
                                | "وظایف"
                                | "برنامه"
                                | "کارهایی"
                                | "فهرست"
                                | "لیست"
                        );
                        if spoken && tag == 2 && (i == 0 || active != 0) {
                            h[i].chain = a - i;
                        } else if tag == 1 && list || tag == 2 && jobs {
                            h[i].head = a - i;
                            h[i].kind = Some(if tag == 1 { Bullet } else { Task });
                            h[i].stop = false;
                        }
                    }
                }
            }
            if h[i].head > 0 {
                active = if h[i].kind == Some(Task) { 4 } else { 3 };
                first = i + h[i].head;
                continue;
            }
            if h[i].stop {
                active = 0;
                continue;
            }
            if active == 0 {
                continue;
            }
            let c = context_class(w, i);
            let prev_class = if i == 0 { 23 } else { context_class(w, i - 1) };
            let prev_word = if i == 0 { "" } else { w[i - 1].as_str() };
            let proper_after_relation = i > 0
                && matches!(
                    prev_word,
                    "uncle" | "aunt" | "cousin" | "grandma" | "grandpa" | "mr" | "mrs" | "ms" | "dr"
                )
                && raw[offsets[base + i].clone()]
                    .chars()
                    .next()
                    .is_some_and(char::is_uppercase);
            if i > first && tag == 7 && p > 0.97 && matches!(c, 16 | 17) {
                h[i].stop = true;
                active = 0;
                continue;
            }
            let object_after_verb = prev_class == 10 && matches!(c, 7 | 8 | 9 | 22);
            let starts_compound = i + 1 < w.len() && compound_pair(&w[i], &w[i + 1]);
            let food_word = active == 3 && matches!(c, 7 | 8);
            let compound_start = active == 3
                && starts_compound
                && (!matches!(c, 9 | 11) || matches!(w[i].as_str(), "without" | "بدون"));
            let next_word = w.get(i + 1).map_or("", String::as_str);
            let action_start = active == 4
                && (c == 10
                    || matches!(
                        w[i].as_str(),
                        "sign" | "امضا" | "امضای" | "تعمیر" | "خرید"
                    )
                    || matches!(
                        (w[i].as_str(), next_word),
                        ("water" | "feed" | "walk", "the" | "my" | "our")
                    ));
            let starts_item = food_word || compound_start || action_start;
            let threshold = if compound_start {
                0.20
            } else if starts_item {
                0.50
            } else {
                0.91
            };
            if (tag == active || starts_item)
                && p > threshold
                && !h[i].compound
                && c != 13
                && !object_after_verb
                && !proper_after_relation
            {
                // Ambiguous final descriptors stay with their noun unless evidence is strong.
                let tail = i + 1 == w.len() || h[i + 1].head > 0 || h[i + 1].stop;
                let prev = if i == 0 { "" } else { w[i - 1].as_str() };
                if active == 3
                    && !(tail && c == 0 && p < 0.9995)
                    && !matches!(
                        prev,
                        "fresh"
                            | "دانه"
                            | "مایع"
                            | "یک"
                            | "دو"
                            | "three"
                            | "two"
                            | "phone"
                            | "travel"
                    )
                {
                    h[i].split = true;
                } else if active == 4
                    && !matches!(class(prev), 11)
                    && i + 1 < w.len()
                    && !matches!(c, 11 | 13 | 12 | 4 | 22)
                {
                    h[i].split = true;
                }
            }
            if i > first
                && tag == 0
                && p > 0.995
                && active == 3
                && !matches!(c, 7 | 8)
                && !starts_compound
            {
                h[i].compound = true;
                h[i].split = false;
            }
        }
        base = end;
    }
}

// Explicit sequence connectors plus a predicted task sequence allow unpunctuated
// conversational speech to become checkboxes without changing stored word offsets.
pub fn chain(
    raw: &str,
    w: &[String],
    spans: &[Range<usize>],
    h: &[Hint],
    start: usize,
) -> Option<(usize, Vec<Block>)> {
    let skip = h[start].chain;
    if skip == 0 {
        return None;
    }
    let mut i = start + skip;
    let mut j = i + 1;
    let mut out = vec![];
    loop {
        let stop = j >= w.len()
            || raw[spans[j - 1].end..spans[j].start].contains("\n\n")
            || raw[spans[j - 1].clone()].ends_with(['.', '؟', '?', '!'])
            || h[j].head > 0
            || matches!(h[j].kind, Some(Question | Important));
        let mut len = 0;
        if !stop {
            for sep in [
                "راستی یادم نره",
                "بعد از اون",
                "و بعد",
                "بعدش",
                "بعدشم",
                "بعد",
                "در آخر",
                "همچنین",
                "and then",
                "after that",
                "then",
                "finally",
                "next",
            ] {
                let n = sep.split_whitespace().count();
                if j + n < w.len()
                    && w[j..j + n]
                        .iter()
                        .map(String::as_str)
                        .eq(sep.split_whitespace())
                    && !raw[spans[j].end..spans[j + n].start].contains("\n\n")
                {
                    len = n;
                    break;
                }
            }
        }
        if stop || len > 0 {
            if j - i > 18 {
                return None;
            }
            out.push(Block {
                kind: Task,
                range: spans[i].start..spans[j - 1].end,
                number: 0,
            });
            if stop {
                break;
            }
            i = j + len;
            j = i;
        }
        j += 1;
    }
    (out.len() > 1).then_some((j, out))
}
