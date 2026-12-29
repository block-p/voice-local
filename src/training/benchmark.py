"""Output comparison on synthetic notes and author-written challenges.
The two binaries consume one line of speech text and return Markdown with | for LF."""
import re,random,subprocess,sys
from collections import Counter,defaultdict
from pathlib import Path
normalize=lambda text: re.sub(r'[^\w ]','',' '.join(text.split()).lower().replace('\u200c',''))
train={normalize(s.split('\t')[0]) for s in Path(sys.argv[1]).read_text().splitlines()}
pool=defaultdict(list)
for s in Path(sys.argv[2]).read_text().splitlines():
 l,y,v=s.split('\t')
 if 1<=len(v.split())<=3 and not re.search('[|.,،؟?!]',v):pool[l,int(y)].append(v)
rng=random.Random(1357921)
cases={}
def add(lang,typ,x,y):
 key=normalize(x)
 if key in train or key in cases:return False
 cases[key]=(lang,typ,x,y)
 return True
def section(title,items,prefix):
 return '# '+title+'||'+'|'.join(prefix+s for s in items)
for lang in ['en-US','fa-IR']:
 fa=lang=='fa-IR'
 def names(a,b):return (b if fa else a).split('|')
 goods=names('dates|walnuts|blueberries|spinach|coffee beans|dish soap|milk|fresh bread|eggs|cookies|pasta|olive oil|carrots|lettuce|apples|tuna|lemons|onions|bread|sparkling water','خرما|گردو|بادام|اسفناج|دانه قهوه|مایع ظرفشویی|شیر|نان تازه|تخم مرغ|بیسکویت|ماکارونی|روغن زیتون|هویج|کاهو|سیب|تن ماهی|لیمو|پیاز|نان|آب گازدار')
 jobs=names('call Taylor|pay the phone bill|book train tickets|review the blueprint|email Leo|water the plants|buy stamps|visit uncle Joe|send the pictures|order a cake|pick up the laundry|wash the windows|return the books|check the mail|change the sheets|write a summary','تماس با پریسا|پرداخت قبض موبایل|رزرو قطار|بررسی نقشه|ایمیل به یوسف|آبیاری گلدان ها|خرید تمبر|دیدار با عمو|ارسال تصاویر|سفارش کیک|گرفتن لباس از خشکشویی|شستن پنجره ها|پس دادن کتاب ها|بررسی نامه ها|تعویض ملافه|نوشتن خلاصه')
 for typ in ['shopping','tasks','mixed','corpus','paragraph']:
  done=0
  while done<100:
   a=rng.choice(names('shopping list|grocery list|things to buy|my shopping list','لیست خرید|فهرست خرید|خریدهای امروز|لیست خریدم'))
   b=rng.choice(names('tasks tomorrow|action items|things to do|my tasks','کارهای فردا|کارای امروز|لیست کارها|برنامه امروز'))
   g=rng.sample(pool[lang,3] if typ=='corpus' else goods,rng.randint(3,5))
   t=rng.sample(jobs,rng.randint(2,4))
   x=' '.join([a,*g]);y=section(a,g,'- ')
   if typ=='tasks':x=y=''
   if typ in ['tasks','mixed']:
    x=(x+' '+' '.join([b,*t])).strip()
    y=(y+'||' if y else '')+section(b,t,'- [ ] ')
   if typ=='paragraph':
    x=y=(f'دیروز برای {g[0]} و {g[1]} رفتم فروشگاه. {g[2]} هم خریدم.' if fa else f'I went out for {g[0]} and {g[1]} yesterday. I also bought {g[2]}.')
   done+=add(lang,typ,x,y)
for row in Path(__file__).with_name('challenges.tsv').read_text().splitlines():
 l,x,y=row.split('\t')
 assert add(l,'challenge',x,y),x
def score(binary):
 text=''.join(x+'\n' for l,t,x,y in cases.values())
 pred=subprocess.check_output([binary],input=text,text=True).splitlines()
 assert len(pred)==len(cases)
 result=defaultdict(Counter)
 for (l,t,x,y),p in zip(cases.values(),pred):
  gold=Counter(filter(bool,y.split('|')));got=Counter(filter(bool,p.split('|')))
  for group in [t,'all']:
   result[l,group].update(n=1,exact=int(y==p),tp=sum((gold&got).values()),gold=sum(gold.values()),got=sum(got.values()))
 for key,r in result.items():
  print(binary,*key,r['exact'],r['n'],round(200*r['tp']/(r['gold']+r['got']),2))
 return pred
old=score(sys.argv[3])
if len(sys.argv)>4:
 new=score(sys.argv[4])
 for (l,t,x,y),a,b in zip(cases.values(),old,new):
  if t=='challenge' and a!=b:print('gain' if b==y else 'loss' if a==y else 'changed',x,'=>',b)
