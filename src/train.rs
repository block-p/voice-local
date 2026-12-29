use super::context::*;
use super::features::norm;
pub fn train() {
    let mut seed = 913u32;
    let mut rand = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % n
    };
    let mut data = Vec::new();
    // Generate bilingual training sequences with varying item counts, transitions and fillers.
    for lang in 0..2 {
        let (shops, todos, foods, jobs, notes, body) = if lang == 0 {
            (
                "shopping list|grocery list|packing list|groceries",
                "tasks|tasks today|tasks tomorrow|action items|today's tasks|to-do list|tomorrow's tasks",
                "butter|rice|green tea|olive oil|eggs|socks|yogurt|paper towels|coffee|soap|oat milk|honey|peanut butter|oranges|sugar|brown rice|bananas|cereal|cheese fresh",
                "email the team|book a meeting|submit the invoice|visit mom|buy socks|call Sarah|pick up the keys|check my email|pay the rent|send the slides|clean the office|review the report|book tickets",
                "important note save a backup|remember that the train leaves soon",
                "we talked about the shopping list yesterday|I forgot my tasks at home|the meeting was great|it is important to remember that|my shopping list is empty|we went shopping today|we discussed tasks today at work|this was a long day|I like bread and butter|we should call them later",
            )
        } else {
            (
                "لیست خرید|فهرست خرید|لیست خریدم",
                "کارهای امروز|کارای فردا|وظایف امروز|لیست کارها|فهرست کارها|کارهای امشب|کارهای فردا",
                "برنج|گوجه فرنگی|تخم مرغ|ماست|سیب زمینی|چای سبز|گوشت|روغن زیتون|پنیر محلی|ماهی|میوه|تخم‌مرغ|هویج|شیر کم چرب|قهوه|صابون|سنگک|قارچ",
                "رزرو هتل|تماس با مریم|پرداخت قبض تلفن|تهیه گزارش|خرید بلیط قطار|ارسال ایمیل|خرید میوه|رفتن به بانک|بررسی پروژه|تحویل نامه|گرفتن وقت دکتر|زنگ به مادر|ثبت نام کلاس",
                "نکته مهم جلسه ساعت هشت است|حتما قبل از سفر تماس بگیر|توجه کنید فردا جلسه داریم",
                "من امروز رفتم بیرون|درباره کارهای فردا صحبت کردیم|این لیست خرید من بود|کارهای امروز را انجام دادم|امروز جلسه داریم|تخم مرغ تازه بود|خرید خوبی بود|برای انجام پروژه چند مرحله داریم|این نکته مهم بود|ما فردا درباره برنامه صحبت میکنیم",
            )
        };
        let parts =
            [shops, todos, foods, jobs, notes, body].map(|s| s.split('|').collect::<Vec<_>>());
        for _ in 0..220 {
            let mut seq = vec![];
            if rand(2) == 1 {
                seq.push(5)
            }
            for _ in 0..1 + rand(3) {
                let t = rand(2);
                seq.push(t);
                for _ in 0..2 + rand(5) {
                    seq.push(t + 2)
                }
            }
            seq.push(4 + rand(2));
            let mut c = vec![];
            let mut tags = vec![];
            let mut states = vec![];
            let mut state = 0;
            for p in seq {
                let text = parts[p][rand(parts[p].len())];
                if (p == 2 || p == 3) && rand(5) == 0 {
                    c.push(13);
                    tags.push(BODY);
                    states.push(state);
                }
                for (j, w) in text.split_whitespace().enumerate() {
                    c.push(class(&norm(w)));
                    tags.push(if j == 0 {
                        [SHOP, TODO, ITEM, TASK, NOTE, BODY][p]
                    } else {
                        BODY
                    });
                    states.push(state);
                    if j == 0 {
                        state = match p {
                            0 => 1,
                            1 => 2,
                            4 | 5 => 0,
                            _ => state,
                        };
                    }
                }
            }
            for i in 0..c.len() {
                data.push((input(&c, i, states[i]), tags[i]));
            }
        }
    }
    // Mix annotated foods and calendar event spans into the same local context windows.
    for (k, line) in include_str!("training/slots.txt").lines().enumerate() {
        let mut f = line.split_whitespace();
        let fa = f.next() == Some("fa-IR");
        let food = f.next() == Some("3");
        let mut c = if food {
            vec![1, 2]
        } else if fa {
            vec![3, 4]
        } else {
            vec![5, 6]
        };
        let mut tags = vec![if food { SHOP } else { TODO }, BODY];
        let state = if food { SHOP } else { TODO };
        let mut slot = f.map(|s| s.parse::<usize>().unwrap()).collect::<Vec<_>>();
        if slot[0] == 0 && k % 2 == 0 {
            slot[0] = if food { 7 } else { 10 };
        }
        let tag = if food { ITEM } else { TASK };
        let neighbor = if food { vec![7] } else { vec![10, 11, 12] };
        for span in [&neighbor, &slot, &neighbor] {
            for (i, &w) in span.iter().enumerate() {
                c.push(w);
                tags.push(if i == 0 { tag } else { BODY });
            }
        }
        for i in 0..c.len() {
            data.push((input(&c, i, if i == 0 { 0 } else { state }), tags[i]));
        }
    }
    let mut a = [[0f32; H]; INPUTS];
    let mut b = [[0f32; OUT]; H];
    for w in a.iter_mut().flatten().chain(b.iter_mut().flatten()) {
        *w = (rand(2001) as f32 - 1000.) * 0.00015;
    }
    for epoch in 0..14 {
        for i in (1..data.len()).rev() {
            data.swap(i, rand(i + 1));
        }
        for &(x, y) in &data {
            let mut h = [0f32; H];
            let mut z = [0f32; OUT];
            for k in x {
                for j in 0..H {
                    h[j] += a[k][j]
                }
            }
            for j in 0..H {
                h[j] = h[j].tanh();
                for k in 0..OUT {
                    z[k] += h[j] * b[j][k]
                }
            }
            let e = z.map(f32::exp);
            let sum = e.iter().sum::<f32>();
            let dz = std::array::from_fn::<_, OUT, _>(|k| {
                ((k == y) as u8 as f32 - e[k] / sum) * 0.045 / (1. + epoch as f32 * 0.15)
            });
            for j in 0..H {
                let mut d = 0.;
                for k in 0..OUT {
                    d += b[j][k] * dz[k];
                    b[j][k] += h[j] * dz[k];
                }
                for k in x {
                    a[k][j] += d * (1. - h[j] * h[j]);
                }
            }
        }
    }
    let qa = a.map(|row| row.map(|w| (w * 4096.).round() as i16));
    let qb = b.map(|row| row.map(|w| (w * 4096.).round() as i16));
    std::fs::write(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("network.rs"),
        format!("static A:[[i16;H];INPUTS]={qa:?}; static B:[[i16;OUT];H]={qb:?};"),
    )
    .unwrap();
}
