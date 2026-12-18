[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

# <img src="assets/logo.svg" width="42" alt="logo"> ARA 2007 — Autopilot Decision Notebook

> See the fork in the road before the car has to choose.

## What it does

Explains how driver assistance decides: stopping distance, safety margin, time to collision and sensor horizon, with an honest capability level.

Level 2 means the human supervises constantly; the notebook never upgrades a system by wishful thinking. Wet roads halve friction: try friction 0.35 and watch the margin fork close.

The web interface is fully trilingual (English by default, Português, Español) with a visible selector and saved preference.

## Inputs

| Field | | Demo value |
|---|---|---|
| `speed_kmh` | Speed | 60 km/h |
| `gap_m` | Gap to obstacle | 45 m |
| `reaction_s` | System reaction | 0.8 s |
| `friction` | Road friction μ | 0.7  |
| `visibility_m` | Sensor visibility | 120 m |
| `level` | Capability level (SAE) | 2  |

## Metrics

| Metric | | Demo result |
|---|---|---|
| `stopping_m` | Stopping distance | 33.56 m |
| `margin_m` | Safety margin | 11.44 m |
| `ttc_s` | Time to collision | 2.70 s |
| `horizon_s` | Sensor horizon | 7.20 s |
| `score` | Decision score | 60.0 /100 |

## Demo (deterministic, offline)

```console
$ ./bin/ara2007 demo
stopping_m: 33.56 m
margin_m: 11.44 m
ttc_s: 2.70 s
horizon_s: 7.20 s
score: 60.0 /100
verdict: mid
```

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run it

Zero dependencies, standard library only. The server binds **127.0.0.1:20070** only.

```console
./bin/ara2007 demo
./bin/ara2007 decide exemplo/cenario.json
./bin/ara2007 grafico assets/grafico.svg
./bin/ara2007 serve        # http://127.0.0.1:20070
./bin/ara2007 --version
```

## JSON API

- `GET /api/health` → `{"ok":true,"agente":"ara2007","porta":20070}`
- `GET /api/demo` → demo scenario result as JSON
- `POST /api/decide` → JSON body with the input fields above; missing fields use demo defaults, values are clamped to safe ranges

## Tests

`make check` runs the test suite (including trilingual EN/PT/ES checks), regenerates the chart and diffs it byte for byte, and runs the demo plus the main command on the example.

## Privacy

Local and private: no cloud, no telemetry, no external requests. Your scenario never leaves this machine.

## Honest limits

Educational model only. It does not certify any vehicle or replace the manufacturer manual and traffic law.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
