"""Generate bilingual weakly labelled note sequences locally. The first token of each
segment gets its type. Remaining tokens get 0. No user recordings are read."""
import random,sys,collections,re
from pathlib import Path
rng=random.Random(74193)
pool=collections.defaultdict(list)
for row in Path(sys.argv[1]).read_text().splitlines():
    l,y,s=row.split('\t')
    if 1<=len(s.split())<=10 and not re.search(r'[|\t\n]',s):
        pool[l,int(y)].append(s)
def pick(s):return rng.choice(s.split('|'))
seen=set()
with open(sys.argv[2],'w') as f:
 for lang in ['en-US','fa-IR']:
    fa=lang=='fa-IR'
    def either(en,ir):return (ir if fa else en).split('|')
    shop=either('shopping list|grocery list|groceries|packing list|my shopping list|things to buy|what to buy|shopping for today|shopping for tomorrow|packing checklist|things to pack|items to buy|supplies','لیست خرید|فهرست خرید|لیست خریدم|خریدهای امروز|خریدهای فردا|خریدای فردا|وسایل سفر|لیست وسایل|وسایل لازم|چیزهایی که باید بخرم|چیزایی که باید بخرم|خرید امروز|خرید فردا')
    todo=either("tasks|tasks tomorrow|my tasks|today's tasks|tomorrow's tasks|action items|errands|to do list|todo list|to-do list|things to do|things to do today|things to do tomorrow|today's checklist|checklist|plan for tomorrow|next steps|tomorrow I need to|today I have to|I need to|we need to|remember to","کارهای فردا|کارهای امروز|کارای فردا|کارهای من|کارای امروز|کارهای امشب|کارهای هفته|لیست کارها|لیست کارام|وظایف امروز|وظایف فردا|کارهایی که باید انجام بدم|برنامه فردا|برنامه امروز|فردا باید|امروز باید|باید|یادم باشه|کارام|کارها|فهرست کارها")
    food=either('milk|eggs|bread|coffee|olive oil|tea|black tea|green tea|ice cream|peanut butter|brown rice|rice|pasta|noodles|salt|sugar|yogurt|apples|oranges|bananas|cereal|tomatoes|lettuce|oat milk|almond milk|cream cheese|cheese|fish|chicken|juice|orange juice|potatoes|soap|paper towels|toothpaste|shampoo|cucumbers|water|sparkling water|chocolate|passport|socks|wallet|sunscreen|phone charger|charger|keys|towel|laptop|camera|shoes|tickets|a jacket|a bottle of water|two eggs|three apples','شیر|نان|نون|تخم مرغ|تخم‌مرغ|ماست|کره|عسل|شکر|نمک|گوجه فرنگی|گوجه|خیار|برنج|مرغ|گوشت|ماهی|چای|چای سبز|روغن زیتون|روغن|سیب زمینی|سیب|موز|پرتقال|پنیر|پنیر محلی|شیر کم چرب|شیر پرچرب|شکلات|قهوه|آب|آب معدنی|آب پرتقال|بستنی|صابون|مسواک|خمیر دندان|شامپو|دستمال کاغذی|نان سنگک|نان بربری|گذرنامه|پاسپورت|شارژر|شارژر گوشی|مدارک|کیف پول|جوراب|کفش|حوله|عینک|لباس|لپتاپ|دو تا نون|سه تا سیب')
    body=either('I went to the market|we had a good meeting|my shopping list is at home|we discussed the tasks yesterday|the day was great|I got home late|thanks for listening|that is all for today|we can talk about this later|I read the report yesterday|the project is going well|these are my notes|we were talking about work|we finished the meeting|I want to talk about my plans','امروز جلسه داشتیم|همه چیز خوب بود|درباره کارهای فردا حرف زدیم|دیروز رفتم بیرون|این لیست خرید من بود|همه کارها رو انجام دادم|این هم از امروز|دیگه چیزی نمونده|پروژه خوب پیش میره|امروز روز شلوغی بود|راستی یه چیز دیگه|ممنون که گوش کردید|امروز میخوام درباره برنامه صحبت کنم|امروز خیلی خسته شدم')
    people=either('Ben|Kim|Alex|the doctor|the client|my sister|the bank|my manager|mom|our team|the hotel|the dentist|the office|Daniel|Rachel','حسین|امین|سارا|پدرم|دکتر|مادرم|دوستم|دفتر|مدیر|شرکت|مشتری|رضا|نازنین|دانشگاه|بانک|تیم')
    docs=either('report|proposal|email|draft|documents|photos|presentation|invoice|contract|slides|letter|plan|files|budget|design','طرح|گزارش|پروژه|فایل|عکس|قرارداد|پیشنهاد|نامه|مدارک|فاکتور|اسلاید|ایمیل|بودجه')
    jobs=either('call @|call @|email @|send the %|send % to @|book a room|visit @|finish the %|check the %|pay the bill|pay rent|pay the gas bill|pay the electricity bill|pay the invoice|book tickets|buy tickets|buy $|review the %|prepare the %|clean the house|go to the bank|pick up the package|make an appointment|schedule a meeting|print the %|write the %|wash the car|meet @|update the %|contact @|reply to @|take the car to the shop|renew my passport|order $|get $|go shopping','تماس با @|تماس با @|ارسال %|ارسال % برای @|خرید $|خرید بلیت|رزرو بلیط|رزرو هتل|پرداخت قبض آب|پرداخت قبض برق|پرداخت اجاره|پرداخت قبض تلفن|پرداخت قبض گاز|پرداخت قسط|تمدید بیمه|بررسی %|نوشتن %|تحویل %|گرفتن وقت دکتر|رفتن به بانک|پیگیری %|چاپ %|آماده کردن %|تمیز کردن خانه|جواب دادن به @|خرید بلیط قطار|ثبت نام کلاس|زنگ به @|مراجعه به @|دیدار با @|تهیه %')
    spoken=either('call @|get $|send the %|pay rent|make dinner|go to the bank|finish the %|pick up $|buy $|meet @|book a flight|check the %|wash the dishes|email @|pay the bills','به @ زنگ بزنم|برم بانک|برم خرید|% رو بفرستم|$ بخرم|% رو تموم کنم|قبض رو پرداخت کنم|برم دکتر|با @ تماس بگیرم|% رو آماده کنم|بلیط بگیرم|به @ پیام بدم|% رو بررسی کنم|برم سر کار|خونه رو تمیز کنم|به @ سر بزنم|وقت بگیرم')
    bridge=either('then|and then|after that|next|also|and|finally','بعد|بعدش|بعدشم|و بعد|و|همچنین|راستی یادم نره|در آخر|بعد از اون')
    def job(sp=False):
        return rng.choice(spoken if sp else jobs).replace('@',rng.choice(people)).replace('%',rng.choice(docs)).replace('$',rng.choice(food))
    def section(t):
        h=rng.choice(todo if t else shop)
        sp=h.endswith(('باید','باشه',' to'))
        segments=[(2 if t else 1,h)]
        for i in range(rng.randint(2,6)):
            if i and sp and rng.random()<.85:segments.append((0,rng.choice(bridge)))
            elif i and rng.random()<.12:segments.append((0,'و' if fa else 'and'))
            if t:
                val=rng.choice(pool[lang,4]) if not sp and rng.random()<.09 else job(sp)
            else:val=rng.choice(pool[lang,3]) if rng.random()<.22 else rng.choice(food)
            segments.append((4 if t else 3,val))
        return segments
    total=0;tokens=0
    while total<55000:
        parts=[]
        if rng.random()<.30:parts.append((7,rng.choice(body)))
        typ=rng.randrange(10)
        if typ<8:
            parts+=section(typ%2)
            if typ<4:parts+=section(1-typ%2)
        else:
            parts.append((7,rng.choice(pool[lang,0])))
            if typ==9:parts.append((7,rng.choice(body)))
        if rng.random()<.23:parts.append((5,pick('نکته مهم|حتما قبل از جلسه|توجه کنید' if fa else 'important note|remember that|keep in mind')+' '+job()))
        if rng.random()<.28:parts.append((6,rng.choice(pool[lang,2])))
        elif rng.random()<.18:parts.append((7,rng.choice(body)))
        row=[];labels=[]
        for tag,text in parts:
            words=text.split()
            if not words:continue
            if row and rng.random()<.13:row[-1]+=rng.choice(['.', '،' if fa else ','])
            row.extend(words);labels.extend([tag]+[0]*(len(words)-1))
        key=re.sub(r'[^\w ]','',' '.join(row).lower().replace('\u200c',''))
        if key in seen:continue
        seen.add(key);tokens+=len(row);total+=1
        print(' '.join(row),''.join(map(str,labels)),sep='\t',file=f)
    print(lang,total,tokens)
