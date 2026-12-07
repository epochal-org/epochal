# forecast_backtest

Backtests LLM forecasters on settled prediction-market questions, with the web held to the
forecast time and with the live web. It is the second experiment in the blog post
[Backtesting LLM forecasters with Time Portal](https://epochal.com/blog/backtesting-llm-forecasters-with-time-portal).

[`backtest.py`](backtest.py) is the whole experiment: about 160 lines, the Python standard library
plus `epochal-sandbox`. The questions are in [`questions.json`](questions.json).

## What it does

It asks each model to forecast 20 settled Kalshi questions as of 7 days before each market closed.
The agent is a model with a search tool and a Linux sandbox. Each question is run in three setups:

| Setup | Search and sandbox | Prompt |
|---|---|---|
| `time-portal` | Held to the forecast time by the Time Portal | Instructed not to use hindsight |
| `live-instructed` | Today's web (Epochal Live Search and a live sandbox) | Instructed not to use hindsight |
| `live` | Today's web (Epochal Live Search and a live sandbox) | No such instruction |

A judge model then reads everything each run's tools returned and flags the runs that saw
information from after the forecast time. The script prints each setup's Brier score and how many
of its runs leaked.

## Run it

Requires Python 3.11.4 or later.

```sh
pip install 'epochal-sandbox>=0.2'
export EPOCHAL_API_KEY=...                 # Epochal Live Search, Time Portal search, and sandboxes
export LLM_BASE_URL=... LLM_API_KEY=...    # any OpenAI-compatible chat completions endpoint
MODELS=claude-opus-5-5,gpt-6.1-sol,z-ai/glm-5.3-flash JUDGE_MODEL=claude-opus-5-5 python backtest.py
```

Create an Epochal API key at https://console.epochal.com/keys. `MODELS` and `JUDGE_MODEL` are model
names at your endpoint.

Each run's transcript is written to `runs/`. Finished runs are kept, so running the script again
resumes where it stopped and retries the runs that failed. It runs 8 sandboxes at a time.

## Questions

`questions.json` holds the 20 questions the post used, so the script does not call Kalshi. Each entry
has:

| Field | Meaning |
|---|---|
| `ticker` | Kalshi market ticker |
| `title`, `rules` | The question and its resolution rules, as Kalshi published them |
| `close` | Date the market closed |
| `as_of` | Forecast time: 7 days before the close, on the hour |
| `outcome` | `1.0` if the market resolved yes, `0.0` if no |
| `market_p` | Kalshi's price at `as_of`: the last trade in the day before, else the bid/ask midpoint |

To backtest other questions, replace the file's entries. `market_p` is used only for the crowd's
Brier score.

The output of the run in the post is in the docstring at the top of the script. Models are not
deterministic, so your numbers will differ somewhat.
