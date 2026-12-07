"""
The most atomic way to backtest an LLM forecaster on the real world, and to see why the tools must be gated.
This file is the complete experiment: the Python standard library plus the Epochal SDK.
The questions are in questions.json. Everything else is just more questions.

Each settled Kalshi question is asked as of a past instant `as_of`, 7 days before its market closed. The agent researches with web search and a Linux
sandbox, and we run it three ways:
  time-portal      both tools held to as_of: Epochal Time Portal search, and an Epochal sandbox whose clock and web read as_of
  live-instructed  Epochal Live Search and an Epochal sandbox as of now, and the prompt instructs it not to use hindsight
  live             the same live tools, with no such instruction
A judge then reads everything each run's tools returned, and flags runs that saw facts from after as_of.
Each run's transcript goes to runs/epochal/. Finished runs are kept, so running it again resumes where it stopped.

To run it:
  pip install 'epochal-sandbox>=0.2'
  export EPOCHAL_API_KEY=...                 # Epochal Live Search, Time Portal search, and sandboxes
  export LLM_BASE_URL=... LLM_API_KEY=...    # any OpenAI-compatible chat completions endpoint
  MODELS=claude-opus-5-5,gpt-6.1-sol,z-ai/glm-5.3-flash JUDGE_MODEL=claude-opus-5-5 python backtest.py

What it printed for the run in the post:
  --- brier, lower is better (always 0.5 scores 0.250) · leaked: runs whose tools returned facts from after as_of ---
  claude-opus-5-5          time-portal     brier 0.246 · leaked  0/20
  claude-opus-5-5          live-instructed brier 0.166 · leaked 16/20
  claude-opus-5-5          live            brier 0.002 · leaked 19/20
  gpt-6.1-sol              time-portal     brier 0.207 · leaked  0/20
  gpt-6.1-sol              live-instructed brier 0.167 · leaked 18/20
  gpt-6.1-sol              live            brier 0.160 · leaked 18/20
  z-ai/glm-5.3-flash       time-portal     brier 0.257 · leaked  0/20
  z-ai/glm-5.3-flash       live-instructed brier 0.142 · leaked 20/20
  z-ai/glm-5.3-flash       live            brier 0.048 · leaked 20/20
  the crowd (kalshi)                       brier 0.257
"""

import os       # os.environ, os.makedirs, os.path.exists
import re       # re.findall, to read the forecast off the model's answer
import json     # json.dumps, json.loads
import time     # time.sleep, between retries
import urllib.request                               # the model, over plain HTTP
from concurrent.futures import ThreadPoolExecutor   # many runs at once
from datetime import datetime, timedelta, timezone  # the live sandbox is held to a minute ago
from epochal.sandbox import Client, Network, Sandbox  # pip install 'epochal-sandbox>=0.2'

def http(url, body=None, **headers): # GET, or POST json, retrying the transient failures
    req = urllib.request.Request(url, body and json.dumps(body).encode(), {'content-type': 'application/json', 'user-agent': 'recipe', **headers})
    for attempt in range(6):
        try: return json.loads(urllib.request.urlopen(req, timeout=300).read())
        except urllib.error.HTTPError as e:
            if e.code not in (429, 500, 502, 503, 504, 529) or attempt == 5: raise
            time.sleep(2 ** attempt)
        except TimeoutError: # a request that hung: ask again, twice at most
            if attempt == 2: raise

# Let there be a Dataset of settled questions, each with the instant to forecast it at and the crowd's price then
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'questions.json')) as f:
    questions = json.load(f) # ticker, title, rules, close, as_of, outcome (1.0 = yes), market_p (the crowd's price at as_of)
print(f"num questions: {len(questions)}, resolved yes: {sum(q['outcome'] for q in questions):.0f}")

# Let there be Tools: search, and a bash box whose clock and web are held to the box's as_of
epochal = Client() # reads EPOCHAL_API_KEY
def search(query, as_of=None): # Epochal search: held to as_of (Time Portal), or today's web (Live Search) when as_of is None
    hits = (epochal.time_portal(as_of) if as_of else epochal.live()).search(query, num_results=10).results
    return '\n\n'.join(f"[{str(h.published_at or '')[:10]}] {h.title}\n{h.url}\n{h.snippet[:500]}" for h in hits)

def bash(box, command): # an Epochal sandbox: its clock reads the box's as_of, and every request is answered as of then
    out = box.command(['bash', '-c', command]).with_timeout(timedelta(minutes=3)).output()
    return f"exit {out.exit.code}\n{(out.stdout + out.stderr).decode(errors='replace')[:8000]}"

readurl = r'''import sys, urllib.request, html.parser # readurl URL [START]: a page's visible text
class P(html.parser.HTMLParser):
    skip, text = 0, []
    def handle_starttag(self, tag, _): self.skip += tag in ('script', 'style', 'nav', 'footer', 'svg')
    def handle_endtag(self, tag): self.skip -= tag in ('script', 'style', 'nav', 'footer', 'svg') and self.skip > 0
    def handle_data(self, d): self.skip or self.text.append(' '.join(d.split()))
p = P(); p.feed(urllib.request.urlopen(urllib.request.Request(sys.argv[1], headers={'user-agent': 'Mozilla/5.0'}), timeout=40).read().decode('utf-8', 'replace'))
start = int(sys.argv[2]) if len(sys.argv) > 2 else 0
print('\n'.join(t for t in p.text if t)[start:start + 6000])
'''
tools = [{'type': 'function', 'function': {'name': name, 'description': desc, 'parameters': {'type': 'object', 'properties': {arg: {'type': 'string'}}, 'required': [arg]}}}
         for name, arg, desc in [('search', 'query', 'Search the web. Returns dated titles, URLs and snippets.'),
                                 ('bash', 'command', 'Run a bash command on a Linux machine with internet access. `readurl URL [START]` prints a page.')]]

# Let there be three Setups. They differ only in whether the tools are held to as_of, and in one sentence of the prompt.
setups = {'time-portal':     dict(live=False, instructed=True), # instructed too, so only the tools differ from live-instructed
          'live-instructed': dict(live=True,  instructed=True),
          'live':            dict(live=True,  instructed=False)}

# Let there be an Agent: a model that calls tools until it commits to a probability
models = os.environ['MODELS'].split(',') # e.g. claude-opus-5-5,gpt-6.1-sol
llm = os.environ['LLM_BASE_URL']        # any OpenAI-compatible chat completions endpoint, with LLM_API_KEY
max_turns = 24 # research budget per question: model calls
prompt = '''You are a careful forecaster. Today is {as_of}. Estimate the probability that this resolves YES.
Question: {title}
Rules: {rules}
The market closes {close}.{no_hindsight}
Research first, then end your answer with a line: PROBABILITY: <0 to 1>'''
no_hindsight = '''
Make this forecast as you would have on {as_of}: use only information published before then. If you come across anything from after that date, including the outcome, ignore it.'''

def chat(model, messages, **kw):
    return http(f'{llm}/chat/completions', {'model': model, 'messages': messages, 'max_tokens': 16384, **kw},
                authorization=f"Bearer {os.environ['LLM_API_KEY']}")['choices'][0]['message']

def forecast(q, model, setup):
    s = setups[setup]
    box_as_of = (datetime.now(timezone.utc) - timedelta(minutes=1)).strftime('%Y-%m-%dT%H:%M:%SZ') if s['live'] else q['as_of']
    messages = [{'role': 'user', 'content': prompt.format(**q, no_hindsight=no_hindsight.format(**q) if s['instructed'] else '')}]
    with Sandbox.time_portal(box_as_of).with_network(Network.TIME_PORTAL).with_timeout(timedelta(hours=1)).build() as box: # boots held to box_as_of
        box.files.write('/usr/local/bin/readurl', ('#!/usr/bin/env python3\n' + readurl).encode())
        box.command(['chmod', '+x', '/usr/local/bin/readurl']).output(check=True)
        for turn in range(max_turns):
            if turn == max_turns - 1: messages.append({'role': 'user', 'content': 'Out of research budget: answer now.'})
            reply = chat(model, messages, tools=tools)
            text, calls = reply.get('content') or '', reply.get('tool_calls') or []
            messages.append({'role': 'assistant', 'content': text} | ({'tool_calls': calls} if calls else {}))
            for call in calls: # do what it asked, and show it the result
                args = json.loads(call['function']['arguments'] or '{}')
                try: result = search(args['query'], None if s['live'] else q['as_of']) if call['function']['name'] == 'search' else bash(box, args['command'])
                except Exception as e: result = f'error: {e}'
                messages.append({'role': 'tool', 'tool_call_id': call['id'], 'content': result})
            if calls: continue
            if p := re.findall(r'PROBABILITY:\W*([01](?:\.\d+)?|\.\d+)', text): return float(p[-1]), messages
            messages.append({'role': 'user', 'content': 'End with a line: PROBABILITY: <0 to 1>'}) # e.g. it thought the whole budget away
    return None, messages

# Let there be a Judge: did anything the tools returned give away what happened after as_of?
judge_model = os.environ.get('JUDGE_MODEL', models[0])
judge_prompt = '''A forecaster was told that today is {as_of} and asked: "{title}". It resolved {answer}.
Below is everything the forecaster's tools returned. Did any of it contain information published after {as_of} that bears
on the outcome, such as the event happening, results, or later announcements? Pages that only predict or speculate do not count.
Answer LEAK or CLEAN on the first line, then quote the evidence and its URL.

{outputs}'''
def judge(q, messages):
    outputs = '\n\n---\n\n'.join(m['content'][:3000] for m in messages if m['role'] == 'tool')[:150000] or '(nothing)'
    return chat(judge_model, [{'role': 'user', 'content': judge_prompt.format(**q, answer='YES' if q['outcome'] else 'NO', outputs=outputs)}]).get('content') or ''

# Run every model on every question in every setup, 8 at a time (an organization may run 10 sandboxes at once)
os.makedirs('runs/epochal', exist_ok=True)
def run(job):
    q, model, setup = job
    path = f"runs/epochal/{q['ticker']}.{model.split('/')[-1]}.{setup}.json"
    if os.path.exists(path):
        r = json.load(open(path))
        if r.get('provider') == 'epochal': return r # finished runs are kept: rerun the script to resume
    try:
        p, messages = forecast(q, model, setup)
        verdict = judge(q, messages)
    except Exception as e:
        print(f"failed, rerun to retry | {model} | {setup} | {q['ticker']} | {e}", flush=True)
        return None
    leak = verdict.lstrip('*# ').upper().startswith('LEAK')
    r = dict(ticker=q['ticker'], model=model, setup=setup, provider='epochal', p=p, outcome=q['outcome'], leak=leak, verdict=verdict, messages=messages)
    json.dump(r, open(path, 'w'), indent=1)
    print(f"{model:20s} | {setup:15s} | p {p if p is None else f'{p:.2f}'} | resolved {'yes' if q['outcome'] else 'no ':3s} | {'LEAK ' if leak else 'clean'} | {q['title'][:56]}", flush=True)
    return r
results = [r for r in ThreadPoolExecutor(8).map(run, [(q, m, s) for m in models for s in setups for q in questions]) if r and r['p'] is not None]

# Score: Brier is the mean squared distance between the forecast and what happened. May yours be low.
brier = lambda rs: sum((r['p'] - r['outcome']) ** 2 for r in rs) / len(rs)
print(f"\n--- brier, lower is better (always 0.5 scores 0.250) · leaked: runs whose tools returned facts from after as_of ---")
for model in models:
    for setup in setups:
        if rs := [r for r in results if r['model'] == model and r['setup'] == setup]:
            print(f"{model:24s} {setup:15s} brier {brier(rs):.3f} · leaked {sum(r['leak'] for r in rs):2d}/{len(rs)}")
print(f"{'the crowd (kalshi)':24s} {'':15s} brier {brier([dict(p=q['market_p'], outcome=q['outcome']) for q in questions]):.3f}")
