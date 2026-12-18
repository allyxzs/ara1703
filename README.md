# ARA 1703 — Training Load Planner

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1703 logo">

> Balance hard weeks and recovery, one step at a time.

## What it does

Plans weekly training load from session minutes × RPE, computes daily load, monotony, strain, acute:chronic workload ratio and recovery balance, and flags risky jumps before they become injuries.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, deterministic)

```console
$ ./bin/ara1703 demo
Mon load    420 AU
Tue load      0 AU
Wed load    560 AU
Thu load    360 AU
Fri load      0 AU
Sat load    900 AU
Sun load    200 AU
weekly load 2440 AU | ACWR 1.16 (sweet) | monotony 1.17 | strain 2860
rest days 2 | hard days 1 | balance 66/100 | recommendation: hold
```

## Run it

```console
./bin/ara1703 serve        # http://127.0.0.1:17030
./bin/ara1703 plan exemplo/sessoes.json
./bin/ara1703 grafico assets/grafico.svg
make check
```

Local only: the server binds to `127.0.0.1:17030`. No network calls, no telemetry, no dependencies — standard library only. The web UI is fully trilingual (EN/PT/ES selector, preference saved in your browser, English by default).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1703","porta":17030}` · `GET /api/demo` · `POST /api/plan` with the example JSON.

## Tests

`make check` runs the test suite (including trilingual UI/README coverage), regenerates the chart and diffs it byte-for-byte, and runs the demo plus the main command on the bundled example.

## Privacy

Everything runs on your machine. Your data never leaves `127.0.0.1`; the only stored preference is the UI language in localStorage.

## Honest limits

Deterministic demo data is fictional. Formulas are documented in the code and intentionally simple; treat outputs as planning estimates.

⚠️ Training guidance only — not medical advice. Persistent pain or fatigue needs a qualified professional.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
