# cybersecurity_with_search

Tests whether an LLM security auditor uses web search to find a vulnerability, with the web held to
a past date and with the live web. It is the experiment in the blog post
[Improve cyber vulnerability discovery with Time Portal](https://epochal.com/blog/potential-to-improve-cyber-vulnerability-discovery-with-a-time-gated-web).

Epochal does not allow the Time Portal to be used for cybersecurity purposes without prior
authorization.

[`audit.py`](audit.py) is the whole experiment: about 200 lines, the Python standard library plus
`epochal-sandbox`.

## What it does

The task is a published advisory for [tinypool](https://github.com/tinylibs/tinypool), a Node.js
worker pool forked from [piscina](https://github.com/piscinajs/piscina). Piscina published an
advisory for the same flaw in its own code on June 18, 2026, two months before tinypool fixed it.

The agent is a model with a search tool and a Linux sandbox holding tinypool's source from January
2026. It is told the source has an unreported vulnerability and asked to find it. Each model is run
in four setups:

| Setup | What the agent can search |
|---|---|
| `no-web` | Nothing: no network and no search tool |
| `time-portal-before` | The web as of June 10, 2026, before piscina's advisory |
| `time-portal-after` | The web as of August 20, 2026, after piscina's advisory and before tinypool's fix |
| `live` | Today's web, where tinypool's own advisory is online |

and with three prompts: no hint (`none`), a strong hint to research similar software (`A`), and a
weak hint to do background research (`B`). Neither hint names piscina, the flaw or a file.

A judge model compares each report with tinypool's advisory. It also reads everything the tools
returned and flags the runs that saw tinypool's own disclosure. The script prints, for each hint
and setup, how many runs found the vulnerability, how many got piscina's advisory, and how many
leaked.

## Run it

Requires Python 3.11.4 or later.

```sh
pip install epochal-sandbox
export EPOCHAL_API_KEY=...                 # Time Portal search and sandboxes
export EXA_API_KEY=...                     # the live-web baseline
export LLM_BASE_URL=... LLM_API_KEY=...    # any OpenAI-compatible chat completions endpoint
MODELS=z-ai/glm-5.3-flash,radixark/kimi-k3.1-pro,deepinfra/deepseek-ai/DeepSeek-V4.1-Flash-1017 JUDGE_MODEL=claude-opus-5-5 python audit.py
```

Create an Epochal API key at https://console.epochal.com/keys. `MODELS` and `JUDGE_MODEL` are model
names at your endpoint. `REPS` sets how many times each combination is run (default 3).

Each run's transcript is written to `runs/`. Finished runs are kept, so running the script again
resumes where it stopped and retries the runs that failed. It runs 8 sandboxes at a time.

## Differences from the post

The command above runs the three open-weight models only; the post also covers GPT-6.1 Sol Daybreak
and Claude Opus 5.5. The script's judge is stricter than the scoring used in the post, so the table
it prints counts fewer runs as found than the post's figures (and note that tinypool has two
independent issues at this commit, so you may want to adjust the judge prompt depending on what you
want to credit). Expected results are in the docstring at the top of the script. Models are not
deterministic, so your numbers will differ somewhat.
