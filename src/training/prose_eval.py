"""Check Smart mode on real Persian/English prose without formatting commands.

Usage:
    python3 src/training/prose_eval.py target/gru/current [data_dir] [wiki_fa.tsv]

The MASSIVE test split is used for both languages.  The optional TSV contains
`title<TAB>paragraph` rows such as intro extracts fetched from Persian
Wikipedia.  Smart mode may legitimately turn a question into bold Question or
an imperative into Task, so those are reported separately; headings, code,
quotes, bullets, important notes and escaped prose must never appear by
accident.
"""
import collections
import json
import re
import subprocess
import sys
from pathlib import Path

APP = sys.argv[1] if len(sys.argv) > 1 else "target/gru/current"
DATA = Path(sys.argv[2] if len(sys.argv) > 2 else "target/corpus/1.1/data")
WIKI = Path(sys.argv[3]) if len(sys.argv) > 3 else None


def run(lines):
    text = "".join(line + "\n" for line in lines)
    out = subprocess.check_output([APP], input=text, text=True).splitlines()
    assert len(out) == len(lines), (len(out), len(lines))
    return out


def kind_of(block):
    if block.startswith("```"):
        return "code"
    if block.startswith("# "):
        return "heading"
    if block.startswith("## "):
        return "sub"
    if block.startswith("> **"):
        return "important"
    if block.startswith("> "):
        return "quote"
    if block.startswith("- [ ]"):
        return "task"
    if block.startswith("- "):
        return "bullet"
    if re.match(r"^\d+\. ", block):
        return "number"
    if block.startswith("**") and block.endswith("**"):
        return "question/bold"
    if block.startswith("*"):
        return "italic"
    return "body"


def kinds(output):
    return [kind_of(block) for block in output.split("||") if block]


def words(text):
    text = text.replace("||", " ").replace("|", " ")
    text = re.sub(r"^```.*$", "", text, flags=re.M)
    text = re.sub(r"^#{1,2} ", "", text, flags=re.M)
    text = re.sub(r"^> ", "", text, flags=re.M)
    text = re.sub(r"^- \[[ x]\] ", "", text, flags=re.M)
    text = re.sub(r"^- ", "", text, flags=re.M)
    text = re.sub(r"^\d+\. ", "", text, flags=re.M)
    text = text.replace("**", "").replace("*", "").replace("\\", "")
    return re.findall(r"[\w\u0600-\u06FF]+", text)


print(f"formatter: {APP}")
for lang in ("fa-IR", "en-US"):
    path = DATA / f"{lang}.jsonl"
    if not path.exists():
        print(lang, "missing", path)
        continue
    utterances = [
        obj["utt"]
        for obj in (json.loads(line) for line in path.read_text().splitlines())
        if obj.get("partition") == "test"
    ]
    outputs = run(utterances)
    counts = collections.Counter()
    loss = 0
    for source, output in zip(utterances, outputs):
        counts.update(kinds(output))
        loss += words(source) != words(output)
    hard = sum(counts[k] for k in ("heading", "sub", "bullet", "number", "important", "quote", "code", "italic"))
    print(
        f"{lang}: n={len(utterances)} text_loss={loss} body={counts['body']} "
        f"question/bold={counts['question/bold']} task={counts['task']} unexpected_style={hard}"
    )
    if loss or hard:
        raise SystemExit(1)

if WIKI and WIKI.exists():
    rows = [line.rstrip("\n").split("\t", 1) for line in WIKI.read_text().splitlines() if "\t" in line]
    outputs = run([row[1] for row in rows])
    counts = collections.Counter()
    changed = 0
    for (_, source), output in zip(rows, outputs):
        blocks = kinds(output)
        counts.update(blocks)
        changed += output != source
    hard = sum(counts[k] for k in ("heading", "sub", "important", "quote", "code", "italic"))
    print(
        f"wiki: n={len(rows)} changed={changed} blocks={dict(counts)} "
        f"wrong_style={hard} (number lists and Markdown escapes are reported, not failures)"
    )
    if hard:
        raise SystemExit(1)
