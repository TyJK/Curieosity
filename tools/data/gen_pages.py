"""
Builds the pages the game shows from Wikipedia and Wikidata: assets/data/pages.ron.

Reads what tools/data/scrape_wiki.py fetched (library/wiki/pages.jsonl.xz) and writes, for
every substance in the game (and every locked preview) whose article it can confirm:

    the article's lead, and up to four of its sections (history, how it is made or where it
    is found, uses, safety), each cut at a sentence so a page stays readable on a phone
    the measured values from the article's infobox, or failing that from Wikidata: melting
    and boiling points (with "decomposes" and "sublimes" kept as a note instead of a false
    number), density, appearance, odour and solubility in water
    the article's title, link and revision date, for the credit under the text

and for the curriculum (tools/data/curriculum.py): each topic's lead and link, and which
topics explain each reaction, each vessel and each era. And the glossary
(tools/data/glossary.py): every term's definition and links, and which terms each substance's
page and each lesson uses.

An article is used for a substance only when it is the substance's own (the link the content
gives it, or the one Wikidata files under its CAS number or PubChem record), or, found by
name, when its Wikidata formula matches. Values that contradict each other (a boiling point
below the melting point) are left out rather than shown.

    python tools/data/gen_pages.py            write assets/data/pages.ron
    python tools/data/gen_pages.py --check    report only
    python tools/data/gen_pages.py --show ID  print one substance's page as it will be written

Without the scrape it still writes the curriculum (titles and links, no text), so the game
builds; run scrape_wiki.py first for the real thing.
"""
import argparse
import html
import json
import lzma
import re
import sys
import urllib.parse
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import curriculum  # noqa: E402
import glossary  # noqa: E402

SCRAPE = ROOT / "library" / "wiki" / "pages.jsonl.xz"
DATA = ROOT / "assets" / "data"
OUT = DATA / "pages.ron"

LEAD_MAX = 1600          # characters of an article's lead kept
SECTION_MAX = 900        # characters of each section kept
TOPIC_LEAD_MAX = 1400
SECTIONS = [             # (heading on the page, what the article's own headings look like)
    ("History", r"histor|discover|etymolog|naming|name\b|origin"),
    ("Production", r"production|producing|manufactur|synthe|prepar|isolat|extraction|refin|industrial|biosynth"),
    ("Where it's found", r"occurren|natural|abundance|in nature|sources?\b|mineral"),
    ("Uses", r"\buses?\b|applicat|usage|purpose|role|in medicine|medical use|food|cooking"),
    ("Safety", r"safety|toxic|hazard|health|precaution|environment|adverse|side effect"),
]
MAX_SECTIONS = 4
SKIP_HEADINGS = r"references|see also|external links|notes|further reading|bibliography|gallery|citations|sources$"

SUB = str.maketrans("₀₁₂₃₄₅₆₇₈₉", "0123456789")
UNIT_C, UNIT_K, UNIT_F = "Q25267", "Q11579", "Q42289"
DENSITY_UNITS = {"Q13147228": 1.0, "Q844211": 0.001, "Q834105": 0.001, "Q21604951": 1.0}


# --------------------------------------------------------------------------------------
# Reading the game's data
# --------------------------------------------------------------------------------------
TOK = re.compile(r'\s+|//[^\n]*|#!\[[^\]]*\]|"(?:[^"\\]|\\.)*"|-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?'
                 r'|[A-Za-z_][A-Za-z0-9_]*|[(){}\[\]:,]', re.S)


def read_ron(path):
    """A RON file as plain Python values (structs become dicts, enums {name: [args]})."""
    text = path.read_text(encoding="utf-8")
    toks, pos = [], 0
    for m in TOK.finditer(text):
        if m.start() != pos:
            raise ValueError(f"{path.name}: can't read at {pos}")
        pos = m.end()
        t = m.group(0)
        if not (t[0].isspace() or t.startswith("//") or t.startswith("#!")):
            toks.append(t)
    i = 0

    def unq(t):
        s, out, j = t[1:-1], [], 0
        while j < len(s):
            c = s[j]
            if c == "\\":
                n = s[j + 1]
                j += 2
                if n == "u":
                    k = s.index("}", j)
                    out.append(chr(int(s[j + 1:k], 16)))
                    j = k + 1
                else:
                    out.append({"n": "\n", "t": "\t"}.get(n, n))
            else:
                out.append(c)
                j += 1
        return "".join(out)

    def val():
        nonlocal i
        t = toks[i]
        i += 1
        if t[0] == '"':
            return unq(t)
        if t in "([{":
            end = {"(": ")", "[": "]", "{": "}"}[t]
            if t == "(" and re.match(r"[A-Za-z_]", toks[i]) and toks[i + 1] == ":":
                d = {}
                while toks[i] != end:
                    k = toks[i]
                    i += 2
                    d[k] = val()
                    if toks[i] == ",":
                        i += 1
                i += 1
                return d
            if t == "{":
                d = {}
                while toks[i] != end:
                    k = val()
                    i += 1
                    d[k] = val()
                    if toks[i] == ",":
                        i += 1
                i += 1
                return d
            out = []
            while toks[i] != end:
                out.append(val())
                if toks[i] == ",":
                    i += 1
            i += 1
            return out
        if t == "None":
            return None
        if t in ("true", "false"):
            return t == "true"
        if t == "Some":
            i += 1
            v = val()
            if toks[i] == ",":
                i += 1
            i += 1
            return v
        if re.match(r"-?\d", t):
            return float(t) if re.search(r"[.eE]", t) else int(t)
        if i < len(toks) and toks[i] == "(":
            i += 1
            args = []
            while toks[i] != ")":
                args.append(val())
                if toks[i] == ",":
                    i += 1
            i += 1
            return {t: args}
        return t

    v = val()
    return v[0] if isinstance(v, list) and len(v) == 1 else v


def game_substances():
    """id -> {name, formula, props, desc_source, lib_mp, lib_bp, lib_density} for every
    substance the game ships, as the game merges them (library, then the authored layer)."""
    lib = read_ron(DATA / "substances.ron")
    au = read_ron(DATA / "authored_substances.ron")
    out = {}
    for sid in au:
        base = lib.get(sid, {})
        patch = au[sid]
        out[sid] = {
            "name": patch.get("name") or base.get("name") or f"#{sid}",
            "state": patch.get("state") or base.get("state"),
            "formula": patch.get("formula") or base.get("formula") or "",
            "props": patch.get("properties") or base.get("properties") or [],
            "stage": patch.get("stage"),
            "link": next((u for _, u in patch.get("references") or []), None),
            "description": patch.get("description") or base.get("description") or "",
            "text_source": patch.get("text_source") or base.get("text_source"),
            "element": bool(base.get("element_info")),
            "lib_mp": base.get("melting_point_c"), "lib_bp": base.get("boiling_point_c"),
            "lib_density": base.get("density_g_cm3"),
        }
    return out


def game_reactions():
    r = read_ron(DATA / "authored_reactions.ron")
    return r["reactions"], [e["name"] for e in r["epochs"]]


# --------------------------------------------------------------------------------------
# Text
# --------------------------------------------------------------------------------------
def strip_math(t):
    """Drop the {\\displaystyle ...} blocks the plain-text extracts leave where an article
    has a formula typeset as maths."""
    out, i = [], 0
    while True:
        j = t.find("{\\displaystyle", i)
        if j < 0:
            out.append(t[i:])
            break
        out.append(t[i:j])
        depth, k = 0, j
        while k < len(t):
            if t[k] == "{":
                depth += 1
            elif t[k] == "}":
                depth -= 1
                if depth == 0:
                    break
            k += 1
        i = k + 1
    return "".join(out)


def clean(t):
    t = strip_math(t or "")
    t = re.sub(r"\(\s*[;,]?\s*\)", "", t)                 # pronunciations the extract left empty
    t = re.sub(r"\(\s*[;,]\s*", "(", t)
    t = re.sub(r"[ \t]+", " ", t)
    t = re.sub(r" +([,.;:)])", r"\1", t)
    t = re.sub(r"\n{3,}", "\n\n", t)
    return t.strip()


def split_sections(text):
    """(lead, [(level, heading, body)]) from an extract with == headings ==."""
    parts = re.split(r"^(={2,6})\s*(.*?)\s*\1\s*$", text or "", flags=re.M)
    lead = parts[0]
    out = []
    for k in range(1, len(parts) - 2, 3):
        out.append((len(parts[k]), parts[k + 1], parts[k + 2]))
    return lead, out


def clip(text, limit):
    """Whole paragraphs up to `limit` characters; a first paragraph longer than that is cut
    after its last full sentence that fits."""
    paras = [p.strip() for p in clean(text).split("\n") if p.strip()]
    out, used = [], 0
    for p in paras:
        if used + len(p) <= limit:
            out.append(p)
            used += len(p) + 2
            continue
        if not out:
            cut = p[:limit]
            ends = [m.end() for m in re.finditer(r"[.!?](?=\s+[A-Z(\"'])", cut)]
            if ends and ends[-1] > limit * 0.35:
                out.append(cut[:ends[-1]])
        break
    return "\n\n".join(out)


def pick_sections(sections, seen=None):
    """Up to MAX_SECTIONS of the article's top-level sections, by what they are about, in the
    order SECTIONS gives; a section's subsections are read as part of it. A sentence that says
    again what the page already said (in `seen`: the game's own text and the lead, then each
    section taken) is left out first, so the room goes to something new."""
    seen = [] if seen is None else seen
    tops = []
    for level, head, body in sections:
        if level == 2:
            tops.append([head, body])
        elif tops:
            tops[-1][1] += "\n" + body
    chosen, used = [], set()
    for label, pat in SECTIONS:
        for i, (head, body) in enumerate(tops):
            if i in used or re.search(SKIP_HEADINGS, head, re.I) or not re.search(pat, head, re.I):
                continue
            mark = len(seen)
            text = clip(drop_repeats(clean(body), seen), SECTION_MAX)
            if len(text) >= 80:
                chosen.append((label, text))
                used.add(i)
                # only what is shown counts as said
                del seen[mark:]
                drop_repeats(text, seen)
                break
            del seen[mark:]
        if len(chosen) >= MAX_SECTIONS:
            break
    return chosen


# Words that don't make a sentence say anything new.
REPEAT_STOP = set("""a an the of in on at to for from by with and or as is are was were be been being it its
this that these those which who whom whose than then also into onto over under about after before during
while such has have had can may most more many much some all other""".split())


def _sentences(paragraph):
    return [s for s in re.split(r"(?<=[.!?])\s+(?=[A-Z0-9\"'(])", paragraph.strip()) if s]


def _said(sentence):
    w = re.findall(r"[a-z0-9]+(?:\.[0-9]+)?", sentence.lower())
    return w, set(w), {tuple(w[i:i + 3]) for i in range(len(w) - 2)}


def repeats(sentence, seen):
    """Whether a sentence says again what one in `seen` said: most three-word runs of the
    shorter of the two are in the other, and this one adds no number and at most three words
    of its own. ("Silica is the major constituent of sand", twice; but not Malaysia's palm
    oil after Indonesia's.)"""
    words, _, runs = _said(sentence)
    if len(words) < 5 or not runs:
        return False
    for ew, eset, eruns in seen:
        if not eruns or len(runs & eruns) / min(len(runs), len(eruns)) < 0.6:
            continue
        new = {x for x in words if x not in eset and x not in REPEAT_STOP}
        if len(new) <= 3 and not any(x[0].isdigit() for x in new):
            return True
    return False


def drop_repeats(text, seen):
    """`text` without the sentences that repeat one in `seen` or earlier in `text`, its
    paragraphs kept apart (one left empty goes). What it keeps is added to `seen`."""
    out = []
    for para in (text or "").split("\n"):
        if not para.strip():
            out.append(para)
            continue
        kept = []
        for s in _sentences(para):
            if repeats(s, seen):
                continue
            kept.append(s)
            seen.append(_said(s))
        if kept:
            out.append(" ".join(kept))
    return re.sub(r"\n{3,}", "\n\n", "\n".join(out)).strip("\n")


# --------------------------------------------------------------------------------------
# Measured values
# --------------------------------------------------------------------------------------
def split_template(t):
    """'{{Name|a=b|c}}' -> ('Name', ['a=b', 'c']): split at the template's own bars, not
    those of the templates and links inside it."""
    inner = t.strip()[2:-2]
    parts, cur, depth, i = [], [], 0, 0
    while i < len(inner):
        two = inner[i:i + 2]
        if two in ("{{", "[["):
            depth += 1
            cur.append(two)
            i += 2
        elif two in ("}}", "]]"):
            depth = max(0, depth - 1)
            cur.append(two)
            i += 2
        elif inner[i] == "|" and depth == 0:
            parts.append("".join(cur))
            cur = []
            i += 1
        else:
            cur.append(inner[i])
            i += 1
    parts.append("".join(cur))
    return parts[0].strip(), parts[1:]


def first_template(v):
    """The first whole {{template}} in v, or None."""
    i = v.find("{{")
    if i < 0:
        return None
    depth, j = 0, i
    while j < len(v):
        if v.startswith("{{", j):
            depth += 1
            j += 2
        elif v.startswith("}}", j):
            depth -= 1
            j += 2
            if depth == 0:
                return v[i:j]
        else:
            j += 1
    return None


def params(box):
    """An infobox's parameters, keys lowercased with spaces and underscores dropped; a value
    is taken whole, however many lines its templates run over. Chembox sections (a value that
    is itself a Chembox template) are read into the same map."""
    # references and comments say all sorts (a cited source's own figures, a value
    # commented out): only what the infobox shows counts
    box = re.sub(r"<!--.*?-->", "", box or "", flags=re.S)
    box = re.sub(r"<ref[^>/]*/>|<ref[^>]*>.*?</ref>", "", box, flags=re.S)
    # a nowiki'd IUPAC name is full of brackets that aren't links
    box = re.sub(r"<nowiki>.*?</nowiki>", "", box, flags=re.S)
    out = {}

    def walk(t, depth=0):
        if depth > 3:
            return
        _, parts = split_template(t)
        for part in parts:
            if "=" not in part:
                continue
            k, v = part.split("=", 1)
            k = re.sub(r"[ _\n]", "", k.lower())
            v = v.strip()
            inner = first_template(v)
            if inner and re.match(r"^\{\{\s*(Chembox|Infobox)", inner, re.I):
                walk(inner, depth + 1)
            elif k and re.match(r"^[a-z][a-z0-9]*$", k):
                out.setdefault(k, v)

    tpl = first_template(box)
    if tpl:
        walk(tpl)
    return out


LIST_TEMPLATES = r"ubl|unbulleted list|plainlist|plain list|flatlist|hlist|bulleted list|ubil"


def unwiki(v):
    """Wikitext to plain words: links to their text, lists joined, number templates read,
    anything else dropped. None when markup would be left over."""
    v = re.sub(r"<ref[^>]*/>|<ref[^>]*>.*?</ref>|<!--.*?-->", "", v or "", flags=re.S)
    v = re.sub(r"<br\s*/?>", "; ", v)
    v = re.sub(r"<su[bp]>(.*?)</su[bp]>", r"\1", v)
    v = re.sub(r"<[^>]+>", "", v)
    v = re.sub(r"\[\[(?:[^|\]]*\|)?([^\]]*)\]\]", r"\1", v)
    for _ in range(200):
        # the innermost template first
        t = re.search(r"\{\{([^{}]*)\}\}", v)
        if not t:
            break
        name, args = split_template(t.group(0))
        n = name.lower().strip()
        plain = [a.strip() for a in args if "=" not in a or re.match(r"^\s*\d", a)]
        named = dict(a.split("=", 1) for a in args if "=" in a and not re.match(r"^\s*\d", a))
        if re.fullmatch(LIST_TEMPLATES, n):
            rep = "; ".join(a.lstrip("* ").strip() for a in plain if a.strip())
        elif n in ("nowrap", "nobr", "chem", "chem2", "ce", "small", "abbr", "lang", "nowrap begin"):
            rep = "".join(plain[:1] if n in ("abbr", "lang") else plain)
        elif n in ("convert", "cvt") and len(plain) > 3 and plain[1].strip() in ("-", "–", "to", "and", "or"):
            # a range, {{convert|189|-|191|C|F K}}: both ends, then the unit
            unit = plain[3].strip()
            unit = "°" + unit if unit in ("C", "F") else unit
            rep = f"{plain[0].strip()}–{plain[2].strip()} {unit}"
        elif n in ("val", "convert", "cvt"):
            unit = named.get("u") or named.get("ul") or (plain[1] if len(plain) > 1 and n != "val" else "")
            unit = "°" + unit if unit.strip() in ("C", "F") else unit
            exp = named.get("e", "").strip()
            rep = (plain[0] if plain else "") + ("×10^" + exp if exp else "") + (" " + unit.strip() if unit else "")
        elif n in ("nbsp", "nnbsp", "thinsp", "spaces", "nbhyph"):
            rep = " "
        elif n == "e":
            rep = "×10^" + (plain[0] if plain else "")
        elif n in ("sup", "sub"):
            rep = plain[0] if plain else ""
        else:
            rep = ""
        v = v[:t.start()] + rep + v[t.end():]
    v = html.unescape(v.replace("&minus;", "-")).replace("\xa0", " ").replace("''", "")
    v = re.sub(r"\(\s*[^()]*=\s*\)", "", v)        # "(Ksp at 25 °C = )": a value that was a template
    v = re.sub(r"\(\s*\)", "", v)
    v = re.sub(r"\s+", " ", v)
    v = re.sub(r"\s*,?\s*;\s*", "; ", v)      # list items, however they were separated
    v = re.sub(r":;\s*", ": ", v).strip(" ,;")
    # markup left over (a template we don't read, a parameter that leaked in)
    if re.search(r"\{\{|\}\}|\[\[|\]\]|\||^\s*\w+\s*=|\w=", v):
        return None
    return v or None


def one_end(v):
    """'175-176 °C' / '175 to 176 °C' -> '175 °C': a range reads as its low end, and its
    dash is not a minus sign."""
    v = (v or "").replace("−", "-").replace("&minus;", "-").replace("&ndash;", "–")
    return re.sub(r"(-?\d+(?:\.\d+)?)\s*(?:-|–|to)\s*-?\d+(?:\.\d+)?", r"\1", v)


def first_number(v):
    v = re.sub(r"<ref[^>]*/>|<ref[^>]*>.*?</ref>|<!--.*?-->", "", v or "", flags=re.S)
    v = v.replace("−", "-").replace("&minus;", "-").replace("–", " ").replace(",", "")
    m = re.search(r"\{\{\s*(?:val|convert|cvt)\s*\|\s*(-?\d+(?:\.\d+)?)", v, re.I)
    if m:
        return float(m.group(1))
    m = re.search(r"(?<![\w.])(-?\d+(?:\.\d+)?)", v)
    return float(m.group(1)) if m else None


def infobox_temp(p, what, any_pressure=False):
    """(°C or None, note) for 'melting' or 'boiling' from an infobox's parameters. A value the
    infobox gives only at a lower pressure is (None, "reduced"), unless any_pressure."""
    key = {"melting": "meltingpt", "boiling": "boilingpt"}[what]
    alt = {"melting": "meltingpoint", "boiling": "boilingpoint"}[what]
    notes = " ".join(p.get(k, "") for k in (key + "notes", alt + "notes", what + "notes", key, alt, key + "c",
                                            alt + "c", what + "high"))
    note = None
    if re.search(r"\(\s*decompos\w*\s+(?:at|above)\s+[-−]?\d", notes, re.I) and re.match(r"\s*[-−]?\d", p.get(key, "")):
        # "38 °C (decomposes at 450 °C)": it boils at 38; the value stands
        note = None
    elif re.search(r"decompos", notes, re.I):
        note = "decomposes"
    elif re.search(r"sublim", notes, re.I):
        note = "sublimes"
    if not any_pressure and low_pressure(p, what):
        # given only at a lower pressure: not the value at normal pressure
        return None, note or "reduced"
    for suffix, conv in (("c", lambda x: x), ("k", lambda x: x - 273.15), ("f", lambda x: (x - 32) * 5 / 9)):
        for k in (key + suffix, alt + suffix, f"{alt}{suffix}"):
            if p.get(k):
                n = first_number(p[k])
                if n is not None:
                    return conv(n), note
    raw = p.get(key) or ""
    if raw:
        # read through its templates ({{cvt|600|C|F K}}) and spaces (&nbsp;) first
        raw = (unwiki(raw) or raw).replace("˚", "°")
        m = re.search(r"(-?\d+(?:\.\d+)?)\s*(?:°|&deg;)?\s*([CFK])\b", one_end(raw).replace(",", ""))
        if m:
            n, u = float(m.group(1)), m.group(2)
            return (n if u == "C" else n - 273.15 if u == "K" else (n - 32) * 5 / 9), note
    # a drug's infobox gives melting_point / boiling_point as bare numbers in °C
    raw = p.get(alt) or ""
    if raw:
        n = first_number(raw)
        m = re.search(r"(-?\d+(?:\.\d+)?)\s*(?:°|&deg;)?\s*([CFK])\b", one_end(raw).replace(",", ""))
        if m:
            n, u = float(m.group(1)), m.group(2)
            return (n if u == "C" else n - 273.15 if u == "K" else (n - 32) * 5 / 9), note
        if n is not None and not re.search(r"[A-Za-z]{3,}", unwiki(raw) or ""):
            return n, note
    return None, note


def low_pressure(p, what):
    """The pressure ("16 mmHg") a melting or boiling point is given at in an infobox, when it
    isn't the normal one; else None."""
    key = {"melting": "meltingpt", "boiling": "boilingpt"}[what]
    alt = {"melting": "meltingpoint", "boiling": "boilingpoint"}[what]
    for k in (key, alt, key + "c", alt + "c", key + "notes", alt + "notes"):
        got = reduced_pressure(p.get(k, ""))
        if got:
            return got
    return None


def liquid_density(v):
    """The liquid's density from a density list that gives the gas's first ("0.86 kg/m3 (gas)
    ... 0.6819 g/cm3 at −33.3 °C (liquid)"), in g/cm3; None when it gives none."""
    v = re.sub(r"^\s*\{\{\s*(?:ubli?|plainlist|unbulleted list)\s*\|", "", v or "", flags=re.I)
    for part in re.split(r"<br\s*/?>|\n|\|", v):
        if not re.search(r"\bliq", part, re.I):
            continue
        n = first_number(part)
        if n is None:
            continue
        if re.search(r"kg\s*/\s*m|g\s*/\s*(?:L|l|dm)\b", part):
            n /= 1000.0
        if 0.05 < n < 30:
            return n
    return None


def reduced_pressure(v):
    """The pressure a temperature's first entry is given at ("229 °C at 16 mmHg", "@10 Torr
    135 °C", notes "/20 mmHg"), when it isn't the normal one; else None. Only the first entry
    counts: a list's later ones are other conditions."""
    v = re.sub(r"^\s*\{\{\s*(?:ubl|plainlist|unbulleted list)\s*\|", "", v or "", flags=re.I)
    first = re.split(r"<br\s*/?>|\n\s*\||;", v)[0]
    m = re.search(r"(?:at|@)?\s*([\d.,]+)\s*(?:&nbsp;|\s)*(?:\[\[)?(mmHg|mm Hg|Torr|torr|mbar|hPa|kPa|Pa|atm|bar)\b", first)
    if not m:
        return None
    try:
        n = float(m.group(1).replace(",", ""))
    except ValueError:
        return None
    unit = m.group(2).replace("mm Hg", "mmHg").replace("torr", "Torr")
    normal = {"mmHg": 760, "Torr": 760, "mbar": 1013, "hPa": 1013, "kPa": 101.3, "Pa": 101325, "atm": 1,
              "bar": 1.013}[unit]
    return f"{m.group(1)} {unit}" if abs(n - normal) / normal > 0.05 else None


def infobox_density(p):
    for k in ("density", "densitygpcm3nrt", "densitygpcm3", "densitygplstp"):
        v = p.get(k)
        if not v:
            continue
        n = first_number(v)
        if n is None:
            continue
        if k == "densitygplstp" or re.search(r"g\s*/\s*(?:L|l|dm)\b|kg\s*/\s*m", v):
            n /= 1000.0
        if 0 < n < 30:
            return n
    return None


def wd_temp(entity, name):
    """°C from Wikidata's melting or boiling point (preferred rank first; at normal pressure)."""
    sts = (entity or {}).get("claims", {}).get(name, [])
    sts = sorted(sts, key=lambda s: not s.get("preferred"))
    for s in sts:
        v = s["value"]
        if not isinstance(v, dict):
            continue
        press = (s.get("q") or {}).get("P2077")
        if press and isinstance(press[0], dict) and abs(press[0]["amount"] - 1) > 0.05 and press[0].get("unit") == "Q177974":
            continue
        a, u = v["amount"], v.get("unit")
        if u == UNIT_C:
            return a
        if u == UNIT_K:
            return a - 273.15
        if u == UNIT_F:
            return (a - 32) * 5 / 9
    return None


def wd_density(entity):
    for s in (entity or {}).get("claims", {}).get("density", []):
        v = s["value"]
        if isinstance(v, dict) and v.get("unit") in DENSITY_UNITS:
            n = v["amount"] * DENSITY_UNITS[v["unit"]]
            if 0 < n < 30:
                return n
    return None


# An infobox that is only a template's name (an element's, "{{Infobox hydrogen}}"), perhaps
# with a setting or two ("{{Infobox phosphorus|engvar=en-GB}}"): the values are the template's.
BARE_INFOBOX = re.compile(r"^\{\{\s*(Infobox [^|{}]+?)\s*(?:\|\s*[\w-]+\s*=\s*[\w-]*\s*)*\}\}$", re.I)


def is_element_page(page):
    return any(BARE_INFOBOX.match((b or "").strip()) for b in page.get("infobox") or [])


def facts(page, entity, templates, liquefied=False):
    """Measured values for a substance, the infobox first and Wikidata where it has none.
    liquefied: a gas kept liquid ("Liquid Neon"), whose density is the liquid's at its
    boiling point, as an element's infobox gives it beside the gas's."""
    boxes = list(page.get("infobox") or [])
    for b in list(boxes):
        m = BARE_INFOBOX.match(b.strip())
        if m:
            t = templates.get("Template:" + m.group(1)[0].upper() + m.group(1)[1:])
            if t:
                boxes.append(t)
    p = {}
    for b in boxes:
        for k, v in params(b).items():
            p.setdefault(k, v)
    mp, mnote = infobox_temp(p, "melting")
    bp, bnote = infobox_temp(p, "boiling")
    src = {"mp": "Wikipedia" if mp is not None else None, "bp": "Wikipedia" if bp is not None else None}
    if mp is None and mnote is None:
        mp = wd_temp(entity, "melting_point")
        src["mp"] = "Wikidata" if mp is not None else None
    if bp is None and bnote in (None, "reduced"):
        w = wd_temp(entity, "boiling_point")
        low = first_number(p.get("boilingptc") or p.get("boilingpt") or p.get("boilingpoint") or "")
        if w is not None and bnote == "reduced" and low is not None and abs(w - low) < 10:
            w = None    # the same figure, its pressure left off
        bp = w
        src["bp"] = "Wikidata" if bp is not None else None
    out = {"melting_c": mp, "boiling_c": bp, "mnote": mnote, "bnote": bnote, "temp_source": src}
    if bnote == "reduced" and bp is None:
        # what the article does say: where it boils at the lower pressure it gives
        low, _ = infobox_temp(p, "boiling", any_pressure=True)
        if low is not None:
            out["boils_low"] = (low, low_pressure(p, "boiling"))
    d = infobox_density(p)
    if liquefied:
        d = first_number(p.get("densitygpcm3bp") or "") or liquid_density(p.get("density")) or d
    out["density"] = d if d is not None else wd_density(entity)
    for k, key in (("appearance", "appearance"), ("odor", "odor"), ("odor", "odour")):
        v = fit(unwiki(p.get(key, "")), 120)
        if v and not out.get(k):
            out[k] = v[0].upper() + v[1:]
    sol = unwiki(p.get("solubility", "") or p.get("solubilityinwater", "")) or ""
    if re.fullmatch(r"[\d.]+", sol or ""):
        sol += " mg/mL"   # a drug's infobox gives the number alone, in mg/mL
    sol = fit(sol, 80)
    if sol and re.fullmatch(r"[<>≤≥~]?\s*[\d.,]+", sol):
        sol = None        # a bare number with no unit says nothing
    if sol:
        out["solubility"] = sol
    return out


def fit(v, limit):
    """v if it fits in limit characters; for a list ('a; b; c'), as many of its first items
    as fit. None when not even the first does."""
    if not v:
        return None
    if len(v) <= limit:
        return v
    kept = []
    for item in v.split("; "):
        if len("; ".join(kept + [item])) > limit:
            break
        kept.append(item)
    return "; ".join(kept) or None


# Whether a library melting or boiling point the article doesn't confirm is kept (when it
# doesn't contradict anything). gen_pages.py --check reports how often the library agrees
# with the articles where both have a value.
KEEP_LIBRARY_TEMPS = True


def checked_values(sub, f):
    """The values the game shows for a substance: the article's (or Wikidata's) first, the
    library's where those have none and it is consistent; "decomposes" and "sublimes" said
    as a note; a boiling point below the melting point never. f: facts(), or None."""
    f = f or {}
    mnote, bnote = f.get("mnote"), f.get("bnote")
    mp, bp = f.get("melting_c"), f.get("boiling_c")
    lmp, lbp = sub.get("lib_mp"), sub.get("lib_bp")
    lib_ok = KEEP_LIBRARY_TEMPS and not (lmp is not None and lbp is not None and lmp > lbp)
    if mp is None and mnote is None and lib_ok:
        mp = lmp
    if bp is None and bnote is None and lib_ok:
        bp = lbp
    note = None
    if "sublimes" in (mnote, bnote):
        # no liquid at normal pressure: the one temperature worth giving is the sublimation's
        t = f.get("boiling_c") if f.get("boiling_c") is not None else f.get("melting_c")
        note = f"Sublimes at {fmt_c(t)}" if t is not None else "Sublimes"
        mp = bp = None
    elif "decomposes" in (mnote, bnote):
        t = f.get("boiling_c") if bnote == "decomposes" else f.get("melting_c")
        if t is not None and mp is not None and bnote == "decomposes" and mnote is None and t < mp:
            t = None    # "decomposes (anhydrous); 132 °C (tetrahydrate)": not this form's
        note = f"Decomposes at {fmt_c(t)}" if t is not None else "Decomposes on heating"
        bp = None
        if mnote == "decomposes":
            mp = None
    if mp is not None and bp is not None and mp > bp + 0.5:
        # the sources disagree: keep the article's, drop what came from the library
        if f.get("melting_c") is not None and f.get("boiling_c") is None:
            bp = None
        elif f.get("boiling_c") is not None and f.get("melting_c") is None:
            mp = None
        else:
            mp = bp = None
    # a value far from the state the game gives it at room temperature is a slip in one of
    # the sources (or the article is about the pure compound of a solution the game uses):
    # better unsaid. Liquefied gases ("Liquid Nitrogen") are liquid on purpose.
    state, cryo = sub.get("state"), (sub.get("name") or "").startswith("Liquid ")
    if state == "Liquid" and mp is not None and mp > 60:
        mp = None
    if state == "Liquid" and bp is not None and bp < -30 and not cryo:
        bp = None
    if state == "Solid" and mp is not None and mp < -30:
        mp = None
    if state == "Gas" and bp is not None and bp > 80:
        bp = None
    if note is None and bp is None and f.get("boils_low"):
        t, pressure = f["boils_low"]
        note = f"Boils at {fmt_c(t)} under {pressure}"
    density = f.get("density") if f.get("density") is not None else sub.get("lib_density")
    return {"melting_c": mp, "boiling_c": bp, "density": density, "phase_note": note}


def fmt_c(t):
    v = f"{t:.0f}" if abs(t) >= 10 else f"{t:.1f}"
    return v.replace("-", "\u2212") + " °C"


# --------------------------------------------------------------------------------------
# Choosing a substance's article
# --------------------------------------------------------------------------------------
def hill(formula):
    try:
        from gen_authored import atoms
        f = (formula or "").translate(SUB).replace(" ", "")
        f = re.sub(r"[⁺⁻⁰¹²³⁴⁵⁶⁷⁸⁹+−-]+$", "", f)
        # a polymer's repeat unit: (C2H3Cl)n -> C2H3Cl
        f = re.sub(r"^\((.+)\)[nₙ]$", r"\1", f)
        a = atoms(f)
        return tuple(sorted(a.items())) if a else None
    except Exception:
        return None


def same_formula(ours, entity):
    """True when the article's Wikidata formula is ours (or a whole multiple of it, as a
    polymer's repeat unit or a dimer is, or ours with water or a counter-ion the other
    records leave out); False when it is another compound's; None when either is unknown."""
    want = hill(ours)
    if not want:
        return None
    got = [hill(s["value"]) for s in (entity or {}).get("claims", {}).get("formula", []) if isinstance(s["value"], str)]
    got = [g for g in got if g]
    if not got:
        return None
    w = dict(want)
    for g in got:
        g = dict(g)
        if g == w:
            return True
        if set(g) == set(w):
            # whole multiples, element by element
            r = {e: g[e] / w[e] for e in w}
            if len({round(x, 3) for x in r.values()}) == 1:
                return True
        # the same skeleton with water, or a salt against its acid: carbon, nitrogen and the
        # heavy atoms agree, hydrogen and oxygen may not
        core = lambda d: {e: n for e, n in d.items() if e not in ("H", "O", "Na", "K", "Cl", "Li")}  # noqa: E731
        if core(g) and core(g) == core(w):
            return True
    return False


def plain(name):
    return re.sub(r"[^a-z0-9]", "", re.sub(r"\s*\([^)]*\)", "", (name or "").lower()))


def choose(rec, pages, entities):
    """(article, how, about) for a substance: `about` is None when the article is the
    substance's own, else the article's title, for one the content links on purpose for a
    related subject (an oxide to its element, an intermediate to the drug it makes, a crop to
    what is made from it): its text is shown under that title, and its values not used.
    (None, reason, None) when no article is confirmed."""
    for c in rec["candidates"]:
        page = pages.get(c["pageid"])
        if not page or page.get("missing") or c.get("disambiguation") or page.get("disambiguation"):
            continue
        if not page.get("full"):
            continue
        ent = entities.get(page.get("wikibase"))
        how = c["how"]
        match = same_formula(rec["formula"], ent)
        t, n = plain(page["title"]), plain(rec["name"])
        named = t in (n, n.rstrip("s"), n + "s", n + "es") or (len(t) > 3 and t == plain(re.sub(r".*\((.*)\).*", r"\1", rec["name"])))
        if match or named:
            return page, how, None
        if how.startswith("own"):
            # the content's own link: a related subject when the formulas differ or can't be
            # told (an oxide's element, the drug an intermediate makes, a crop's plant)
            return page, how, page["title"]
        if match is None and how in ("own-curid", "cas", "pubchem"):
            return page, how, None
        # anything else is another compound's article (a wrong link in the records): next
    return None, "no article confirmed", None


def chembox_smiles(scrape=None):
    """id -> the SMILES in the Chembox of each game substance's own article (the one choose()
    confirms as the substance's, never a related subject's), for the structure pictures
    gen_authored draws. The first SMILES the box gives is taken; gen_authored checks that its
    formula is the substance's before drawing it. Empty when the scrape is missing."""
    scrape = scrape if scrape is not None else load_scrape(SCRAPE)
    if not scrape:
        return {}
    pages, entities = scrape["pages"], scrape["entities"]
    out = {}
    for sid, sub in game_substances().items():
        rec = scrape["subs"].get(sid) or scrape["subs"].get(str(sid))
        if not rec:
            continue
        page, _, about = choose(current(rec, sub), pages, entities)
        if not page or about is not None:
            continue
        p = {}
        for box in page.get("infobox") or []:
            for k, v in params(box).items():
                p.setdefault(k, v)
        for key in ("smiles", "smiles1", "smiles2"):
            # a value may carry a template or markup around the string itself
            v = re.sub(r"\{\{[^{}]*\}\}|<[^>]+>|'''?", "", p.get(key) or "").strip()
            if v and " " not in v:
                out[int(sid)] = v
                break
    return out


NFPA_SPECIAL = {"W": "W", "OX": "OX", "SA": "SA", "W+OX": "W OX", "OX+W": "W OX"}


def own_boxes(scrape):
    """id -> the infoboxes (wikitext, one each) of each game substance's own article (the one
    choose() confirms as the substance's, never a related subject's): what its safety ratings
    are read from. An element's article has two: the element's infobox, then a Chembox
    holding only the hazards."""
    pages, entities = scrape["pages"], scrape["entities"]
    out = {}
    for sid, sub in game_substances().items():
        rec = scrape["subs"].get(sid) or scrape["subs"].get(str(sid))
        if not rec:
            continue
        page, _, about = choose(current(rec, sub), pages, entities)
        if not page or about is not None:
            continue
        out[int(sid)] = [b if isinstance(b, str) else str(b) for b in page.get("infobox") or []]
    return out


def chembox_nfpa(scrape=None):
    """id -> (health, fire, instability, special) from the NFPA 704 ratings in the Chembox (or
    element infobox) of each game substance's own article. All three numbers must be there and
    0 to 4; the third is NFPA-R in older boxes and NFPA-I (instability, its name since 2006)
    in newer ones. Special is one of NFPA 704's own (W reacts with water, OX oxidizer, SA
    simple asphyxiant) or None."""
    scrape = scrape if scrape is not None else load_scrape(SCRAPE)
    if not scrape:
        return {}
    rx = re.compile(r"\|\s*NFPA-([HFRIS])\s*=\s*([^|\n]*)")
    out = {}
    for sid, boxes in own_boxes(scrape).items():
        box = "\n".join(boxes)
        # an editor's note (<!-- NFPA-H: Health hazard ... -->) isn't the rating
        box = re.sub(r"<!--.*?-->", "", box, flags=re.S)
        v = {}
        for k, x in rx.findall(box):
            x = re.sub(r"<[^>]+>|\{\{[^{}]*\}\}|\}\}", "", x).strip()
            if x or k not in v:
                v[k] = x
        if not re.fullmatch(r"[0-4]", v.get("R", "")):
            v["R"] = v.get("I", "")
        hfr = [v.get(k, "") for k in "HFR"]
        if not all(re.fullmatch(r"[0-4]", x) for x in hfr):
            continue
        special = NFPA_SPECIAL.get(v.get("S", "").upper().replace(" ", ""))
        out[int(sid)] = (int(hfr[0]), int(hfr[1]), int(hfr[2]), special)
    return out


# The UN GHS hazard statements (and the EU's own additions, EUH), word for word: what a code in
# a Chembox's HPhrases means. A combined code (H300+H330) is read as its parts.
HAZARD_STATEMENTS = {
    "H200": "Unstable explosive",
    "H201": "Explosive; mass explosion hazard",
    "H202": "Explosive; severe projection hazard",
    "H203": "Explosive; fire, blast or projection hazard",
    "H204": "Fire or projection hazard",
    "H205": "May mass explode in fire",
    "H206": "Fire, blast or projection hazard; increased risk of explosion if desensitizing agent is reduced",
    "H207": "Fire or projection hazard; increased risk of explosion if desensitizing agent is reduced",
    "H208": "Fire hazard; increased risk of explosion if desensitizing agent is reduced",
    "H220": "Extremely flammable gas",
    "H221": "Flammable gas",
    "H222": "Extremely flammable aerosol",
    "H223": "Flammable aerosol",
    "H224": "Extremely flammable liquid and vapour",
    "H225": "Highly flammable liquid and vapour",
    "H226": "Flammable liquid and vapour",
    "H227": "Combustible liquid",
    "H228": "Flammable solid",
    "H229": "Pressurized container: may burst if heated",
    "H230": "May react explosively even in the absence of air",
    "H231": "May react explosively even in the absence of air at elevated pressure and/or temperature",
    "H232": "May ignite spontaneously if exposed to air",
    "H240": "Heating may cause an explosion",
    "H241": "Heating may cause a fire or explosion",
    "H242": "Heating may cause a fire",
    "H250": "Catches fire spontaneously if exposed to air",
    "H251": "Self-heating; may catch fire",
    "H252": "Self-heating in large quantities; may catch fire",
    "H260": "In contact with water releases flammable gases which may ignite spontaneously",
    "H261": "In contact with water releases flammable gas",
    "H270": "May cause or intensify fire; oxidizer",
    "H271": "May cause fire or explosion; strong oxidizer",
    "H272": "May intensify fire; oxidizer",
    "H280": "Contains gas under pressure; may explode if heated",
    "H281": "Contains refrigerated gas; may cause cryogenic burns or injury",
    "H290": "May be corrosive to metals",
    "H300": "Fatal if swallowed",
    "H301": "Toxic if swallowed",
    "H302": "Harmful if swallowed",
    "H303": "May be harmful if swallowed",
    "H304": "May be fatal if swallowed and enters airways",
    "H305": "May be harmful if swallowed and enters airways",
    "H310": "Fatal in contact with skin",
    "H311": "Toxic in contact with skin",
    "H312": "Harmful in contact with skin",
    "H313": "May be harmful in contact with skin",
    "H314": "Causes severe skin burns and eye damage",
    "H315": "Causes skin irritation",
    "H316": "Causes mild skin irritation",
    "H317": "May cause an allergic skin reaction",
    "H318": "Causes serious eye damage",
    "H319": "Causes serious eye irritation",
    "H320": "Causes eye irritation",
    "H330": "Fatal if inhaled",
    "H331": "Toxic if inhaled",
    "H332": "Harmful if inhaled",
    "H333": "May be harmful if inhaled",
    "H334": "May cause allergy or asthma symptoms or breathing difficulties if inhaled",
    "H335": "May cause respiratory irritation",
    "H336": "May cause drowsiness or dizziness",
    "H340": "May cause genetic defects",
    "H341": "Suspected of causing genetic defects",
    "H350": "May cause cancer",
    "H350i": "May cause cancer by inhalation",
    "H351": "Suspected of causing cancer",
    "H360": "May damage fertility or the unborn child",
    "H360F": "May damage fertility",
    "H360D": "May damage the unborn child",
    "H360FD": "May damage fertility. May damage the unborn child",
    "H360Fd": "May damage fertility. Suspected of damaging the unborn child",
    "H360Df": "May damage the unborn child. Suspected of damaging fertility",
    "H361": "Suspected of damaging fertility or the unborn child",
    "H361f": "Suspected of damaging fertility",
    "H361d": "Suspected of damaging the unborn child",
    "H361fd": "Suspected of damaging fertility. Suspected of damaging the unborn child",
    "H362": "May cause harm to breast-fed children",
    "H370": "Causes damage to organs",
    "H371": "May cause damage to organs",
    "H372": "Causes damage to organs through prolonged or repeated exposure",
    "H373": "May cause damage to organs through prolonged or repeated exposure",
    "H400": "Very toxic to aquatic life",
    "H401": "Toxic to aquatic life",
    "H402": "Harmful to aquatic life",
    "H410": "Very toxic to aquatic life with long lasting effects",
    "H411": "Toxic to aquatic life with long lasting effects",
    "H412": "Harmful to aquatic life with long lasting effects",
    "H413": "May cause long lasting harmful effects to aquatic life",
    "H420": "Harms public health and the environment by destroying ozone in the upper atmosphere",
    "EUH001": "Explosive when dry",
    "EUH014": "Reacts violently with water",
    "EUH018": "In use may form flammable/explosive vapour-air mixture",
    "EUH019": "May form explosive peroxides",
    "EUH029": "Contact with water liberates toxic gas",
    "EUH031": "Contact with acids liberates toxic gas",
    "EUH032": "Contact with acids liberates very toxic gas",
    "EUH044": "Risk of explosion if heated under confinement",
    "EUH066": "Repeated exposure may cause skin dryness or cracking",
    "EUH070": "Toxic by eye contact",
    "EUH071": "Corrosive to the respiratory tract",
}

# A Chembox's pictograms, by number ({{GHS|02|05}}) or by the symbol's name ({{GHS|flame}}).
GHS_SYMBOLS = {
    "exploding bomb": 1, "explosive": 1, "flame": 2, "flame over circle": 3, "oxidizer": 3,
    "gas cylinder": 4, "corrosion": 5, "corrosive": 5, "skull and crossbones": 6, "skull": 6,
    "exclamation mark": 7, "exclamation": 7, "health hazard": 8, "environment": 9,
}


def ghs_pictograms(v):
    """[1..9] from a GHSPictograms value: {{GHS|02|05}}, {{GHS|flame|corrosion}}, {{GHS02}}."""
    out = set()
    for m in re.finditer(r"\{\{\s*GHS\s*(\d{1,2})?\s*((?:\|[^{}]*)?)\}\}", v or "", re.I):
        args = ([m.group(1)] if m.group(1) else []) + [a.strip() for a in m.group(2).split("|")[1:] if "=" not in a]
        for a in args:
            n = int(a) if a.isdigit() else GHS_SYMBOLS.get(re.sub(r"\s+", " ", a.lower()))
            if n and 1 <= n <= 9:
                out.add(n)
    return sorted(out)


def hazard_codes(v):
    """The hazard statement codes of an HPhrases value ({{H-phrases|225|300+330|EUH014}}, or
    written out: H225, H319), in order, a combined code read as its parts; unknown ones and
    repeats left out."""
    v = re.sub(r"<!--.*?-->|<ref[^>/]*/>|<ref[^>]*>.*?</ref>", "", v or "", flags=re.S)
    parts = []
    for m in re.finditer(r"\{\{\s*(?:H-phrases?|HPhrases?|Hazard[- ]statements?)\s*((?:\|[^{}]*)?)\}\}", v, re.I):
        parts += [a for a in m.group(1).split("|")[1:] if "=" not in a]
    rest = re.sub(r"\{\{[^{}]*\}\}", " ", v)
    parts += re.findall(r"(?:EUH|H)\d{3}[A-Za-z]{0,2}(?:\s*\+\s*(?:EUH|H)?\d{3}[A-Za-z]{0,2})*", rest)
    codes = []
    for part in parts:
        for one in part.split("+"):
            m = re.fullmatch(r"\s*(EUH|H)?\s*(\d{3})([A-Za-z]{0,2})\s*", one)
            if not m:
                continue
            code = ("EUH" if m.group(1) == "EUH" else "H") + m.group(2) + m.group(3)
            if code not in HAZARD_STATEMENTS and code[:4] in HAZARD_STATEMENTS:
                code = code[:4]          # a suffix the table doesn't list: its main statement
            if code in HAZARD_STATEMENTS and code not in codes:
                codes.append(code)
    return codes


def chembox_ghs(scrape=None):
    """id -> (signal word or None, [pictograms 1..9], [hazard statement codes]) from the GHS
    classification in the Chembox of each game substance's own article. Those with no
    pictogram and no statement are left out."""
    scrape = scrape if scrape is not None else load_scrape(SCRAPE)
    if not scrape:
        return {}
    out = {}
    for sid, boxes in own_boxes(scrape).items():
        p = {}
        for box in boxes:
            for k, v in params(box).items():
                p.setdefault(k, v)
        pictos = ghs_pictograms(p.get("ghspictograms"))
        codes = hazard_codes(p.get("hphrases"))
        if not (pictos or codes):
            continue
        word = re.sub(r"[^a-z]", "", (unwiki(p.get("ghssignalword", "")) or "").lower())
        signal = word.capitalize() if word in ("danger", "warning") else None
        out[sid] = (signal, pictos, codes)
    return out


def rated_for_powder(scrape=None):
    """The ids whose article's hazard ratings cite a source for the powder ("Tungsten, powder,
    12 μm"): a fine powder burns and reacts where a solid piece of the same stuff doesn't."""
    scrape = scrape if scrape is not None else load_scrape(SCRAPE)
    if not scrape:
        return set()
    out = set()
    for sid, boxes in own_boxes(scrape).items():
        box = "\n".join(boxes)
        i = box.find("Chembox Hazards")
        if i < 0:
            continue
        hazards = first_template(box[box.rfind("{{", 0, i):]) or ""
        if re.search(r"\bpowder", hazards, re.I):
            out.add(sid)
    return out


def current(rec, sub):
    """The scrape's record with its own-link candidates dropped when the content has changed
    that link since the scrape (a wrong link fixed): the fixed one is fetched next time."""
    from scrape_wiki import parse_link
    old = [tuple(l[1:]) for l in rec["links"] if l[0] == "own"]
    now = parse_link(sub.get("link"))
    if not old or (now and old[0] == now):
        return rec
    return dict(rec, candidates=[c for c in rec["candidates"] if not c["how"].startswith("own")])


def wrong_links(subs, scrape):
    """Links the content gives that lead to another compound's article (for fixing)."""
    out = []
    for sid, rec in scrape["subs"].items():
        for c in rec["candidates"]:
            if c["how"] not in ("own-curid", "cas", "pubchem"):
                continue
            page = scrape["pages"].get(c["pageid"]) or {}
            ent = scrape["entities"].get(page.get("wikibase"))
            if page.get("title") and same_formula(rec["formula"], ent) is False and plain(page["title"]) != plain(rec["name"]):
                out.append(f"{sid} {rec['name']} ({rec['formula']}): {c['how']} -> {page['title']}")
    return out


# --------------------------------------------------------------------------------------
# The curriculum's links
# --------------------------------------------------------------------------------------
def reaction_topics(r, subs, title_topic):
    text = r.get("name", "")
    desc = r.get("description") or ""
    found = []

    def add(keys):
        for k in keys:
            if k not in found:
                found.append(k)

    for _, url in r.get("references") or []:
        if "wikipedia.org/wiki/" in url:
            t = urllib.parse.unquote(url.split("/wiki/", 1)[1]).replace("_", " ").split("#")[0]
            if t.lower() in title_topic:
                add([title_topic[t.lower()]])
    for pat, keys in curriculum.NAME_RULES:
        if re.search(pat, text, re.I):
            add(keys)
    if len(found) < 2:
        for pat, keys in curriculum.NAME_RULES:
            if keys[0] not in curriculum.NAME_ONLY and re.search(pat, desc, re.I):
                add(keys[:1])
                if len(found) >= 2:
                    break
    rs = [subs.get(x["substance_id"], {}) for x in r.get("reactants", [])]
    ps = [subs.get(x["substance_id"], {}) for x in r.get("products", [])]
    props = lambda xs, p: any(p in (x.get("props") or []) for x in xs)  # noqa: E731
    P = curriculum.PROPERTY_TOPICS
    if props(rs, "IsAcid") and props(rs, "IsBase"):
        add(P["neutralisation"])
    elif props(rs, "IsAcid") and props(rs, "IsMetal"):
        add(P["metal_in_acid"])
    if props(ps, "IsRadioactive"):
        add(P["radioactive"])
    if any("RequiresCatalyst" in c for c in r.get("conditions", []) if isinstance(c, dict)):
        add(P["catalyst"])
    if props(ps, "IsMedicine"):
        add(P["medicine"])
    if props(ps, "IsPolymer"):
        add(P["polymer"])
    found = found[:curriculum.MAX_REACTION_TOPICS]
    dh = r.get("enthalpy_change_kj_mol") or 0
    if len(found) < curriculum.MAX_REACTION_TOPICS and abs(dh) >= 1:
        add(P["exothermic"] if dh < 0 else P["endothermic"])
    return found[:curriculum.MAX_REACTION_TOPICS]


# --------------------------------------------------------------------------------------
# Output
# --------------------------------------------------------------------------------------
def q(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n") + '"'


def opt_num(v, digits=4):
    return "None" if v is None else f"Some({round(float(v), digits)!r})"


def opt_str(v):
    return "None" if not v else f"Some({q(v)})"


def wiki_url(title):
    return "https://en.wikipedia.org/wiki/" + urllib.parse.quote(title.replace(" ", "_"), safe="(),'_-.:")


def load_scrape(path):
    if not path.exists():
        return None
    S = defaultdict(dict)
    with lzma.open(path, "rt", encoding="utf-8") as f:
        for line in f:
            r = json.loads(line)
            t = r["type"]
            if t == "substance":
                S["subs"][r["id"]] = r
            elif t == "page":
                S["pages"][r["pageid"]] = r
            elif t == "entity":
                S["entities"][r["qid"]] = r
            elif t == "topic":
                S["topics"][r["key"]] = r
            elif t == "template":
                S["templates"][r["title"]] = r.get("wikitext")
            elif t == "meta":
                S["meta"] = r
    return S


# --------------------------------------------------------------------------------------
# Glossary
# --------------------------------------------------------------------------------------
# Most terms a page lists; past this, the row under the page stops helping.
TERMS_MAX = 12


def term_matcher():
    """A regex finding every glossary form as a whole word (not after a hyphen: 'non-toxic'
    isn't the glossary's 'toxic'), longest first, and a map from a match back to its term.
    The game finds the same words with the same rules (src/ui/glossary.rs)."""
    owner, alts = {}, []
    for key, t in glossary.TERMS.items():
        for f in t["forms"]:
            k = f if not f.islower() else f.lower()
            assert k not in owner, f"glossary form {f!r} belongs to {owner.get(k)} and {key}"
            owner[k] = key
            alts.append(f)
    alts.sort(key=lambda f: (-len(f), f))
    pat = "|".join(re.escape(f) if not f.islower() else "(?i:" + re.escape(f) + ")" for f in alts)
    rx = re.compile(r"(?<![\w-])(?:" + pat + r")(?!\w)")

    def key_of(m):
        w = m.group(0)
        return owner.get(w) or owner.get(w.lower())
    return rx, key_of


def terms_in(texts, rx, key_of, skip=()):
    """The glossary terms the texts use, in order of first use, each followed by the terms
    it brings along; at most TERMS_MAX."""
    out = []
    for text in texts:
        for m in rx.finditer(text or ""):
            k = key_of(m)
            for k2 in [k] + glossary.TERMS[k]["also"]:
                if k2 not in out and k2 not in skip:
                    out.append(k2)
    return out[:TERMS_MAX]


def build(args):
    subs = game_substances()
    reactions, eras = game_reactions()
    scrape = load_scrape(Path(args.scrape) if args.scrape else SCRAPE)
    pages = scrape["pages"] if scrape else {}
    entities = scrape["entities"] if scrape else {}
    report = Counter()
    lines = ["// assets/data/pages.ron",
             "// GENERATED by tools/data/gen_pages.py from Wikipedia and Wikidata (fetched by",
             "// tools/data/scrape_wiki.py) and tools/data/curriculum.py. Article text is CC BY-SA 4.0",
             "// (credited on each page); Wikidata's values are CC0.",
             "(",
             "    units: [" + ", ".join(f"({q(k)}, {q(n)})" for k, n in curriculum.UNITS) + "],",
             "    topics: {"]
    title_topic = {}
    topic_text = {}
    by_title = {p.get("title", "").lower(): p for p in pages.values() if p.get("full") and not p.get("missing")}
    for key, (unit, kind, title) in curriculum.TOPICS.items():
        rec = (scrape or {}).get("topics", {}).get(key) if scrape else None
        page = pages.get(rec.get("pageid")) if rec and rec.get("pageid") and rec.get("asked") == title else None
        # a topic renamed since the scrape: its article may have been fetched for a substance
        page = page or by_title.get(title.lower())
        real = (page or {}).get("title") or (rec or {}).get("title") or title
        title_topic[title.lower()] = key
        title_topic[real.lower()] = key
        lead = clip(split_sections(page.get("text", ""))[0], TOPIC_LEAD_MAX) if page else ""
        report["topics with text" if lead else "topics without text"] += 1
        topic_text[key] = lead
        lines.append(f"        {q(key)}: (unit: {q(unit)}, kind: {kind}, title: {q(real)}, url: {q(wiki_url(real))}, "
                     f"lead: {q(lead)}),")
    lines.append("    },")

    # which topics explain what
    lines.append("    reactions: {")
    for r in reactions:
        ts = reaction_topics(r, subs, title_topic)
        report["reactions with topics" if ts else "reactions without topics"] += 1
        if ts:
            lines.append(f"        {r['id']}: [" + ", ".join(q(t) for t in ts) + "],")
    lines.append("    },")
    lines.append("    vessels: {")
    for p, ts in curriculum.VESSEL_TOPICS.items():
        lines.append(f"        {p}: [" + ", ".join(q(t) for t in ts) + "],")
    lines.append("    },")
    lines.append("    eras: {")
    for e, ts in curriculum.ERA_TOPICS.items():
        assert e in eras, f"era {e!r} isn't one of the game's"
        lines.append(f"        {q(e)}: [" + ", ".join(q(t) for t in ts) + "],")
    lines.append("    },")

    # the substances' pages
    lines.append("    substances: {")
    contradictions, unconfirmed = [], []
    found_values = {}
    shown_text = {sid: [sub.get("description") or ""] for sid, sub in subs.items()}
    for sid in sorted(subs):
        rec = (scrape or {}).get("subs", {}).get(sid) if scrape else None
        if not rec:
            report["substances not in the scrape"] += 1
            continue
        page, how, about = choose(current(rec, subs[sid]), pages, entities)
        if not page:
            unconfirmed.append(f"{sid} {subs[sid]['name']}: {how} ({len(rec['candidates'])} candidates)")
            report["substances without a confirmed article"] += 1
            continue
        report[f"article found by {how}"] += 1
        lead, sections = split_sections(page.get("text", ""))
        # the game's own words come first on the page when they aren't the article's
        seen = []
        if subs[sid].get("text_source") != "Wikipedia":
            drop_repeats(subs[sid].get("description") or "", seen)
        whole = clean(lead)
        lead = clip(drop_repeats(whole, seen), LEAD_MAX)
        if not lead.strip():
            # the article's lead only says what the game's own words do: it keeps its say
            lead = clip(whole, LEAD_MAX)
        seen = seen[:0]
        if subs[sid].get("text_source") != "Wikipedia":
            drop_repeats(subs[sid].get("description") or "", seen)
        drop_repeats(lead, seen)
        chosen = pick_sections(sections, seen)
        entity = entities.get(page.get("wikibase"))
        title, name = plain(page["title"]), plain(subs[sid]["name"])
        if is_element_page(page) and title != name and title in name:
            # a form of the element ("White phosphorus" on "Phosphorus"): Wikidata's values are
            # the element's in general; the infobox lists each form's, this one's first
            report["forms of an element, Wikidata's values not used"] += 1
            entity = None
        f = facts(page, entity, scrape["templates"], liquefied=subs[sid]["name"].startswith("Liquid "))
        if about:
            # the related subject's values aren't this substance's
            report["pages on a related subject"] += 1
            f = {}
        else:
            found_values[sid] = f
        report["sections"] += len(chosen)
        shown_text[sid] += [lead] + [t for _, t in chosen]
        revised = (page.get("timestamp") or "")[:10]
        secs = ", ".join(f"({q(h)}, {q(t)})" for h, t in chosen)
        lines.append(
            f"        {sid}: (title: {q(page['title'])}, url: {q(wiki_url(page['title']))}, revised: {q(revised)}, "
            f"about: {opt_str(about)}, summary: {opt_str(page.get('shortdesc'))}, lead: {q(lead)}, sections: [{secs}], "
            f"appearance: {opt_str(f.get('appearance'))}, odor: {opt_str(f.get('odor'))}, "
            f"solubility: {opt_str(f.get('solubility'))}),")
        if args.show and sid == args.show:
            print(json.dumps({"page": page["title"], "how": how, "about": about, "lead": lead, "sections": chosen, "facts": f,
                              "shown": checked_values(subs[sid], f)}, ensure_ascii=False, indent=1))
    lines.append("    },")

    # the measured values, checked: every substance whose values change from the library's
    lines.append("    values: {")
    agree = Counter()
    for sid in sorted(subs):
        sub, f = subs[sid], found_values.get(sid)
        for k, lk in (("melting_c", "lib_mp"), ("boiling_c", "lib_bp")):
            if f and f.get(k) is not None and sub.get(lk) is not None:
                agree["agree" if abs(f[k] - sub[lk]) <= 3 else "differ"] += 1
        v = checked_values(sub, f)
        if f and f.get("melting_c") is not None and f.get("boiling_c") is not None and f["melting_c"] > f["boiling_c"] + 0.5:
            contradictions.append(f"{sid} {sub['name']}: melts {f['melting_c']:.1f}, boils {f['boiling_c']:.1f}")
        same = (v["melting_c"] == sub.get("lib_mp") and v["boiling_c"] == sub.get("lib_bp")
                and v["density"] == sub.get("lib_density") and not v["phase_note"])
        if same:
            continue
        for k in ("melting_c", "boiling_c", "density", "phase_note"):
            if v[k] is not None:
                report[f"shows {k}"] += 1
        lines.append(f"        {sid}: (melting_c: {opt_num(v['melting_c'], 2)}, boiling_c: {opt_num(v['boiling_c'], 2)}, "
                     f"density: {opt_num(v['density'], 5)}, phase_note: {opt_str(v['phase_note'])}),")
    lines.append("    },")

    # the glossary, and which terms each page uses
    rx, key_of = term_matcher()
    lines.append("    glossary: {")
    for key, t in glossary.TERMS.items():
        lesson = t["lesson"] or title_topic.get(t["wiki"].lower())
        assert lesson is None or lesson in curriculum.TOPICS, f"glossary {key}: no lesson {lesson!r}"
        forms = ", ".join(q(f) for f in t["forms"])
        lines.append(f"        {q(key)}: (term: {q(t['term'])}, text: {q(t['text'])}, url: {q(wiki_url(t['wiki']))}, "
                     f"lesson: {opt_str(lesson)}, forms: [{forms}]),")
    lines.append("    },")
    used = Counter()
    lines.append("    substance_terms: {")
    for sid in sorted(subs):
        ks = terms_in(shown_text[sid], rx, key_of)
        used.update(ks)
        report["substances with glossary terms"] += bool(ks)
        if ks:
            lines.append(f"        {sid}: [" + ", ".join(q(k) for k in ks) + "],")
    lines.append("    },")
    # what each name is built from (the name row on the page), and the NFPA 704 diamond
    lines.append("    name_terms: {")
    for sid in sorted(subs):
        ks = glossary.name_parts(subs[sid]["name"])
        report["substances whose name is explained"] += bool(ks)
        used.update(ks)
        if ks:
            lines.append(f"        {sid}: [" + ", ".join(q(k) for k in ks) + "],")
    lines.append("    },")
    nfpa = chembox_nfpa(scrape)
    report["substances with an NFPA 704 diamond"] = len(nfpa)
    lines.append("    safety: {")
    for sid in sorted(nfpa):
        h, f, r, sp = nfpa[sid]
        lines.append(f"        {sid}: (health: {h}, fire: {f}, instability: {r}, special: {opt_str(sp)}),")
    lines.append("    },")
    # the GHS classification, and the statements its codes stand for
    ghs = chembox_ghs(scrape)
    report["substances with a GHS classification"] = len(ghs)
    used_codes = set()
    lines.append("    ghs: {")
    for sid in sorted(ghs):
        signal, pictos, codes = ghs[sid]
        used_codes.update(codes)
        lines.append(f"        {sid}: (signal: {opt_str(signal)}, pictograms: [{', '.join(map(str, pictos))}], "
                     f"statements: [{', '.join(q(c) for c in codes)}]),")
    lines.append("    },")
    lines.append("    hazard_statements: {")
    for code in sorted(used_codes, key=lambda c: (c.startswith("EUH"), c)):
        lines.append(f"        {q(code)}: {q(HAZARD_STATEMENTS[code])},")
    lines.append("    },")
    # an element's: the same metal as a bar and as a powder are rated far apart (a compound
    # sold as a powder is rated as one anyway)
    powder = sorted(s for s in rated_for_powder(scrape) if (s in nfpa or s in ghs) and subs[s]["element"])
    report["substances whose ratings are the powder's"] = len(powder)
    lines.append("    powder_ratings: [" + ", ".join(map(str, powder)) + "],")
    lines.append("    topic_terms: {")
    for key in curriculum.TOPICS:
        # a lesson doesn't define its own subject back to itself
        own = {k for k, t in glossary.TERMS.items() if t["lesson"] == key}
        ks = terms_in([topic_text.get(key, "")], rx, key_of, skip=own)
        used.update(ks)
        if ks:
            lines.append(f"        {q(key)}: [" + ", ".join(q(k) for k in ks) + "],")
    lines.append("    },")
    unused = [k for k in glossary.TERMS if not used[k]]
    report["glossary terms"] = len(glossary.TERMS)
    report["glossary terms no page uses"] = len(unused)
    lines += [")", ""]
    if unused and args.verbose:
        print("Glossary terms no page uses:", ", ".join(unused))
    if agree:
        print(f"library temperatures vs the articles: {agree['agree']} agree within 3 °C, {agree['differ']} differ")
    text = "\n".join(lines)

    for k in sorted(report):
        print(f"{k:40s} {report[k]}")
    if not scrape:
        print("No scrape found (library/wiki/pages.jsonl.xz): the curriculum is written without text.")
    if contradictions:
        print(f"{len(contradictions)} with a boiling point below the melting point, left out:")
        for c in contradictions[:20]:
            print("  ", c)
    if scrape and args.verbose:
        wl = wrong_links(subs, scrape)
        print(f"{len(wl)} links in the content lead to another compound's article:")
        for w in wl:
            print("  ", w)
    if unconfirmed and args.verbose:
        print("Without a confirmed article:")
        for u in unconfirmed:
            print("  ", u)
    print(f"pages.ron                                {len(text.encode()) / 1e6:.1f} MB")
    if not args.check:
        OUT.write_text(text, encoding="utf-8")
        print(f"wrote {OUT}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--check", action="store_true", help="report only, write nothing")
    ap.add_argument("--show", type=int, help="print one substance's page")
    ap.add_argument("--verbose", action="store_true", help="list the substances without a confirmed article")
    ap.add_argument("--scrape", help="read this export instead of library/wiki/pages.jsonl.xz")
    build(ap.parse_args())


if __name__ == "__main__":
    main()
