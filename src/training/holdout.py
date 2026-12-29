"""Final comparison on fresh, unpunctuated bilingual examples and ordinary prose."""
import random,sys,subprocess,re
from collections import Counter
from pathlib import Path
rng=random.Random(938004)
def norm(s):return re.sub(r'[^\w ]','',' '.join(s.split()).lower().replace('\u200c',''))
seen={norm(s.split('\t')[0]) for s in Path(sys.argv[1]).read_text().splitlines()}
for lang in ['fa','en']:
 fa=lang=='fa'
 def words(en,ir):return (ir if fa else en).split('|')
 g=words('radishes|avocados|black pepper|eggs|milk|lentils|yogurt|chicken|spinach leaves|dishwasher tablets|green tea|soda|basil|lemon juice|apricots|butter|honey|paper towels|raisins|asparagus|bread|coffee|oranges|yellow cheese','تربچه|آووکادو|فلفل سیاه|تخم مرغ|شیر|عدس|ماست|مرغ|برگ اسفناج|قرص ماشین ظرفشویی|چای سبز|نوشابه|ریحان|آب لیمو|زردآلو|کره|عسل|دستمال کاغذی|کشمش|مارچوبه|نان|قهوه|پرتقال|پنیر زرد')
 j=words('call Robin|pay the water bill|email Yasmin|book the venue|send the receipt|renew the lease|sign the agreement|pick up my prescription|prepare dinner|return the jacket|buy a suitcase|visit my brother|wash the towels|check the calendar|scan the documents|fix the bike|write the introduction|edit the photos|reserve a table|contact the mechanic','تماس با نادر|پرداخت قبض آب|ارسال پیام برای یاسمین|رزرو سالن|ارسال رسید|تمدید اجاره|امضای توافقنامه|گرفتن دارو|تهیه شام|پس دادن کاپشن|خرید چمدان|دیدار با برادرم|شستن حوله ها|بررسی تقویم|اسکن مدارک|تعمیر دوچرخه|نوشتن مقدمه|ویرایش عکس ها|رزرو میز|تماس با تعمیرکار')
 cases={}
 for group in range(5):
  n=0
  while n<60:
   a=rng.choice(words('grocery list|things to buy|shopping list','لیست خرید|فهرست خرید|خریدهای فردا'))
   b=rng.choice(words('action items|tasks today|things to do tomorrow|my tasks','کارای فردا|کارهای امروز|وظایف فردا|لیست کارها'))
   goods=rng.sample(g,rng.randint(3,6));tasks=rng.sample(j,rng.randint(2,5))
   if group==4:
    x=y=(f'وقتی برای {goods[0]} رفتم {goods[1]} هم دیدم. امروز خرید خوبی داشتم.' if fa else f'I saw {goods[1]} when I went out for {goods[0]}. The store was almost empty.')
   else:
    shop=(' '.join([a,*goods]),'# '+a+'||'+'|'.join('- '+v for v in goods))
    todo=(' '.join([b,*tasks]),'# '+b+'||'+'|'.join('- [ ] '+v for v in tasks))
    seq=[[shop],[todo],[shop,todo],[todo,shop]][group]
    x=' '.join(s[0] for s in seq);y='||'.join(s[1] for s in seq)
   if norm(x) in seen:continue
   cases[x]=y;seen.add(norm(x));n+=1
 def run(app):
  pred=subprocess.check_output([app],input='\n'.join(cases)+'\n',text=True).splitlines()
  assert len(pred)==len(cases)
  hits=tp=gold=got=0
  for i,(y,p) in enumerate(zip(cases.values(),pred)):
   a=Counter(filter(bool,y.split('|')));b=Counter(filter(bool,p.split('|')))
   hits+=p==y;tp+=sum((a&b).values());gold+=sum(a.values());got+=sum(b.values())
  score=2*tp/(gold+got)
  prose=sum(a==b for a,b in zip(list(cases.values())[-60:],pred[-60:]))
  print(lang,app,'exact',hits,'/',len(pred),'F1',round(score*100,2),'prose',prose,'/60')
  return hits,score,prose
 old=run(sys.argv[2]);candidate=run(sys.argv[3])
 assert candidate[0]>old[0] and candidate[1]>old[1] and candidate[2]>=old[2]
