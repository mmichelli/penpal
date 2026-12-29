#!/usr/bin/env python3
"""Well-known names from Wikidata (CC0), for pick.py to look through. `fetch.py <folder>` writes one file for each question;
`fetch.py <folder> brands food` asks only those.

How well known something is, is how many Wikipedias have a page about it. Nothing is sent but the question."""
import json, os, sys, time, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor

BRITAIN, NORWAY = "wd:Q145", "wd:Q20"
# What is asked for: the kinds of thing, on how many Wikipedias at least, and from which country.
ASKED = {
    "brands": ("wd:Q431289 wd:Q1668024 wd:Q507619 wd:Q18043413 wd:Q216107", 12, ""),
    "food": ("wd:Q16323605 wd:Q134768 wd:Q2095 wd:Q1778821 wd:Q18534542", 14, ""),
    "companies": ("wd:Q4830453 wd:Q891723 wd:Q6881511 wd:Q783794", 40, ""),
    "cars": ("wd:Q786820 wd:Q10429667 wd:Q3041255", 30, ""),
    "apps": ("wd:Q620615 wd:Q3220391 wd:Q1172284 wd:Q35127 wd:Q193424 wd:Q7397 wd:Q202833 wd:Q105759567", 30, ""),
    "games": ("wd:Q7889 wd:Q7058673 wd:Q196600", 45, ""),
    "machines": ("wd:Q8076 wd:Q10929058 wd:Q19723451 wd:Q22645 wd:Q811701", 30, ""),
    "norway": ("wd:Q4830453 wd:Q891723 wd:Q6881511 wd:Q783794 wd:Q431289 wd:Q507619 wd:Q18043413 wd:Q22687 wd:Q1616075 wd:Q11032 wd:Q46970 wd:Q3918", 5, NORWAY),
    "britain": ("wd:Q4830453 wd:Q891723 wd:Q6881511 wd:Q783794 wd:Q431289 wd:Q507619 wd:Q18043413 wd:Q22687 wd:Q1616075 wd:Q46970", 12, BRITAIN),
    "women": ("wd:Q11879590", 12, ""),
    "men": ("wd:Q12308941", 14, ""),
    "both": ("wd:Q3409032", 10, ""),
}


def ask(name, folder):
    kinds, least, country = ASKED[name]
    where = f"?x wdt:P17 {country}." if country else ""
    question = f"""SELECT DISTINCT ?name ?n WHERE {{ hint:Query hint:optimizer "None".
        VALUES ?kind {{ {kinds} }} ?x wdt:P31 ?kind. {where} ?x wikibase:sitelinks ?n.
        FILTER(?n >= {least}) ?x rdfs:label ?name. FILTER(LANG(?name) = "en") }} ORDER BY DESC(?n) LIMIT 4000"""
    request = urllib.request.Request(
        "https://query.wikidata.org/sparql",
        urllib.parse.urlencode({"query": question, "format": "json"}).encode(),
        {"User-Agent": "penpal-names/1.0 (open-source spelling helper)", "Accept": "application/sparql-results+json"},
    )
    for wait in (5, 20, 0):
        try:
            with urllib.request.urlopen(request, timeout=65) as answer:
                found = [[int(row["n"]["value"]), row["name"]["value"]] for row in json.load(answer)["results"]["bindings"]]
            with open(f"{folder}/{name}.json", "w") as file:
                json.dump(found, file, ensure_ascii=False)
            print(f"{name}: {len(found)}", flush=True)
            return True
        except OSError as wrong:
            print(name, "again:" if wait else "gave up:", wrong, file=sys.stderr)
            time.sleep(wait)
    return False


def main(folder, *only):
    os.makedirs(folder, exist_ok=True)
    with ThreadPoolExecutor(3) as at_once:
        sys.exit(not all(list(at_once.map(lambda name: ask(name, folder), only or ASKED))))


main(*sys.argv[1:])
