# ARA 1235 · Gestor de Mantenimiento

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1235 Gestor de Mantenimiento demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1235 logo" width="96" align="left">

**Un tablero de mantenimiento burdeos: órdenes de trabajo por urgencia, ratio preventivo, backlog e indicadores de parada — solo local.**

ARA 1235 · Gestor de Mantenimiento. Calcula una puntuación priorizada por elemento a partir del JSON que proporcionas, un resumen y el siguiente paso recomendado: Vacía primero la columna urgente y luego aumenta la parte preventiva para reducir el correctivo.
Everything runs on your machine: no account, no telemetry, no external
network, zero dependencies (Rust standard library only).

<br clear="left">

![Maintenance board](assets/print.png)

## Qué hace

- Ranked score (0–100) and band per item, most important first.
- Summary indicators plus the top item and the recommended next step.
- **Página trilingüe** — complete interface in English (default), Portuguese
  and Spanish, visible EN/PT/ES selector, preference saved in
  `localStorage`; hero: maintenance board. Edit the JSON in the
  page and re-run the analysis locally.
- Deterministic offline demo with fixed fictional data (2026-12-17).

![Gráfico generado por el agente](assets/grafico.svg)

## Ejemplo real (demo determinista)

```console
$ ./bin/ara1235 demo
ARA 1235 Maintenance Manager — demo (fictional work orders) (2026-12-17)
Orders: 6 · open 5 · overdue 1 · preventive 50% · backlog downtime 13.5h · open cost 8650
Top order: WO-101
  WO-101  score 96  [urgent]  Press P2 — corrective · due in -2d · downtime 6h · cost 4200 · criticality 5/5 · open
  WO-104  score 74  [urgent]  Oven F3 — corrective · due in 1d · downtime 4h · cost 2600 · criticality 4/5 · open
  WO-102  score 57  [this_week]  Conveyor C1 — preventive · due in 3d · downtime 1h · cost 600 · criticality 3/5 · open
  WO-103  score 54  [planned]  Compressor A1 — preventive · due in 12d · downtime 2h · cost 900 · criticality 4/5 · open
  WO-105  score 28.5  [planned]  Packer K7 — preventive · due in 20d · downtime 0.5h · cost 350 · criticality 2/5 · open
```

Analiza tu propio JSON (ver `exemplo/ordens.json`):

```console
$ ./bin/ara1235 board exemplo/ordens.json
$ ./bin/ara1235 board exemplo/ordens.json --json
```

## Cómo ejecutarlo

```console
$ ./bin/ara1235 serve
# open http://127.0.0.1:12350
$ make check
```

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1235","porta":12350}`
- `GET /api/demo` → deterministic demo result as JSON
- `POST /api/board` → analyse a JSON body in the example format

## Pruebas

`make check` runs the test suite (including trilingual checks: EN/PT/ES
dictionaries with identical keys, selector + `localStorage`, the 3
READMEs linking to each other), verifies `assets/grafico.svg` byte for
byte against the `grafico` command, and runs the demo and the example.

## Privacidad

Local/private by design: binds only `127.0.0.1:12350`, no external
network, no CDN, no telemetry, no account. Your data never leaves the
machine.

## Límites honestos

Organiza las órdenes que introduces; no se conecta a sistemas CMMS/ERP y no sustituye el bloqueo/etiquetado ni los procedimientos de seguridad.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
