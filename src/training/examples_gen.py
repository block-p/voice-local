"""Generate the bilingual style examples consumed by build.rs.

The runtime classifier is intentionally small (hashed features + one hidden
layer).  This file keeps its training set broad and balanced across every
Markdown block kind instead of only shopping/task phrases.  Run:

    python3 src/training/examples_gen.py > src/examples.tsv

Nothing here reads recordings or external services.
"""
import random
from pathlib import Path

rng = random.Random(20261230)


def add_all(dst, items, limit=650):
    for item in items:
        if len(dst) >= limit:
            break
        text = " ".join(str(item).split())
        if text:
            dst.add(text)


def sample_templates(dst, templates, slots, limit=650):
    """Expand templates against slot lists, then add random combinations."""
    items = []
    for tpl in templates:
        keys = [k for k in slots if "{" + k + "}" in tpl]
        if not keys:
            items.append(tpl)
            continue
        stack = [tpl]
        for k in keys:
            stack = [s.replace("{" + k + "}", str(v)) for s in stack for v in slots[k]]
        items.extend(stack)
    rng.shuffle(items)
    add_all(dst, items, limit)


def pick_words(*banks, n=120):
    out = []
    for i in range(n):
        out.append(" ".join(rng.choice(b) for b in banks))
    return out


# ---------------------------------------------------------------- English
EN = {}
EN["people"] = ["Ali", "Sarah", "Maryam", "the client", "the manager", "my brother",
                "mom", "the team", "the doctor", "the landlord", "Daniel", "Mina",
                "Reza", "Sara", "the dentist", "my sister", "the office", "the bank"]
EN["docs"] = ["the report", "the invoice", "the contract", "the budget", "the design",
              "the slides", "the email", "the passport", "the tickets", "the package",
              "the keys", "the proposal", "the schedule", "the photos", "the presentation",
              "the summary", "the plan", "the receipt", "the form", "the documents"]
EN["places"] = ["the bank", "the office", "the store", "the airport", "the pharmacy",
                "the gym", "the post office", "the dentist", "the market", "the library",
                "the station", "the hotel", "the client", "school"]
EN["foods"] = ["milk", "bread", "eggs", "cheese", "butter", "rice", "yogurt", "apples",
               "oranges", "bananas", "tomatoes", "potatoes", "onions", "chicken", "fish",
               "coffee", "tea", "sugar", "salt", "olive oil", "pasta", "soap",
               "paper towels", "toothpaste", "shampoo", "a jacket", "a charger",
               "the keys", "a towel", "sunscreen"]
EN["times"] = ["today", "tomorrow", "Friday", "Monday", "next week", "tonight",
               "this afternoon", "before noon", "after work", "on Saturday"]
EN["topics"] = ["the shopping list", "the tasks", "the project", "the meeting", "the budget",
                "the trip", "the report", "the schedule", "the plan", "the invoice",
                "the new design", "the presentation", "the tickets", "the move"]
EN["adjs"] = ["good", "busy", "quiet", "useful", "difficult", "long", "short", "great",
              "expensive", "simple", "important", "urgent", "ready", "late"]
EN["nouns_adv"] = ["speed", "cost", "privacy", "reliability", "quality", "battery life",
                   "offline support", "security", "simplicity", "flexibility"]
EN["verbs_imp"] = ["call", "email", "message", "text", "visit", "meet"]
EN["verbs_doc"] = ["send", "review", "finish", "check", "update", "prepare", "print",
                   "sign", "read", "share", "submit", "edit", "translate", "save"]
EN["bills"] = ["the rent", "the phone bill", "the electricity bill", "the water bill",
               "the internet bill", "the invoice", "the gas bill", "the mortgage"]

# Body: ordinary narrative, mentions of list words, negatives, greetings.
body = set()
body_curated = [
    "I went to the market yesterday", "We talked about the shopping list at lunch",
    "The meeting went well", "This is a short recording", "I called my mother",
    "It was nice to see you", "I already sent the report", "We discussed the budget",
    "Here is my idea", "I think we should wait", "They have a plan",
    "I finished the shopping", "I do not need to go", "We do not have to change anything",
    "We needed to leave early", "Yesterday I had to call Ali", "That sounds great",
    "Hello everyone", "Thanks for listening", "This is important to me",
    "I like this project", "We have time tomorrow", "The weather is good",
    "This is my first day", "I have a question", "A note arrived", "My name is Ali",
    "A new project starts today", "I went home", "The team needs support",
    "This is the end", "Okay", "Good morning", "The project is almost ready",
    "I read the report", "I sent it yesterday", "My plan was different",
    "We are going to the park", "I want to explain the idea", "My shopping list is on the table",
    "The shopping list is still in my bag", "We discussed the task list yesterday",
    "I forgot my tasks at home", "She finished her shopping earlier",
    "They talked about the project for an hour", "The grocery store was crowded",
    "We should call them later", "Everyone was tired after the trip",
    "I picked up the kids from school", "The store was almost empty",
    "This is not important", "It is not urgent", "I do not need to buy anything",
    "That is not important", "This is not urgent", "This is not critical",
    "This is not important for the team", "This is not important at all",
    "This is not a big deal", "It is not important", "Nothing important happened",
    "We do not have to finish today", "There is no meeting tomorrow",
    "Nothing is due until next week", "It was already in my bag",
    "We went out for dinner last night", "My brother lives in another city",
    "The train arrived on time", "I heard the news this morning",
    "That was a long meeting", "We still have plenty of time",
    "Today we stayed home", "Today we went to the park", "Today we worked from home",
    "Today we had lunch together", "Today we finished the report",
    "Today we visited the client", "Yesterday we stayed home",
    "Yesterday we worked from home", "Today I stayed home",
    "Today they stayed home", "Today she stayed home", "This morning we stayed home",
    "I found the receipt in my pocket", "He sent the email yesterday morning",
    "I wrote the notes in my notebook", "The office is closed on Friday",
    "We watched a movie after dinner", "The children played in the yard",
    "I need to think about it", "Let me check my calendar later",
    "She is working from home today", "We are planning a trip for next month",
    "The library closes at eight", "It started raining in the afternoon",
    "I bought apples and cream cheese yesterday", "I bought fresh bread this morning",
    "I bought some milk and eggs", "I got some apples from the store",
    "The bread was fresh", "There is milk in the fridge",
    "She brought bread and cheese home", "I had eggs and toast for breakfast",
    "We bought fruit at the market", "He forgot the milk at the store",
    "I needed bread and butter", "They sold fresh bread today",
    "I put the milk in the fridge", "The cheese was very good",
    "We ate chicken and rice for dinner", "I drank coffee after lunch",
    "I bought soap and paper towels", "She bought shampoo and toothpaste",
    "I got fresh bread and cheese", "The apples were on the table",
    "We have bread and eggs at home", "He bought coffee and sugar",
    "My weekend plans changed because of the weather",
    "The team offsite agenda is still being drafted",
    "We reviewed the client feedback summary this morning",
    "The project risks and issues were discussed at the meeting",
    "I need to finish the weekly status report before Friday",
    "She asked a few questions for the interview",
    "The recipe ingredients are on the kitchen counter",
    "We checked the travel checklist before leaving",
    "The budget breakdown looks different now",
    "Next steps and owners will be decided tomorrow",
    "He mentioned the implementation details in his email",
    "The results and discussion section is almost ready",
    "There are some risks and assumptions we should review",
    "I liked the summary of findings",
    "We talked about the next steps and owners after lunch",
    "I talked about the bold text in the report yesterday",
    "She said the code was ready before noon",
    "We discussed the quote from the manager",
    "The heading on the page was missing",
    "I wrote an important note in my notebook",
    "My brother italicized his name on the form",
    "The manager said the important note was on the table",
    "We need to review the quote before signing the contract",
    "We should make sure the code block is documented",
    "The bold text and italic text look fine in the document",
    "I formatted the bold sentence and then saved the file",
    "Please check whether the quote is correct",
    "The code block in the manual is hard to read",
    "He did not mean to use the word quote in his answer",
    "She used italics for the book title in her essay",
    "The word bold appeared in the middle of the paragraph",
    "The editor removed the quote and fixed the heading",
    "Use code for the command and quote for the warning",
    "I forgot to make the heading bold in the draft",
    "The italic word was hard to read on the screen",
    "We saved the code file and closed the editor",
    "He wrote a long quote from the book in his notes",
    "The instructions say to put the title in bold",
    "She asked me to review the code before tomorrow",
    "Everyone liked the quote at the start of the speech",
    "This paragraph mentions a heading and a list",
    "This is an important note for the team",
    "This is an important note for everyone",
    "That is an important note about the budget",
    "This is a note about the meeting",
]
add_all(body, body_curated, 750)
sample_templates(body, [
    "I went to {place} {time}", "We talked about {topic} {time}",
    "I talked about {topic} with {people}", "The {noun} was {adj} {time}",
    "I came back from {place} {time}", "We met {people} {time}",
    "My {topic} is {adj}", "I finished {doc} yesterday", "The meeting {time} was {adj}",
    "Everyone talked about {topic} at lunch",
    "I left {doc} at {place}", "There was no {noun} at {place}",
    "We talked about {topic} for an hour",
    "The {doc} is not ready yet", "I do not know about {topic}",
    "We saw {people} at {place} {time}", "I need to think about {topic} {time}",
    "Nothing happened at {place} {time}", "The weather in {place} was {adj}",
    "I bought {food} {time}", "I bought fresh {food} {time}",
    "I got {food} from {place} {time}", "The {food} was {adj}",
    "There is {food} in the fridge", "We bought {food} and {food2} {time}",
    "She brought {food} home {time}", "I had {food} for breakfast",
    "We needed {food} {time}", "The {food} is on the table",
    "I put {food} in the bag", "He bought {food} and {food2} at the store",
], {
    "place": EN["places"], "time": EN["times"], "topic": EN["topics"],
    "people": EN["people"], "doc": EN["docs"], "noun": EN["nouns_adv"], "adj": EN["adjs"],
    "food": EN["foods"], "food2": EN["foods"],
}, 600)
EN["body"] = body

# Tasks: imperatives, obligations, reminders.
tasks = set()
add_all(tasks, [
    "I need to call Sam", "We need to send the slides", "I have to buy milk",
    "We have to finish the report", "I must reply today", "We must send the invoice",
    "Remember to call the dentist", "Don't forget to pay rent", "Remind me to book a flight",
    "Please send the report", "Please call Sarah", "Schedule a meeting tomorrow",
    "Book a room", "Send the invoice", "Buy some bread", "Call the client",
    "Finish the design", "Review the budget", "Pay the bill", "Email the team",
    "Prepare the slides", "Check the figures", "Update the project plan", "Pick up the kids",
    "I need to finish this today", "Tomorrow I have to go shopping",
    "We need to get this done", "I should call home", "I must book the tickets",
    "Send an email to Sarah", "Book a flight for Friday", "Clean the kitchen",
    "Water the plants", "Take out the trash", "Make an appointment with the dentist",
    "Return the books to the library", "Reserve a table for dinner",
    "Call the bank tomorrow", "Don't forget to send the invitation",
    "Reply to the customer today", "Please review the contract before Friday",
    "Remember to bring the charger", "Make sure you call the manager",
    "Renew the car insurance", "Book a table for six people",
    "Pick up the dry cleaning on Friday",
], 700)
sample_templates(tasks, [
    "{imp} {people} {time}", "Please {imp} {people}", "I need to {docverb} {doc}",
    "We need to {docverb} {doc}", "I have to {docverb} {doc} {time}",
    "We should {docverb} {doc}", "Remember to {docverb} {doc}",
    "Don't forget to {docverb} {doc}", "Remind me to {docverb} {doc}",
    "{time} I need to {docverb} {doc}", "{docverb} {doc}", "{docverb} {doc} please",
    "I must pay {bill} {time}", "Pay {bill} {time}", "Please pay {bill}",
    "{imp} the {place_noun} {time}", "Buy {food} {time}", "Buy some {food}",
    "Don't forget to buy {food}", "I need to buy {food}", "We have to buy {food} {time}",
    "Visit {people} {time}", "Meet {people} {time}", "Bring {food} {time}",
    "Pick up {food} from the store", "Check {doc} {time}",
], {
    "imp": ["call", "email", "visit", "meet", "message", "text"],
    "people": EN["people"], "time": EN["times"], "docverb": EN["verbs_doc"],
    "doc": EN["docs"], "bill": EN["bills"], "food": EN["foods"],
    "place_noun": ["kitchen", "bathroom", "office", "car", "garden", "garage"],
}, 650)
EN["task"] = tasks

# Headings.
headings = set()
for tpl in [
    "meeting notes", "weekly meeting notes", "project plan", "project overview",
    "shopping list", "grocery list", "things to buy", "my shopping list",
    "action items", "tasks today", "tasks tomorrow", "my tasks", "to do list",
    "todo list", "to-do list", "things to do", "things to do today", "checklist",
    "packing list", "travel checklist", "next steps", "key points", "key takeaways",
    "main goals", "project goals", "team meeting", "daily tasks", "weekly summary",
    "monthly report", "budget overview", "launch plan", "meeting agenda",
    "today's agenda", "travel plans", "plans for tomorrow", "grocery list for the week",
    "ideas", "questions", "notes", "summary", "overview", "details", "contacts",
    "expenses", "shopping ideas", "renovation plan", "study plan", "workout plan",
    "recipe ingredients", "requirements", "options", "pros and cons", "follow up",
    "follow-ups", "important contacts", "weekly goals", "project tasks", "shopping list for today",
    "grocery list for tomorrow", "things to pack", "things to buy tomorrow",
    "supplies for the trip", "items to buy", "what to buy", "packing checklist",
    "today's tasks", "tomorrow's tasks", "tomorrow's checklist", "action plan",
    "key dates", "new ideas", "open questions", "final notes", "travel itinerary",
    "trip checklist", "household chores", "meal plan", "recipes to try",
]:
    headings.add(tpl)
for topic in ["project", "meeting", "weekly", "monthly", "budget", "travel", "event",
              "daily", "team", "shopping", "grocery", "packing", "launch", "study"]:
    for word in ["notes", "plan", "summary", "overview", "checklist", "agenda", "goals",
                 "report", "list", "details", "ideas", "questions", "tasks", "items",
                 "highlights", "decisions", "updates", "steps"]:
        headings.add(topic + " " + word)
for prefix in ["", "my ", "today's ", "tomorrow's ", "quick ", "final ", "important ",
               "new ", "useful "]:
    for word in ["notes", "plan", "summary", "list", "checklist", "agenda", "ideas",
                 "goals", "questions", "report", "overview", "tasks", "items", "contacts",
                 "expenses", "schedule", "thoughts", "reminders", "resources", "draft",
                 "details", "highlights", "decisions", "updates", "steps", "milestones",
                 "backup", "passwords", "dates", "links", "topics", "options",
                 "requirements", "instructions", "recipes", "supplies", "errands",
                 "follow ups", "key points", "meeting notes", "project plan"]:
        headings.add(prefix + word)
for poss in ["my ", "our ", "your ", "team ", "client ", "project ", "weekly ",
             "monthly ", "quarterly ", "annual "]:
    for noun in ["plans", "goals", "notes", "tasks", "ideas", "questions", "updates",
                 "risks", "issues", "priorities", "recommendations", "findings",
                 "metrics", "next steps", "talking points", "todos", "reminders"]:
        headings.add(poss + noun)
for topic in ["weekend", "offsite", "onboarding", "hiring", "release", "product",
              "roadmap", "design", "client", "customer", "team", "project", "budget",
              "marketing", "sales", "support", "research", "security", "operations",
              "interview", "review", "status", "training", "inventory", "event",
              "travel", "feedback", "launch", "planning"]:
    for noun in ["plan", "plans", "agenda", "notes", "summary", "report", "checklist",
                 "goals", "ideas", "questions", "issues", "risks", "updates",
                 "details", "overview", "brief", "proposal", "outline", "list",
                 "priorities", "timeline", "budget", "contacts", "resources",
                 "guidelines", "feedback", "requirements", "findings", "results",
                 "metrics", "next steps", "status report", "action items", "talking points"]:
        headings.add(topic + " " + noun)
for topic, noun in [("weekend", "plans"), ("team", "offsite agenda"),
                    ("client", "feedback summary"), ("project", "risks and issues"),
                    ("weekly", "status report"), ("recipe", "ingredients")]:
    headings.add(topic + " " + noun)
headings.update(["my weekend plans", "questions for the interview",
                  "questions for the meeting", "questions for the client"])
for poss in ["my ", "our ", "your "]:
    for topic in ["weekend", "holiday", "travel", "project", "meeting", "team", "event",
                  "launch", "study", "training", "budget", "shopping", "grocery"]:
        for noun in ["plans", "plan", "notes", "goals", "ideas", "tasks", "checklist",
                     "agenda", "summary", "report", "questions", "priorities"]:
            headings.add(poss + topic + " " + noun)
for subject in ["project", "team", "client", "product", "launch", "event", "weekly",
                "monthly", "quarterly", "budget", "design", "research"]:
    for pair in ["risks and issues", "updates and next steps",
                 "status and priorities", "requirements and constraints"]:
        headings.add(subject + " " + pair)
for noun in ["things to remember", "things to check", "things to pack", "things to buy",
             "people to call", "places to visit", "items to review", "questions to ask",
             "questions for the interview", "notes for the meeting", "topics for discussion",
             "ideas for the launch", "risks and issues", "pros and cons",
             "questions and answers", "travel checklist", "recipe ingredients"]:
    headings.add(noun)
headings = sorted(headings)
rng.shuffle(headings)
EN["heading"] = set(headings[:780])
EN["heading"].add("recipe ingredients")

# Subheadings.
subs = set([
    "part one", "part two", "part three", "part four", "section one", "section two",
    "section three", "section four", "chapter one", "chapter two", "phase one", "phase two",
    "phase three", "step one", "step two", "step three", "first step", "second step",
    "third step", "next phase", "next section", "final section", "background", "overview",
    "details", "results", "conclusion", "summary", "implementation", "design notes",
    "budget details", "travel details", "technical details", "key findings",
    "final thoughts", "introduction", "appendix", "references", "questions and answers",
    "action plan", "milestones", "timeline", "risks", "lessons learned", "part 1", "part 2",
    "section 1", "section 2", "phase 1", "phase 2", "phase 3", "step 1", "step 2",
    "background information", "project background", "main results", "final results",
    "key results", "cost breakdown", "timeline details", "open issues", "next actions",
    "follow up details", "notes and comments", "review notes", "design review",
    "testing notes", "launch details", "requirements list", "contact details",
    "summary of decisions", "decisions", "assumptions", "constraints", "deliverables",
    "dependencies", "scope", "schedule", "budget", "team", "contacts",
])
for word in ["part", "section", "phase", "step", "chapter", "stage"]:
    for num in ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
                "ten", "1", "2", "3", "4", "5"]:
        subs.add(word + " " + num)
for prefix in ["details of", "summary of", "overview of", "notes on", "plan for",
               "results of", "status of", "review of", "list of", "section on"]:
    for topic in ["the project", "the meeting", "the budget", "the trip", "the launch",
                  "the design", "the schedule", "the report", "the plan", "the client",
                  "the team", "the event", "the proposal", "the research", "the tests",
                  "the findings", "the interview", "the offsite"]:
        subs.add(prefix + " " + topic)
for a, b in [("risks", "assumptions"), ("results", "discussion"),
             ("next steps", "owners"), ("summary", "findings"), ("budget", "timeline"),
             ("questions", "answers"), ("pros", "cons"), ("goals", "objectives"),
             ("scope", "deliverables"), ("design", "implementation"),
             ("testing", "deployment"), ("lessons", "recommendations"),
             ("risks", "mitigations"), ("feedback", "actions"),
             ("findings", "next steps"), ("costs", "benefits")]:
    subs.add(a + " and " + b)
for x in ["budget breakdown", "implementation details", "summary of findings",
          "risks and assumptions", "results and discussion", "next steps and owners",
          "scope and deliverables", "goals and objectives", "questions for the interview"]:
    subs.add(x)
EN["sub"] = subs

# Bullet items: generic claims and short noun phrases.
bullets = set([
    "another advantage is speed", "another reason is cost", "one benefit is privacy",
    "another benefit is reliability", "one option is the train", "another option is walking",
    "the other option is a bus", "one advantage is battery life",
    "another feature is offline support", "one reason is speed", "the next feature is privacy",
    "another example is audio", "one drawback is the price", "the next step is testing",
    "the second option works well", "one feature is offline mode", "another point is timing",
    "the main benefit is simplicity", "one example is the blue design",
    "another choice is the small room", "the first option looks cheaper",
    "a key detail is the delivery date", "another detail is the warranty",
])
sample_templates(bullets, [
    "another advantage is {noun}", "one benefit is {noun}", "another option is {noun}",
    "one reason is {noun}", "another reason is {noun}", "the next feature is {noun}",
    "another example is {noun}", "one drawback is {noun}", "another drawback is {noun}",
    "the main advantage is {noun}", "the key feature is {noun}", "one option is the {item}",
    "another option is {food}", "the other choice is {food}", "another feature is {noun}",
    "one example is {food}", "the next point is {noun}", "option {letter}",
    "item {number}", "two packs of {food}", "a pack of {food}", "fresh {food}",
    "{adj} {food}", "a {adj} {item}", "the {adj} version", "one more {item}",
    "three packs of {food}", "some {food}", "extra {food}",
], {
    "noun": EN["nouns_adv"], "item": ["train", "bus", "room", "plan", "phone", "laptop", "design"],
    "food": EN["foods"], "letter": list("ABCDEFGH"), "number": [str(i) for i in range(1, 13)],
    "adj": ["fresh", "small", "large", "new", "old", "cheap", "useful", "portable"],
}, 600)
EN["bullet"] = bullets

# Important notes.
important = set()
add_all(important, [
    "Keep in mind the deadline is tomorrow", "It is crucial to save a copy",
    "This is critical for the launch", "Most importantly we need permission",
    "The key point is privacy", "The important thing is the date",
    "The main takeaway is speed", "Be careful with the budget",
    "Make sure everyone knows", "Do not miss the deadline",
    "It is essential to check the time", "important note the train leaves at noon",
    "remember that the office is closed tomorrow", "pay attention to the closing time",
    "do not forget the password", "this is very important for the team",
    "note that the deadline moved to Friday", "the meeting is mandatory for everyone",
    "this must be finished before noon", "make sure to save your work",
    "the final date cannot change", "remember this rule for next time",
    "do not share this document outside the team", "the client is waiting for an answer",
    "this is the most important part", "we cannot miss this deadline",
    "it is very important to check the numbers", "the event starts exactly at eight",
    "please pay attention to this detail", "the backup must be ready tonight",
    "This is urgent and must be handled today",
    "This is urgent and must be done today",
    "This is urgent and needs to be handled today",
    "This is urgent and must be finished today",
])
sample_templates(important, [
    "remember that {doc} is {adj}", "keep in mind {doc} is {adj}",
    "important note {doc} {time}", "make sure {doc} is ready {time}",
    "do not forget about {topic}", "pay attention to {doc}",
    "this is {adj} for {topic}", "the key point is {noun}",
    "it is essential to check {doc}", "do not miss {topic}",
    "note that {doc} is {adj}", "be careful with {doc}",
    "the main thing is {topic}", "we must remember {topic}",
    "this note is {adj}", "the {noun} is very important",
    "this is important because of {topic}", "we need to remember {doc}",
], {
    "doc": EN["docs"], "topic": EN["topics"], "adj": ["important", "urgent", "critical",
    "essential", "ready", "final", "mandatory"], "noun": EN["nouns_adv"],
    "time": EN["times"],
}, 550)
EN["important"] = important

# Questions.
questions = set()
add_all(questions, [
    "what time is it", "what time does the train leave", "how can we fix this",
    "where is the station", "why did you call", "can we move the meeting",
    "is the store open", "do you have a minute", "who is coming", "when does it start",
    "what do you think", "would you like tea", "should we start now", "are you ready",
    "could you send the file", "will it rain tomorrow", "did you call the client",
    "does this train stop at the airport", "is there a pharmacy nearby",
    "how much does it cost", "how many tickets do we need", "which option is better",
    "whose phone is this", "where are the keys", "why is the office closed",
    "can you help me with this", "what is the plan for tomorrow", "who called earlier",
    "when is the deadline", "how do i get to the station", "is everything ready",
    "do we need more milk", "are they coming tonight", "what should we buy",
    "who is the manager", "how long is the trip", "where did you put the receipt",
    "what happened at the meeting", "why are you late", "will you be home for dinner",
    "what should i cook for dinner", "what should i make for lunch",
    "what should i eat tonight", "what should i wear today",
    "what should i pack for the trip", "what should i buy for dinner",
])
sample_templates(questions, [
    "what is {topic}", "where is {doc}", "where is {place}", "how is {topic}",
    "why is {doc} {adj}", "when is {topic}", "who needs {doc}", "do you have {doc}",
    "did you see {doc}", "can you {docverb} {doc}", "should we {docverb} {doc}",
    "will {time} work for you", "is {people} coming {time}", "how much is {food}",
    "what do you think about {topic}", "are we meeting {time}",
    "do we have {food} at home", "where are {people}",
], {
    "topic": EN["topics"], "doc": EN["docs"], "place": EN["places"], "adj": EN["adjs"],
    "docverb": EN["verbs_doc"], "time": EN["times"], "people": EN["people"],
    "food": EN["foods"],
}, 600)
EN["question"] = questions

# Quotes, code, bold and italic mostly use explicit spoken cues.
quote_core_en = [
    "stay hungry stay foolish", "to be or not to be", "knowledge is power",
    "time is money", "practice makes perfect", "less is more",
    "the journey starts today", "we can do this", "never give up",
    "it is what it is", "keep it simple", "the early bird gets the worm",
    "better late than never", "where there is a will there is a way",
    "actions speak louder than words", "the meeting starts at nine",
    "bring the tickets", "the project is delayed", "finish it today",
    "start small", "time flies", "the deadline is next week",
    "the answer is forty two", "winter is coming", "the customer is always right",
    "do not judge a book by its cover", "the best is yet to come",
    "every step counts", "simplicity is the key", "i have a dream",
    "friends family and food", "one day at a time", "dream big",
    "every moment matters", "be kind to yourself", "learn from yesterday",
    "the sky is the limit", "life is a journey", "no pain no gain",
    "where words fail music speaks",
]
quote_core_fa = [
    "فردا دیر است", "هیچ وقت دیر نیست", "دانش قدرت است", "زمان طلاست",
    "امیدوار باش", "صبر داشته باش", "از کوچک شروع کن", "با هم میتونیم",
    "موفقیت اتفاقی نیست", "هر سخن جایی دارد", "کار نیکو کردن از پر کردن است",
    "هر که طاووس خواهد جور هندوستان کشد", "توانا بود هر که دانا بود",
    "از تو حرکت از خدا برکت", "صبر تلخ است ولی بر شیرین دارد",
    "هر چه بکاری همان درو کنی", "زندگی زیباست", "زمان ارزشمند است",
    "با تلاش به هدف میرسی", "هیچ رویایی دست نیافتنی نیست", "امروز بهترین روز است",
    "به خودت ایمان داشته باش", "آرامش در سادگی است", "دانایی توانایی است",
    "کتاب بهترین دوست است",
]
quotes = set()
for core in quote_core_en:
    for cue in ["quote ", "begin quote ", "he said quote ", "she said quote ",
                "they said quote ", "my manager said quote ", "the book says quote ",
                "as they say quote "]:
        quotes.add(cue + core)
for core in quote_core_fa:
    for cue in ["نقل قول ", "نقل قول کن ", "نقلقول ", "او گفت نقل قول ",
                "مدیر گفت نقل قول ", "کتاب میگوید نقل قول "]:
        quotes.add(cue + core)
quotes = sorted(quotes)
rng.shuffle(quotes)
EN["quote"] = set(quotes[:500])
code_core_en = [
    "print hello world", "function main", "if x equals zero", "for i from one to ten",
    "return zero", "select star from users", "git status", "npm run build",
    "console log hello", "var total equals zero", "def main", "let name equal test",
    "echo hello", "while count is less than ten", "try again", "define a variable called total",
    "if the value is greater than ten", "for each item in the list",
    "select all rows from the table", "let x equal five", "const name equals value",
    "python script to sort numbers", "function add two numbers", "return the result",
    "import math", "create a new array", "set the counter to zero",
    "open the file and read the first line", "parse the json response",
    "print the sum of a and b", "print the sum of two numbers",
    "print hello world", "print the result of the calculation",
    "call the api and save the response",
    "check if the user is logged in", "loop through the items and update each one",
    "delete the old record", "insert a new row into the table", "run the tests",
    "build the project", "commit the changes", "push the branch",
    "create a react component", "sort the list by name", "find the maximum value",
    "convert the string to lowercase", "write the output to a file",
]
code_core_fa = [
    "چاپ سلام", "تابع اصلی", "اگر عدد برابر صفر بود", "برای هر آیتم در لیست",
    "برگردان صفر", "لیست کاربران را بگیر", "وضعیت گیت", "اجرای پروژه",
    "تابع جمع دو عدد", "متغیر به نام عدد", "عدد را برابر پنج قرار بده",
    "اگر مقدار بزرگتر از ده بود", "چاپ مجموع دو عدد", "فایل را باز کن و بخوان",
    "پاسخ سرور را ذخیره کن", "اگر کاربر وارد شده بود", "روی آیتمها حلقه بزن",
    "رکورد قدیمی را حذف کن", "یک سطر جدید اضافه کن", "تستها را اجرا کن",
    "پروژه را بساز", "تغییرات را ذخیره کن", "لیست را بر اساس نام مرتب کن",
    "بزرگترین مقدار را پیدا کن", "رشته را به حروف کوچک تبدیل کن",
    "خروجی را در فایل بنویس", "تابع را صدا بزن", "آرایه جدید بساز",
    "شمارنده را صفر کن", "مقدار را برگردان", "حلقه تکرار از یک تا ده",
    "تابع اصلی صفر برمیگرداند", "کد پایتون برای مرتب کردن اعداد",
]
codes = set()
for core in code_core_en:
    for cue in ["code block ", "code ", "start code ", "begin code "]:
        codes.add(cue + core)
for core in code_core_fa:
    for cue in ["شروع کد ", "کد ", "کد بلاک ", "پایان کد "]:
        codes.add(cue + core)
codes.update(["code:", "کد:", "code block", "شروع کد", "پایان کد"])
codes.update(["print the sum of two numbers", "print the sum of a and b",
              "print hello world", "print the result of the calculation"])
codes = sorted(codes)
rng.shuffle(codes)
EN["code"] = set(codes[:400])
bold_core_en = [
    "the deadline is tomorrow", "this is urgent", "important", "final answer",
    "the meeting starts at nine", "remember the password", "call the client today",
    "do not forget the tickets", "the project is ready", "the total is fifty dollars",
    "the key sentence", "the title", "this line", "the main point", "this section",
    "the final price", "this note", "the first item", "the last step", "the date",
    "the total price", "the address", "the phone number", "the password",
    "the delivery date", "the client name", "the meeting time",
]
bold_core_fa = [
    "این جمله", "این نکته", "این بخش", "این کلمه", "این خط", "این عبارت",
    "این عنوان", "این قسمت", "جمله کلیدی", "نکته مهم", "مهلت فردا", "ساعت جلسه",
    "شماره تلفن", "رمز عبور", "نام مشتری", "تاریخ تحویل", "قیمت نهایی",
    "مورد اول", "قدم آخر", "این خط مهم است",
]
bolds = set()
for core in bold_core_en:
    bolds.update([
        "bold " + core, "highlight " + core, "put " + core + " in bold",
        "make " + core + " bold", core + " should be bold", core + " in bold",
    ])
for core in bold_core_fa:
    bolds.update([
        "بولد " + core, "پررنگ " + core, core + " رو بولد کن", core + " را پررنگ کن",
        core + " رو پررنگ کن", "این را بولد کن " + core,
    ])
bolds.update(["بولد", "بولد کن", "پررنگ", "پررنگ کن", "bold", "highlight"])
bolds = sorted(bolds)
rng.shuffle(bolds)
EN["bold"] = set(bolds[:420])

italic_core_en = [
    "the deadline is tomorrow", "this is a note", "important", "final answer",
    "the book title", "the project name", "call the client today",
    "do not forget the tickets", "the meeting starts at nine",
    "the total is fifty dollars", "the key sentence", "the title", "this line",
    "the main point", "this section", "this phrase", "this word", "this term",
    "the name of the book", "the name of the movie", "the foreign word",
    "the technical term", "the note", "the first item", "the last paragraph",
]
italic_core_fa = [
    "این جمله", "این نکته", "این بخش", "این کلمه", "این خط", "این عبارت",
    "این عنوان", "این قسمت", "جمله کلیدی", "نام کتاب", "نام فیلم", "واژه خارجی",
    "اصطلاح فنی", "این یادداشت", "پاراگراف آخر", "مورد اول",
]
italics = set()
for core in italic_core_en:
    italics.update([
        "italic " + core, "emphasis on " + core, "put " + core + " in italics",
        "make " + core + " italic", core + " should be italic", core + " in italics",
        "emphasize " + core,
    ])
for core in italic_core_fa:
    italics.update([
        "ایتالیک " + core, "کج " + core, "مورب " + core, core + " رو ایتالیک کن",
        core + " را ایتالیک کن", core + " رو کج کن", core + " را مورب کن",
    ])
italics.update(["ایتالیک", "ایتالیک کن", "کج", "کج کن", "مورب", "مورب کن",
                "italic", "italicize", "emphasis"])
italics = sorted(italics)
rng.shuffle(italics)
EN["italic"] = set(italics[:420])

# ---------------------------------------------------------------- Persian
FA = {}
FA["people"] = ["علی", "سارا", "مریم", "مشتری", "مدیر", "برادرم", "مامان", "تیم", "دکتر",
                "صاحبخانه", "رضا", "مینا", "حسین", "نازنین", "دندانپزشک", "خواهرم",
                "دفتر", "بانک"]
FA["docs"] = ["گزارش", "فاکتور", "قرارداد", "بودجه", "طرح", "اسلاید", "ایمیل", "پاسپورت",
              "بلیط", "بسته", "کلیدها", "پیشنهاد", "برنامه", "عکسها", "ارائه", "خلاصه",
              "برنامه کاری", "رسید", "فرم", "مدارک"]
FA["places"] = ["بانک", "دفتر", "فروشگاه", "فرودگاه", "داروخانه", "باشگاه", "اداره پست",
                "دندانپزشکی", "بازار", "کتابخانه", "ایستگاه", "هتل", "دفتر مشتری", "مدرسه"]
FA["foods"] = ["شیر", "نان", "تخممرغ", "پنیر", "کره", "برنج", "ماست", "سیب", "پرتقال",
               "موز", "گوجه", "سیبزمینی", "پیاز", "مرغ", "ماهی", "قهوه", "چای", "شکر",
               "نمک", "روغن زیتون", "ماکارونی", "صابون", "دستمال کاغذی", "خمیردندان",
               "شامپو", "کاپشن", "شارژر", "کلیدها", "حوله", "ضد آفتاب"]
FA["times"] = ["امروز", "فردا", "جمعه", "دوشنبه", "هفته آینده", "امشب", "بعدازظهر",
               "قبل از ظهر", "بعد از کار", "شنبه"]
FA["topics"] = ["لیست خرید", "کارها", "پروژه", "جلسه", "بودجه", "سفر", "گزارش", "برنامه",
                "فاکتور", "طرح جدید", "ارائه", "بلیط", "اسبابکشی"]
FA["adjs"] = ["خوب", "شلوغ", "آرام", "مفید", "سخت", "طولانی", "کوتاه", "عالی", "گران",
              "ساده", "مهم", "فوری", "آماده", "دیر"]
FA["nouns_adv"] = ["سرعت", "هزینه", "امنیت", "اعتماد", "کیفیت", "باتری", "پشتیبانی آفلاین",
                   "سادگی", "انعطاف", "دقت"]

body = set()
add_all(body, [
    "امروز هوا خیلی خوب بود", "سلام حال شما چطوره", "این یک صدای آزمایشی است",
    "دیروز رفتم خرید", "اولین بار بود که دیدمش", "گزارش رو فرستادم", "جلسه امروز خوب بود",
    "داشتیم درباره پروژه صحبت میکردیم", "این موضوع برای من مهمه", "لازم نیست کاری کنیم",
    "دیروز باید میرفتم خونه", "ممنون از شما", "خب ادامه میدیم", "من یک سوال دارم",
    "این اولین بار من بود", "سلام دوستان", "کار تموم شد", "برنامه عوض شد",
    "درباره برنامه فردا حرف زدیم", "اسم من علی است", "این پروژه خیلی خوبه",
    "امروز رفتم بیرون", "صحبت کردیم", "خیلی ممنون", "به نظر من خوبه", "کارها انجام شد",
    "همه چیز آماده است", "این نکته را فهمیدم", "خرید انجام شد", "قرار بود برم",
    "یه چیزی به ذهنم رسید", "امروز جلسه داشتیم", "این یک مثال است",
    "دیروز درباره لیست خرید با هم حرف زدیم", "بعد رفتیم خونه",
    "کارهای امروز رو زود تموم کردم", "لیست خرید من روی میز بود",
    "دیروز سیب و پنیر خریدم", "این اولین بار بود که سفر میکردیم",
    "این لیست خرید من بود", "همه کارها رو انجام دادم", "این هم از امروز",
    "دیگه چیزی نمونده", "پروژه خوب پیش میره", "امروز روز شلوغی بود",
    "راستی یه چیز دیگه", "ممنون که گوش کردید", "امروز میخوام درباره برنامه صحبت کنم",
    "امروز خیلی خسته شدم", "امروز جلسه داشتیم", "همه چیز خوب بود",
    "درباره کارهای فردا حرف زدیم", "دیروز رفتم بیرون", "هوا سرد شده",
    "قطار سر وقت رسید", "خبر رو امروز صبح شنیدم", "اون جلسه خیلی طولانی بود",
    "هنوز وقت زیادی داریم", "رسید رو توی جیبم پیدا کردم", "او دیروز صبح ایمیل رو فرستاد",
    "یادداشتهام رو توی دفترم نوشتم", "دفتر جمعه تعطیل است",
    "بعد از شام فیلم دیدیم", "بچهها توی حیاط بازی کردند",
    "باید دربارهاش فکر کنم", "بعدا تقویمم رو چک میکنم",
    "او امروز از خونه کار میکنه", "داریم برای ماه بعد سفر برنامهریزی میکنیم",
    "کتابخانه ساعت هشت تعطیل میشه", "بعدازظهر بارون شروع شد",
    "امروز خونه موندیم", "امروز خونه بودیم", "امروز رفتیم پارک",
    "امروز از خونه کار کردیم", "دیروز خونه موندیم", "امروز با هم ناهار خوردیم",
    "امروز گزارش رو تموم کردیم",
    "این موضوع مهم نیست", "این اصلا مهم نیست", "این خیلی مهم نیست",
    "این مهم نیست", "این موضوع مهمی نیست", "عجله نداره", "لازم نیست چیزی بخرم",
    "لازم نیست امروز تمومش کنیم", "فردا جلسهای نیست", "چیزی تا هفته آینده موعدش نیست",
    "دیروز رفتیم بیرون شام بخوریم", "برادرم توی شهر دیگهای زندگی میکنه",
    "این خیلی مهمه که به موقع برسیم", "لازم نیست نگران باشی",
    "نان تازه هم خریدم", "امروز نان تازه خریدم", "دیروز شیر و نان خریدم",
    "سیب و پرتقال گرفتم", "شیر را توی یخچال گذاشتم", "پنیر خیلی خوب بود",
    "برای شام مرغ و برنج درست کردم", "بعد از ناهار قهوه خوردم",
    "صابون و دستمال کاغذی خریدم", "او نان و پنیر آورد", "ما میوه خریدیم",
    "نان تازه بود", "شیر توی یخچال است", "تخممرغ و پنیر داشتیم",
    "برادرم سیب زمینی خرید", "من چای و شکر گرفتم", "خرید امروز خوب بود",
    "دیروز سیب و پنیر خریدم", "میوه ها را روی میز گذاشتم",
    "برنامه آخر هفته به خاطر هوا عوض شد",
    "دستور جلسه تیم هنوز آماده نشده",
    "خلاصه بازخورد مشتری را دیروز خواندم",
    "ریسکها و مشکلات پروژه در جلسه بررسی شد",
    "باید گزارش وضعیت هفتگی را تا پنجشنبه تمام کنم",
    "چند سوال برای مصاحبه دارم",
    "مواد لازم دستور پخت روی میز است",
    "چکلیست سفر را قبل از رفتن بررسی کردیم",
    "جزئیات بودجه فردا مشخص میشود",
    "مراحل بعدی و مسئولان فردا تعیین میشوند",
    "او جزئیات پیادهسازی را در ایمیل نوشت",
    "بخش نتایج و بحث تقریبا آماده است",
    "چند ریسک و فرض وجود دارد که باید بررسی کنیم",
    "خلاصه یافتهها را دوست داشتم",
    "درباره برنامه آخر هفته صحبت کردیم",
    "دیروز درباره متن بولد شده صحبت کردیم",
    "او گفت که کد آماده است",
    "ما درباره نقل قول مدیر حرف زدیم",
    "من یک نکته مهم در دفترم نوشتم",
    "این جمله مهم است ولی نیازی به پررنگ کردن نداریم",
    "درباره بخش کد و نقل قول در گزارش نوشتم",
    "عنوان صفحه گم شده بود",
    "متن بولد شده را از گزارش حذف کردم",
    "او کد را روی تخته نوشت",
    "نقل قول مدیر در گزارش آمده بود",
    "درباره کد و متن ایتالیک در کلاس صحبت کردیم",
    "این پاراگراف را با عنوان و کد بررسی کردم",
    "کلمه بولد فقط یک کلمه است",
    "او برای نقل قول از کتاب استفاده کرد",
    "من کد را در گزارش نوشتم",
    "معلم متن ایتالیک را توضیح داد",
    "در گزارش به بخش کد اشاره کردیم",
    "این نقل قول از یک کتاب قدیمی است",
    "نکته مهم را در حاشیه صفحه نوشتم",
    "او عنوان مقاله را عوض کرد",
    "متن پررنگ روی صفحه واضح نبود",
    "دیروز کد را با هم مرور کردیم",
    "درباره ایتالیک و بولد در کلاس حرف زدیم",
    "نقل قول مدیر در گزارش آمده است",
    "نقل قول مدیر را در گزارش خواندم",
    "نقل قول مدیر در جلسه مطرح شد",
    "عنوان صفحه گم شده است",
    "عنوان صفحه را عوض کردم",
    "عنوان مقاله در گزارش آمده بود",
], 800)
sample_templates(body, [
    "امروز رفتم به {place}", "درباره {topic} صحبت کردیم", "دیروز با {people} حرف زدم",
    "{time} رفتم {place}", "جلسه {time} {adj} بود", "هوا {time} {adj} بود",
    "من {doc} رو دیروز فرستادم", "{doc} هنوز آماده نیست",
    "درباره {topic} با {people} حرف زدیم", "این {topic} خیلی {adj} بود",
    "رفتم {place} ولی بسته بود", "{people} {time} اومد",
    "ما {time} جلسه داریم", "دیشب درباره {topic} صحبت کردیم",
    "{food} خریدم", "امروز {food} خریدم", "{time} {food} خریدم",
    "برای شام {food} درست کردم", "{food} تازه بود", "{food} توی یخچال است",
    "{food} و {food2} خریدم", "از فروشگاه {food} آوردم",
    "بعد از ناهار {food} خوردم", "{food} را روی میز گذاشتم",
    "او {food} و {food2} آورد", "{food} خیلی {adj} بود",
], {
    "place": FA["places"], "topic": FA["topics"], "people": FA["people"],
    "time": FA["times"], "adj": FA["adjs"], "doc": FA["docs"],
    "food": FA["foods"], "food2": FA["foods"],
}, 600)
FA["body"] = body

tasks = set()
add_all(tasks, [
    "باید فردا به علی زنگ بزنم", "امروز باید خرید کنم", "باید گزارش رو بفرستم",
    "فردا باید برم دانشگاه", "باید این کار رو انجام بدیم", "باید پروژه را تمام کنیم",
    "من باید یک لپتاپ بخرم", "یادم باشه خرید کنم", "یادم نره پرداخت کنم",
    "یادت باشه به من زنگ بزنی", "فراموش نکن گزارش را بفرستی", "لازمه که تماس بگیرم",
    "لطفا ایمیل رو بفرست", "حتما زنگ بزن", "وقت دکتر بگیر", "نان بخر",
    "گزارش را آماده کن", "باید انجامش بدم", "امروز باید برم بانک",
    "فردا باید تماس بگیرم", "باید قبض رو پرداخت کنم", "یادآوری کن فردا برم",
    "به علی زنگ بزن", "گزارش رو بفرست", "بلیط قطار رزرو کن", "شیر بخر",
    "قبض برق رو پرداخت کن", "پروژه رو بررسی کن", "فردا باید برم بانک",
    "لطفا ایمیل رو ارسال کن", "شام درست کن", "اتاق رو تمیز کن",
    "بچهها رو از مدرسه بگیر", "لباسها رو بشور", "گیاهها رو آب بده",
    "وقت دندانپزشکی بگیر", "کتابها رو به کتابخانه برگردون",
    "بلیط هواپیما برای جمعه بگیر", "برای شام میز رزرو کن",
    "فردا با مدیر جلسه بذار", "یادم باشه به مامان زنگ بزنم",
    "فراموش نکن شارژر رو بیاری", "لطفا قرارداد رو قبل از جمعه بررسی کن",
    "باید فردا صبح زود بیدار شم", "فردا باید به دکتر برم",
], 700)
sample_templates(tasks, [
    "به {people} زنگ بزن", "به {people} پیام بده", "با {people} تماس بگیر",
    "{time} به {people} زنگ بزن", "{doc} رو {verb}", "لطفا {doc} رو {verb}",
    "باید {doc} رو {verb}", "باید {time} {doc} رو {verb}",
    "{time} باید {doc} رو {verb}", "یادم باشه {doc} رو {verb}",
    "یادم نره {doc} رو {verb}", "لازمه {doc} رو {verb}",
    "{food} بخر", "یه کم {food} بخر", "{time} {food} بخر",
    "باید {food} بخرم", "یادم باشه {food} بخرم",
    "برو {place}", "باید برم {place}", "{time} باید برم {place}",
    "قبض {bill} رو پرداخت کن", "باید قبض {bill} رو پرداخت کنم",
    "{doc} رو آماده کن", "درباره {topic} با {people} حرف بزن",
], {
    "people": FA["people"], "doc": FA["docs"],
    "verb": ["بفرست", "بررسی کن", "آماده کن", "تمام کن", "بخوان", "امضا کن",
             "چاپ کن", "بزن", "بهروز کن", "پیدا کن", "بیار", "تحویل بده"],
    "time": FA["times"], "food": FA["foods"], "place": FA["places"],
    "bill": ["برق", "آب", "گاز", "تلفن", "اینترنت", "اجاره", "شارژ"], "topic": FA["topics"],
}, 650)
FA["task"] = tasks

headings = set([
    "لیست خرید", "فهرست خرید", "لیست خریدم", "خریدهای امروز", "خریدهای فردا",
    "خریدای فردا", "وسایل سفر", "لیست وسایل", "وسایل لازم", "چیزهایی که باید بخرم",
    "چیزایی که باید بخرم", "کارهای امروز", "کارای امروز", "کارهای فردا", "کارای فردا",
    "کارهای من", "لیست کارها", "لیست کارام", "فهرست کارها", "وظایف امروز",
    "وظایف فردا", "برنامه امروز", "برنامه فردا", "برنامه روزانه", "برنامه هفته آینده",
    "برنامه سفر", "یادداشت جلسه", "خلاصه جلسه", "موضوع جلسه", "صورتجلسه",
    "اهداف پروژه", "هدف پروژه", "خلاصه پروژه", "مراحل بعدی", "نکات کلیدی", "نکات مهم",
    "موارد زیر", "فهرست مطالب", "لیست تماسها", "شمارههای مهم", "هزینهها",
    "بودجه پروژه", "طرح اولیه", "ایدهها", "سوالات", "یادداشت", "خلاصه",
    "گزارش هفتگی", "گزارش ماهانه", "برنامه ورزشی", "برنامه مطالعه",
    "وسایل لازم سفر", "خرید هفته", "لیست دارو", "فهرست غذاها", "کارهای امشب",
    "کارهای هفته", "برنامه امشب", "برنامه فردا صبح", "لیست خرید امروز",
    "لیست خرید هفته", "خریدهای هفته", "وسایل ضروری", "لوازم سفر", "چکلیست سفر",
    "کارهای عقب افتاده", "کارهای مهم", "وظایف روزانه", "برنامه جلسه", "دستور جلسه",
    "صورت جلسه", "گزارش روزانه", "گزارش هفتگی پروژه", "اهداف هفته", "اهداف ماه",
    "نکات جلسه", "سوالات متداول", "پاسخها", "فهرست کارها", "لیست خرید ماه",
    "خریدهای ضروری", "برنامه خرید", "لیست مهمانی", "مواد لازم", "دستور پخت",
    "برنامه تمرین", "برنامه کلاس", "لیست مطالعه", "فهرست کتابها", "پروژههای فعال",
    "کارهای دفتر", "کارهای خانه", "برنامه تعطیلات", "تدارکات سفر",
])
for noun in ["یادداشت", "برنامه", "خلاصه", "گزارش", "لیست", "فهرست", "کارها",
             "وسایل", "نکات", "اهداف", "سوالات", "خرید", "مطالب", "موارد",
             "جزئیات", "پیشنهادها", "تصمیمات", "تماسها", "هزینهها", "مراحل",
             "زمانبندی", "منابع", "ایدهها", "برنامهها", "تغییرات", "اطلاعات",
             "مدارک", "اقدامات", "نیازمندیها", "دستورالعملها"]:
    for qual in ["", "امروز", "فردا", "هفته", "ماه", "پروژه", "جلسه", "سفر",
                 "خرید", "مهم", "نهایی", "جدید", "روزانه", "هفتگی", "ماهانه",
                 "تیم", "کار", "شخصی", "فوری"]:
        if qual == "":
            headings.add(noun)
        else:
            headings.add(noun + " " + qual)
for topic in ["آخر هفته", "اردو", "تیم", "مشتری", "پروژه", "محصول", "عرضه", "استخدام",
              "آموزش", "جلسه", "گزارش", "سفر", "خرید", "فروش", "بازاریابی", "پشتیبانی",
              "طراحی", "بودجه", "امنیت", "عملیات", "مصاحبه", "بررسی", "وضعیت", "انبار",
              "رویداد", "بازخورد", "زمانبندی", "منابع"]:
    for noun in ["برنامه", "برنامهها", "دستور جلسه", "یادداشت", "خلاصه", "گزارش",
                 "چکلیست", "اهداف", "ایدهها", "سوالات", "مشکلات", "ریسکها",
                 "بهروزرسانیها", "جزئیات", "نمای کلی", "پیشنهاد", "طرح", "فهرست",
                 "اولویتها", "زمانبندی", "بودجه", "تماسها", "منابع", "راهنما",
                 "بازخورد", "نیازمندیها", "یافتهها", "نتایج", "شاخصها", "مراحل بعدی"]:
        headings.add(topic + " " + noun)
for noun in ["برنامه آخر هفته", "دستور جلسه تیم", "خلاصه بازخورد مشتری",
             "ریسکها و مشکلات پروژه", "گزارش وضعیت هفتگی", "مواد لازم دستور پخت",
             "سوالات مصاحبه", "چکلیست سفر", "یادداشتهای جلسه", "مواردی که باید یادم باشه",
             "کارهایی که باید انجام بدم", "چیزهایی که باید تهیه کنم"]:
    headings.add(noun)
headings = sorted(headings)
rng.shuffle(headings)
FA["heading"] = set(headings[:780])
FA["heading"].update(["برنامه آخر هفته", "دستور جلسه تیم", "خلاصه بازخورد مشتری",
                      "ریسک‌ها و مشکلات پروژه", "گزارش وضعیت هفتگی",
                      "مواد لازم دستور پخت", "سوالات مصاحبه", "چک‌لیست سفر"])

FA["sub"] = set([
    "بخش اول", "بخش دوم", "بخش سوم", "بخش چهارم", "بخش بعدی", "بخش پایانی",
    "مرحله اول", "مرحله دوم", "مرحله سوم", "مرحله چهارم", "مرحله بعد",
    "گام اول", "گام دوم", "گام سوم", "گام بعدی", "فصل اول", "فصل دوم", "فصل سوم",
    "فاز اول", "فاز دوم", "فاز سوم", "پیشینه", "نمای کلی", "جزئیات", "نتایج",
    "نتیجهگیری", "خلاصه اجرایی", "اجرا", "پیادهسازی", "یادداشت طراحی",
    "جزئیات بودجه", "جزئیات سفر", "مشخصات فنی", "یافتههای کلیدی", "نظرات نهایی",
    "مقدمه", "پیوست", "منابع", "پرسش و پاسخ", "برنامه اجرایی", "نقاط عطف",
    "زمانبندی", "ریسکها", "درسهای آموخته", "بخش ۱", "بخش ۲", "مرحله ۲", "مرحله ۳",
    "بخش اصلی", "بخش فرعی", "سرفصل اول", "سرفصل دوم", "سرفصل بعدی",
    "پیشینه پروژه", "نتایج اصلی", "نتایج نهایی", "تجزیه هزینه", "جزئیات زمانبندی",
    "موارد باز", "اقدامات بعدی", "یادداشتهای مرور", "مرور طراحی", "یادداشت تست",
    "جزئیات اجرا", "فهرست نیازمندیها", "اطلاعات تماس", "تصمیمات", "فرضیات",
    "محدودیتها", "تحویلدادنیها", "وابستگیها", "دامنه کار", "زمانبندی پروژه",
    "بودجه", "تیم", "افراد کلیدی",
])
for word in ["بخش", "مرحله", "گام", "فصل", "فاز", "سرفصل"]:
    for num in ["اول", "دوم", "سوم", "چهارم", "پنجم", "ششم", "هفتم", "هشتم",
                "نهم", "دهم", "۱", "۲", "۳", "۴", "۵", "بعدی", "پایانی", "اصلی", "فرعی"]:
        FA["sub"].add(word + " " + num)
for prefix in ["جزئیات", "خلاصه", "نمای کلی", "یادداشت", "برنامه", "نتایج",
               "شرح", "گزارش", "فهرست", "توضیحات"]:
    for topic in ["پروژه", "جلسه", "بودجه", "سفر", "اجرا", "طراحی", "زمانبندی",
                  "گزارش", "برنامه", "مشتری", "تیم", "رویداد", "پیشنهاد",
                  "تحقیق", "تست", "نیازمندیها", "یافتهها", "مصاحبه", "اردو"]:
        FA["sub"].add(prefix + " " + topic)
for a, b in [("ریسکها", "فرضیات"), ("نتایج", "بحث"), ("مراحل بعدی", "مسئولان"),
             ("خلاصه", "یافتهها"), ("بودجه", "زمانبندی"), ("سوالات", "پاسخها"),
             ("مزایا", "معایب"), ("اهداف", "مقاصد"), ("دامنه", "تحویلدادنیها"),
             ("طراحی", "پیادهسازی"), ("تست", "استقرار"), ("درسها", "توصیهها"),
             ("ریسکها", "راهحلها"), ("بازخورد", "اقدامات")]:
    FA["sub"].add(a + " و " + b)
for x in ["خلاصه یافتهها", "مراحل بعدی و مسئولان", "ریسکها و فرضیات",
          "نتایج و بحث", "جزئیات پیادهسازی", "تحلیل بودجه", "سوالات مصاحبه"]:
    FA["sub"].add(x)
FA["bullet"] = set([
    "یک مزیت سرعت است", "مزیت بعدی قیمت است", "یکی از مزایا سرعت است",
    "مزیت دیگر امنیت است", "گزینه دیگر قطار است", "گزینه بعدی ماشین است",
    "یک دلیل هزینه است", "دلیل بعدی سرعت است", "یک گزینه سفر با قطار است",
    "مثال بعدی قیمت است", "ویژگی بعدی سرعت است", "یکی از معایب هزینه است",
    "مورد بعدی زمانبندی است", "گزینه الف", "گزینه ب", "مورد اول", "مورد دوم",
    "دو بسته شیر", "یک کیلو سیب", "سه عدد نان", "نان تازه", "شیر کم چرب",
    "گزینه بعدی اتاق کوچک است", "مزیت اصلی سادگی است", "دلیل دوم هزینه است",
    "ویژگی اصلی پشتیبانی آفلاین است", "نمونه بعدی طرح آبی است",
    "نکته دوم زمانبندی است", "مورد سوم کیفیت است", "یک نمونه خوب",
    "قیمت مناسب", "کیفیت بالا", "باتری بهتر", "طراحی ساده", "انعطاف بیشتر",
])
sample_templates(FA["bullet"], [
    "یک مزیت {noun} است", "مزیت بعدی {noun} است", "گزینه دیگر {food} است",
    "گزینه بعدی {food} است", "یک دلیل {noun} است", "دلیل بعدی {noun} است",
    "مثال بعدی {food} است", "ویژگی بعدی {noun} است", "یکی از مزایا {noun} است",
    "یکی از معایب {noun} است", "مورد بعدی {noun} است", "گزینه {letter}",
    "مورد {number}", "دو {food}", "یک {food} تازه", "{adj} {food}",
    "سه بسته {food}", "یک کیلو {food}", "بسته {food}",
], {
    "noun": FA["nouns_adv"], "food": FA["foods"],
    "letter": ["الف", "ب", "ج", "د", "ه", "و"], "number": ["اول", "دوم", "سوم", "چهارم"],
    "adj": ["تازه", "خوب", "بزرگ", "کوچک", "ارزان", "گران", "مناسب"],
}, 600)

FA["important"] = set()
add_all(FA["important"], [
    "نکته مهم جلسه ساعت هشت است", "حتما قبل از سفر تماس بگیر",
    "توجه کنید فردا جلسه داریم", "یادت باشه فردا مهلت آخره",
    "این خیلی مهمه که به موقع برسیم", "مهمترین نکته اینه که وقت نداریم",
    "دقت کنید زمان محدوده", "به خاطر داشته باشید باید زود برسیم",
    "نکته اصلی اینه که هزینه بالاست", "مهم اینه که دیر نکنیم",
    "حتما توجه کنید که زمان محدوده", "این خیلی مهمه که به موقع برسی",
    "توجه داشته باشید هزینه بالاست", "فراموش نکن گزارش رو بفرستی",
    "یادم نره پرداخت کنم", "این موضوع خیلی مهمه", "جلسه فردا اجباری است",
    "این نکته را حتما یادداشت کن", "قبل از رفتن چراغها را خاموش کن",
    "مهلت نهایی قابل تغییر نیست", "این اطلاعات را با کسی به اشتراک نگذار",
    "مشتری منتظر جواب است", "این مهمترین بخش کار است",
    "نباید این مهلت را از دست بدهیم", "لطفا به این جزئیات دقت کن",
    "نسخه پشتیبان باید امشب آماده باشد", "این قانون را برای دفعه بعد یادت باشه",
    "شماره تلفن را حتما ذخیره کن", "ساعت شروع دقیقا هشت است",
])
sample_templates(FA["important"], [
    "یادت باشه {doc} {adj} است", "نکته مهم {doc} {time} است",
    "حتما {doc} را {verb}", "توجه کن که {doc} {adj} است",
    "فراموش نکن درباره {topic} حرف بزنیم", "این {topic} خیلی {adj} است",
    "مهم اینه که {doc} آماده باشد", "به خاطر داشته باش {doc} را بررسی کنیم",
    "{doc} را حتما کنترل کن", "حواست باشه {topic} {time} است",
    "این نکته مهم است چون {topic} مهم است", "بدون {doc} نرو",
    "مطمئن شو {doc} آماده است", "{doc} را از دست نده",
], {
    "doc": FA["docs"], "topic": FA["topics"],
    "adj": ["مهم", "فوری", "ضروری", "آماده", "نهایی", "اجباری"],
    "verb": ["بررسی کن", "ذخیره کن", "یادداشت کن", "بخوان", "کنترل کن", "بفرست"],
    "time": FA["times"],
}, 550)

FA["question"] = set()
add_all(FA["question"], [
    "فردا هوا چطوره", "به نظرت فردا وقت داریم", "ساعت چنده", "این کجاست",
    "چرا دیر کردی", "میشه کمکم کنی", "آیا وقت داری", "کی میرسی",
    "چطور این کار رو انجام بدم", "قیمتش چقدره", "این چیه",
    "می تونیم بریم", "حال شما چطور است", "چی شده", "کجا بودی",
    "چند تا لازم داریم", "کدوم بهتره", "چه کسی اومد", "چرا جلسه لغو شد",
    "میشه فردا بیای", "آیا همه چیز آماده است", "ساعت جلسه چند است",
    "بلیط قطار داری", "شیر داریم", "این رو دیدی", "چطور به ایستگاه برم",
    "کی مسئول این بخش است", "کجا کلیدها رو گذاشتی", "چرا دفتر تعطیله",
    "می شه در رو ببندی", "چه ساعتی بریم", "چقدر طول میکشه",
    "آیا این درسته", "میخوای با ما بیای", "دوست داری چای بخوری",
    "چه خبر", "چطور بود", "کدوم گزینه ارزونتره", "کی زنگ زد",
    "برای شام چی بپزم", "برای ناهار چی درست کنم", "امشب چی بخوریم",
    "چی بپوشم", "برای سفر چی بردارم", "برای شام چی بخرم",
])
sample_templates(FA["question"], [
    "{topic} چطور است", "{doc} کجاست", "{people} کجاست", "چرا {doc} {adj} است",
    "{doc} رو دیدی", "میشه {doc} رو بفرستی", "آیا {time} وقت داری",
    "{time} {place} باز است", "قیمت {food} چقدره", "چه ساعتی {place} بریم",
    "درباره {topic} چه فکری میکنی", "{people} {time} میاد",
    "{food} داریم", "چند تا {food} لازم داریم", "کدوم {food} بهتره",
], {
    "topic": FA["topics"], "doc": FA["docs"], "people": FA["people"],
    "adj": FA["adjs"], "time": FA["times"], "place": FA["places"],
    "food": FA["foods"],
}, 600)

FA["quote"] = set()
for core in quote_core_fa:
    for cue in ["نقل قول ", "نقل قول کن ", "نقلقول ", "او گفت نقل قول ",
                "مدیر گفت نقل قول ", "کتاب میگوید نقل قول ", "به قول معروف "]:
        FA["quote"].add(cue + core)
FA["quote"].update(["نقل قول", "نقل قول کن", "نقلقول", "این را نقل قول کن"])
FA["quote"] = set(sorted(FA["quote"])[:500])

FA["code"] = set()
for core in code_core_fa:
    for cue in ["شروع کد ", "کد ", "کد بلاک ", "کد پایتون "]:
        FA["code"].add(cue + core)
FA["code"].update(["شروع کد", "پایان کد", "کد", "کد بلاک"])
FA["code"] = set(sorted(FA["code"])[:400])

FA["bold"] = set()
for core in bold_core_fa:
    FA["bold"].update([
        "بولد " + core, "پررنگ " + core, core + " رو بولد کن", core + " را پررنگ کن",
        core + " رو پررنگ کن", "بولد کن " + core, "پررنگ کن " + core,
    ])
FA["bold"].update(["بولد", "بولد کن", "پررنگ", "پررنگ کن", "این را بولد کن"])
FA["bold"] = set(sorted(FA["bold"])[:420])

FA["italic"] = set()
for core in italic_core_fa:
    FA["italic"].update([
        "ایتالیک " + core, "کج " + core, "مورب " + core, core + " رو ایتالیک کن",
        core + " را ایتالیک کن", core + " رو کج کن", core + " را مورب کن",
        "ایتالیک کن " + core, "کج کن " + core,
    ])
FA["italic"].update(["ایتالیک", "ایتالیک کن", "کج", "کج کن", "مورب", "مورب کن"])
FA["italic"] = set(sorted(FA["italic"])[:420])


# ---------------------------------------------------------------- Robustness
# Declarative prose often mentions formatting words (bold, italic, bullet,
# heading, quote, code, مهم, نکته مهم, ...).  In Smart mode those sentences must
# stay paragraphs, not be mistaken for formatting blocks or spoken commands.
en_prose = [
    "Bold text is hard to read on a small screen",
    "Bold formatting is supported in the editor",
    "Bold letters stand out on the page",
    "Bold text should be used sparingly",
    "Bold words are easy to notice",
    "Bold type is available in the toolbar",
    "The bold text was hard to read",
    "The bold heading looks good in the report",
    "The bold word appears at the top of the page",
    "I used bold text for the title",
    "She changed the bold sentence before saving",
    "We reviewed the bold text in the draft",
    "Italic formatting is supported in the editor",
    "Italic text is usually used for emphasis",
    "Italic letters look different from regular text",
    "Italic style is available in the toolbar",
    "The italic text was easy to read",
    "The italic word appears in the title",
    "I used italic text for the book title",
    "She removed the italic formatting from the paragraph",
    "We discussed italic formatting in the meeting",
    "Bullet points make the notes easier to scan",
    "Bullet lists help organize the main ideas",
    "Bullet points are useful in a summary",
    "Bullet formatting is available in the editor",
    "The bullet list appears at the start of the page",
    "I added bullet points to the meeting notes",
    "She prefers bullet points over long paragraphs",
    "We changed the bullet list before sending the report",
    "Bullet points are easy to read",
    "Code block examples are helpful for new users",
    "Code examples are helpful for new users",
    "Code blocks are displayed in a separate section",
    "Code formatting is available in the toolbar",
    "The code example is printed in the manual",
    "I saved the code block in a separate file",
    "She reviewed the code before the release",
    "We tested the code on two devices",
    "The code examples are clear and short",
    "Heading styles are available in the toolbar",
    "Headings help readers find important sections",
    "Heading formatting is supported in the editor",
    "The heading appears at the top of the page",
    "I changed the heading in the document",
    "She used a heading for each section",
    "We discussed the heading and subheading in the review",
    "Heading styles make the document easier to scan",
    "Subheading styles are available in the toolbar",
    "Subheading formatting is supported in the editor",
    "Subheadings organize long sections of a report",
    "The subheading appears below the main heading",
    "I added a subheading to the document",
    "She changed the subheading before printing",
    "We discussed the subheading in the meeting",
    "The subheadings are clear and useful",
    "Quote this price in the final email",
    "Quote the exact price in your message",
    "Quote the delivery time in the reply",
    "Please quote the total price in the email",
    "They quoted the manager in the article",
    "The article quotes a local resident",
    "We quoted the latest figures in the report",
    "She quoted the book in her presentation",
    "The quote from the manager was accurate",
    "Important note was on the table yesterday",
    "Important notes are saved in the shared folder",
    "Important note is written at the top of the page",
    "The important note was moved to another file",
    "I read the important note before the meeting",
    "She wrote an important note in her notebook",
    "We discussed the important note in the meeting",
    "The important notes are easy to find",
    "Task lists help organize the work",
    "The task list is on the table",
    "The question appears at the end of the form",
    "The questions are listed at the bottom of the page",
    "Question formatting is available in the editor",
    "The code is documented in the manual",
    "The editor highlights bold and italic text",
    "Formatting options are available in the toolbar",
    "I formatted the report before sending it",
    "The toolbar contains bold and italic buttons",
    "The notes mention a heading and a bullet list",
    "The report includes a quote and a code example",
    "We saved the document after changing the heading",
    "This paragraph mentions a heading and a list",
    "The formatting buttons are easy to use",
    "The screen shows the bold and italic options",
]
add_all(EN["body"], en_prose, 1500)
en_terms = [
    "bold text", "italic text", "bullet list", "code block", "heading",
    "subheading", "quote", "important note", "task list", "question",
]
for term in en_terms:
    for sentence in [
        term + " is useful in a document",
        term + " was easy to read",
        term + " is supported in the editor",
        term + " looks good on the page",
        "The " + term + " appears at the top of the page",
        "I used " + term + " in my notes",
        "We discussed the " + term + " during the meeting",
        "She changed the " + term + " before saving the file",
    ]:
        EN["body"].add(sentence)
for term in ["bold", "italic", "bullet points", "code", "headings", "quotes"]:
    for sentence in [
        "The document uses " + term + " in several places",
        "We talked about " + term + " after the review",
        "She mentioned " + term + " during the call",
        "I noticed " + term + " in the draft",
    ]:
        EN["body"].add(sentence)

# Broad declarative templates around the same vocabulary, so one keyword
# never overrides the rest of an ordinary sentence.
en_more = set()
sample_templates(en_more, [
    "{subj} {verb} {term} {tail}",
    "{subj} {verb} {term}",
    "you can {action} {term} {tail}",
    "we should {action} {term} {tail}",
    "{term} {be} {desc} {tail}",
    "{term} {be} {desc}",
], {
    "subj": ["The report", "Our team", "The editor", "This page", "The document",
             "The tutorial", "The manual", "The style menu", "The toolbar",
             "The user", "My manager", "The writer", "The student", "Our office"],
    "verb": ["uses", "mentions", "includes", "contains", "shows", "supports",
             "explains", "describes", "discusses", "displays", "has", "needs"],
    "term": ["bold text", "italic text", "bullet points", "a bullet list",
             "code examples", "a code block", "a heading", "a subheading",
             "a quote", "an important note", "a task list", "a question"],
    "tail": ["in the document", "on the page", "in the toolbar", "in the report",
             "during the meeting", "for new users", "in every weekly update",
             "after the title", "before the conclusion", "in the final section",
             "at the top of the page", "in the shared folder", "in the notes",
             "on the screen"],
    "action": ["add", "use", "change", "remove", "edit", "review", "format"],
    "be": ["is", "was", "looks", "seems"],
    "desc": ["useful", "helpful", "clear", "easy to read", "hard to read",
             "available", "supported", "shown"],
}, 520)
EN["body"].update(en_more)
for term in ["question", "issue", "topic", "idea", "note", "comment"]:
    for tail in ["during the meeting", "in the discussion", "after the review",
                 "in the weekly update", "at the end of the call"]:
        EN["body"].add("This " + term + " came up " + tail)
        EN["body"].add("That " + term + " came up " + tail)
for sentence in [
    "Quote of the day is displayed in the lobby",
    "Quote of the day appears on the first page",
    "The quote of the day was chosen by the teacher",
    "Quote marks are optional in this document",
    "Code is deployed every Friday",
    "Code is reviewed before release",
    "Code runs on every device",
    "Code was updated yesterday",
    "Code looks clean now",
    "Code lives in a shared repository",
    "Bold move by the team yesterday",
    "Bold choice for the cover",
    "Bold colors look good on the poster",
    "Bold letters on the sign were easy to see",
    "Italic script in the old book was hard to read",
    "Italic fonts are not available in the free plan",
    "Subheading text should be smaller than the heading",
    "Heading text should be larger than the body",
    "Body text should be easy to read",
    "Bullet points should be short and clear",
    "Important notes from the meeting are attached",
    "The code block in the tutorial has a typo",
    "The heading was too long for the page",
    "The task list was updated this morning",
    "That task can wait until next week",
    "This question came up during the meeting",
    "You can add a heading to any section of the document",
    "You can use bold text in the title",
    "You can change the heading from the toolbar",
    "Our team uses bullet points in every weekly update",
    "Our team uses a short heading in every weekly update",
]:
    EN["body"].add(sentence)

fa_prose = [
    "بولد کردن کلمات در این برنامه ممکن است",
    "بولد کردن جمله در این سند راحت است",
    "بولد کردن عنوان در این گزارش مجاز است",
    "بولد نوشته روی صفحه واضح است",
    "متن بولد شده در گزارش آمده است",
    "او متن بولد را از سند حذف کرد",
    "درباره متن بولد در جلسه صحبت کردیم",
    "ایتالیک کردن عنوان در این سند مجاز است",
    "ایتالیک کردن کلمات در این برنامه ممکن است",
    "ایتالیک کردن جمله در این گزارش اختیاری است",
    "متن ایتالیک در کتاب دیده می‌شود",
    "او جمله ایتالیک را در مقاله نوشت",
    "درباره ایتالیک و بولد در کلاس حرف زدیم",
    "بولت گذاشتن در این سند اختیاری است",
    "بولت گذاشتن در این برنامه ممکن است",
    "بولت زدن در گزارش راحت است",
    "بولت‌های این فهرست واضح هستند",
    "او بولت را از فهرست حذف کرد",
    "نکته مهم را در حاشیه صفحه نوشتم",
    "نکته مهم را در دفترم یادداشت کردم",
    "نکته مهم را در گزارش خواندم",
    "نکته‌های مهم در پوشه مشترک ذخیره می‌شوند",
    "نکته مهمی در گزارش وجود داشت",
    "او یک نکته مهم در دفترش نوشت",
    "این نکته مهم را دیروز شنیدم",
    "مهم است که این نکته را یادداشت کنم",
    "مهم بود که گزارش را زود بفرستیم",
    "مهم است که این موضوع را بدانیم",
    "مهم است که این نکته را فراموش نکنم",
    "عنوان صفحه گم شده بود",
    "عنوان مقاله را در گزارش آوردم",
    "عنوان کتاب را فراموش کردم",
    "عنوان‌ها در این گزارش واضح هستند",
    "زیر عنوان‌ها در این گزارش واضح هستند",
    "زیر عنوان اول را تغییر دادم",
    "نقل قول از کتاب در گزارش آمده بود",
    "نقل قول مدیر را در مقاله خواندم",
    "نقل قول طولانی در متن دیده می‌شود",
    "کد برنامه را دیروز تست کردیم",
    "کد مثال در راهنما آمده است",
    "کد نوشته شده روی تخته پاک شد",
    "درباره کد و الگوریتم صحبت کردیم",
    "کد پایتون را در فایل ذخیره کردم",
    "مثال کد در این بخش توضیح داده شده است",
    "سوالات امتحان را از قبل دیدم",
    "سوال آخر خیلی سخت بود",
    "کارهای امروز را زود تمام کردم",
    "لیست کارها روی میز بود",
    "استفاده از کد در این برنامه راحت است",
    "استفاده از نقل قول در گزارش رایج است",
    "استفاده از بولت در این سند اختیاری است",
]
add_all(FA["body"], fa_prose, 1500)
fa_actions = [
    "بولد کردن", "ایتالیک کردن", "بولت گذاشتن", "نوشتن کد",
    "نوشتن عنوان", "نوشتن زیر عنوان", "نوشتن نقل قول", "نوشتن نکته مهم",
    "استفاده از کد", "استفاده از بولت", "استفاده از نقل قول",
]
for term in fa_actions:
    for sentence in [
        term + " در این سند ممکن است",
        term + " در این برنامه مجاز است",
        term + " در گزارش اختیاری است",
        "درباره " + term + " در جلسه صحبت کردیم",
    ]:
        FA["body"].add(sentence)
fa_terms = [
    "متن بولد", "متن ایتالیک", "بولت", "کد", "نکته مهم",
    "عنوان", "زیر عنوان", "نقل قول", "سوال", "کارها",
]
for term in fa_terms:
    for sentence in [
        "استفاده از " + term + " در این سند راحت است",
        term + " در گزارش آمده است",
        "او " + term + " را در گزارش نوشت",
        "درباره " + term + " در جلسه صحبت کردیم",
    ]:
        FA["body"].add(sentence)

fa_more = set()
sample_templates(fa_more, [
    "{subj} از {term} استفاده می‌کند {tail}",
    "{subj} {term} را {action} {tail}",
    "می‌توانید {term} را {action2} {tail}",
    "{term} در {place} {verb}",
    "درباره {term} در {place} صحبت کردیم",
], {
    "subj": ["تیم ما", "این سند", "گزارش", "ویرایشگر", "این برنامه", "کاربر",
             "مدیر", "دانش‌آموزان", "نویسنده", "معلم"],
    "term": ["متن بولد", "متن ایتالیک", "بولت", "کد", "عنوان", "زیر عنوان",
             "نقل قول", "نکته مهم", "فهرست", "سوال", "متن"],
    "tail": ["در این سند", "در گزارش", "در جلسه", "در کلاس", "در برنامه",
             "در بخش اول", "در صفحه اول", "در فایل مشترک", "در هر گزارش هفتگی"],
    "action": ["تغییر داد", "بررسی کرد", "حذف کرد", "اضافه کرد", "نشان داد",
               "توضیح داد", "نوشت", "خواند"],
    "action2": ["اضافه کنید", "تغییر دهید", "حذف کنید", "بررسی کنید", "استفاده کنید"],
    "place": ["این سند", "این برنامه", "گزارش", "جلسه", "کلاس", "کتاب", "صفحه اول"],
    "verb": ["دیده می‌شود", "آمده است", "ذخیره شده است", "بررسی شد", "تغییر کرد",
             "حذف شد", "وجود دارد", "مطرح شد"],
}, 450)
FA["body"].update(fa_more)
for term in ["سوال", "موضوع", "نکته", "پیشنهاد", "مشکل"]:
    for tail in ["در جلسه مطرح شد", "در گزارش آمد", "در کلاس بررسی شد",
                 "در گفتگو مطرح شد", "در ایمیل نوشته شد"]:
        FA["body"].add("این " + term + " " + tail)
        FA["body"].add("آن " + term + " " + tail)
FA["body"].update([
    "سوال من درباره قیمت بود",
    "سوال او درباره زمان جلسه بود",
    "عنوان این کتاب خیلی طولانی است",
    "کد این برنامه را دوشنبه تحویل دادیم",
    "کد برنامه روی سرور اجرا شد",
    "مهم است که هر روز تمرین کنیم",
    "مهم است که گزارش را به موقع بفرستیم",
    "می‌توانید یک عنوان به این بخش اضافه کنید",
    "می‌توانید از بولت در این فهرست استفاده کنید",
    "تیم ما در هر گزارش هفتگی از بولت استفاده می‌کند",
])

# Spoken command cues as full sentences, so command disambiguation and the
# classifier agree on explicit formatting commands.
for h in list(EN["heading"])[:120]:
    EN["heading"].add("heading " + h)
EN["heading"].update(["heading my trip", "heading weekly plan", "heading meeting notes",
                      "heading project plan", "heading grocery list"])
for x in list(EN["sub"])[:90]:
    EN["sub"].add("subheading " + x)
    EN["sub"].add("sub heading " + x)
EN["sub"].update(["subheading budget details", "subheading risks and assumptions"])
for x in list(EN["bullet"])[:90]:
    EN["bullet"].add("bullet " + x)
    EN["bullet"].add("bullet point " + x)
for x in list(EN["important"])[:110]:
    if not x.startswith("important note "):
        EN["important"].add("important note " + x)
for x in list(EN["task"])[:120]:
    EN["task"].add("todo " + x)
    EN["task"].add("new task " + x)
    EN["task"].add("action item " + x)
EN["task"].update(["todo renew passport", "todo call Ali", "new task book a room"])
for x in list(FA["heading"])[:120]:
    FA["heading"].add("عنوان " + x)
    FA["heading"].add("تیتر " + x)
FA["heading"].update(["عنوان برنامه آخر هفته", "عنوان سفر", "عنوان جلسه"])
for x in list(FA["sub"])[:90]:
    FA["sub"].add("زیر عنوان " + x)
    FA["sub"].add("زیرعنوان " + x)
FA["sub"].update(["زیر عنوان جزئیات بودجه", "زیرعنوان جزئیات بودجه"])
for x in list(FA["bullet"])[:90]:
    FA["bullet"].add("بولت " + x)
    FA["bullet"].add("بولت پوینت " + x)
    FA["bullet"].add("مورد بعدی " + x)
for x in list(FA["important"])[:110]:
    if not x.startswith("نکته مهم "):
        FA["important"].add("نکته مهم " + x)
for x in list(FA["task"])[:120]:
    FA["task"].add("تسک " + x)
    FA["task"].add("کار جدید " + x)
FA["task"].update(["تسک تمدید پاسپورت", "کار جدید تماس با علی"])



# Real, non-question utterances from the MASSIVE training split (not dev or
# test) keep ordinary prose and assistant commands as Body instead of letting
# a single short keyword look like a heading, code block or italic request.
for name, target in [("prose_en.txt", EN["body"]), ("prose_fa.txt", FA["body"])]:
    for line in Path(__file__).with_name(name).read_text().splitlines():
        text = " ".join(line.split())
        if text and "|" not in text:
            target.add(text)

groups = [
    ("body", EN["body"], FA["body"]),
    ("task", EN["task"], FA["task"]),
    ("heading", EN["heading"], FA["heading"]),
    ("sub", EN["sub"], FA["sub"]),
    ("bullet", EN["bullet"], FA["bullet"]),
    ("important", EN["important"], FA["important"]),
    ("question", EN["question"], FA["question"]),
    ("quote", EN["quote"], FA["quote"]),
    ("code", EN["code"], FA["code"]),
    ("bold", EN["bold"], FA["bold"]),
    ("italic", EN["italic"], FA["italic"]),
]

# Hard, feature-conflicting phrases get extra gradient steps so common
# function words in other classes do not outvote the full phrase.
duplicate = {
    ("sub", "risks and assumptions"): 12,
    ("sub", "next steps and owners"): 12,
    ("heading", "my weekend plans"): 6,
    ("heading", "questions for the interview"): 8,
    ("important", "this is urgent and must be handled today"): 10,
    ("code", "print the sum of two numbers"): 12,
    ("body", "today we stayed home"): 10,
    ("heading", "برنامه آخر هفته"): 4,
    ("body", "this is not important"): 12,
    ("body", "this is an important note for the team"): 12,
    ("question", "what should i cook for dinner"): 8,
    ("body", "این موضوع مهم نیست"): 8,
    ("body", "نقل قول مدیر در گزارش آمده بود"): 12,
    ("body", "عنوان صفحه گم شده بود"): 8,
    ("question", "برای شام چی بپزم"): 6,
    ("body", "bold text is hard to read on a small screen"): 14,
    ("body", "italic formatting is supported in the editor"): 14,
    ("body", "bullet points make the notes easier to scan"): 14,
    ("body", "code block examples are helpful for new users"): 14,
    ("body", "code examples are helpful for new users"): 14,
    ("body", "heading styles are available in the toolbar"): 14,
    ("body", "quote this price in the final email"): 14,
    ("body", "important note was on the table yesterday"): 14,
    ("body", "important notes are saved in the shared folder"): 12,
    ("body", "نکته مهم را در حاشیه صفحه نوشتم"): 14,
    ("body", "بولد کردن کلمات در این برنامه ممکن است"): 14,
    ("body", "ایتالیک کردن عنوان در این سند مجاز است"): 14,
    ("body", "بولت گذاشتن در این سند اختیاری است"): 14,
    ("body", "مهم است که این نکته را یادداشت کنم"): 14,
    ("body", "our team uses bullet points in every weekly update"): 12,
    ("body", "you can add a heading to any section of the document"): 12,
    ("body", "this question came up during the meeting"): 12,
    ("body", "subheading text should be smaller than the heading"): 12,
    ("body", "quote of the day is displayed in the lobby"): 12,
    ("body", "code is deployed every friday"): 12,
    ("body", "bold move by the team yesterday"): 12,
    ("body", "header text should be easy to read"): 4,
    ("heading", "recipe ingredients"): 20,
    ("task", "renew the car insurance"): 18,
    ("task", "book a table for six people"): 18,
    ("task", "pick up the dry cleaning on friday"): 18,
    ("heading", "my trip"): 6,
}
# One line per kind and language, chunks of 40 values keep lines readable.
for kind, en, fa in groups:
    for values in (sorted(en), sorted(fa)):
        expanded = []
        for value in values:
            expanded.extend([value] * duplicate.get((kind, value), 1))
        for i in range(0, len(expanded), 40):
            print(kind + "\t" + "|".join(expanded[i:i + 40]))
