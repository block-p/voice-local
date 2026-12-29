"""Read locally extracted MASSIVE 1.1/data. Only train rows go into the optimizer."""
from pathlib import Path
import json,re,sys,collections
output=Path(sys.argv[2])
output.mkdir(parents=True,exist_ok=True)
tasks={'calendar_set','calendar_remove','email_sendemail','alarm_set','alarm_remove','lists_createoradd','lists_remove','transport_ticket','email_addcontact','social_post','takeaway_order'}
questions={'qa_factoid','qa_definition','qa_maths','qa_stock','qa_currency','calendar_query','datetime_query','weather_query','email_query','alarm_query','lists_query','transport_query','email_querycontact'}
counts=collections.Counter()
seen=set()
for partition in ['train','dev','test']:
 with (output/(partition+'.tsv')).open('w') as f:
  for lang in ['en-US','fa-IR']:
   for line in (Path(sys.argv[1])/(lang+'.jsonl')).open():
    r=json.loads(line)
    if r['partition']!=partition:continue
    intent=r['intent']
    pairs=[(1 if intent in tasks else 2 if intent in questions else 0,r['utt'])]
    for slot,text in re.findall(r'\[(\w+)\s*:\s*([^\]]+)\]',r['annot_utt']):
     if slot in ('food_type','ingredient','drink_type','coffee_type'):pairs.append((3,text))
     elif slot=='event_name' and intent=='calendar_set':pairs.append((4,text))
    for label,text in pairs:
     text=' '.join(text.lower().replace('ي','ی').replace('ك','ک').replace('\u200c','').split())
     key=re.sub(r'[^\w]+',' ',text).strip()
     if not key or key in seen:continue
     seen.add(key)
     counts[partition,lang,label]+=1
     print(lang,label,text,sep='\t',file=f)
for part in ['train','dev','test']:
 for lang in ['en-US','fa-IR']:
  c=[counts[part,lang,k] for k in range(5)]
  print(part,lang,sum(c),c)
