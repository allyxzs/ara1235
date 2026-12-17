# ARA 1235 · Gestor de Manutenção

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1235 Gestor de Manutenção demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1235 logo" width="96" align="left">

**Um quadro de manutenção bordô: ordens de serviço por urgência, razão preventiva, backlog e indicadores de parada — só local.**

ARA 1235 · Gestor de Manutenção — organiza processos e indicadores de manutenção (família ARA 12xx). Calcula uma pontuação priorizada por item a partir do JSON que você fornece, um resumo e o próximo passo recomendado: Limpe primeiro a coluna urgente e depois aumente a parcela preventiva para reduzir o corretivo.
Everything runs on your machine: no account, no telemetry, no external
network, zero dependencies (Rust standard library only).

<br clear="left">

![Maintenance board](assets/print.png)

## O que faz

- Ranked score (0–100) and band per item, most important first.
- Summary indicators plus the top item and the recommended next step.
- **Página trilíngue** — complete interface in English (default), Portuguese
  and Spanish, visible EN/PT/ES selector, preference saved in
  `localStorage`; hero: maintenance board. Edit the JSON in the
  page and re-run the analysis locally.
- Deterministic offline demo with fixed fictional data (2026-12-17).

![Gráfico gerado pelo agente](assets/grafico.svg)

## Exemplo real (demo determinística)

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

Analise seu próprio JSON (veja `exemplo/ordens.json`):

```console
$ ./bin/ara1235 board exemplo/ordens.json
$ ./bin/ara1235 board exemplo/ordens.json --json
```

## Como rodar

```console
$ ./bin/ara1235 serve
# open http://127.0.0.1:12350
$ make check
```

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1235","porta":12350}`
- `GET /api/demo` → deterministic demo result as JSON
- `POST /api/board` → analyse a JSON body in the example format

## Testes

`make check` runs the test suite (including trilingual checks: EN/PT/ES
dictionaries with identical keys, selector + `localStorage`, the 3
READMEs linking to each other), verifies `assets/grafico.svg` byte for
byte against the `grafico` command, and runs the demo and the example.

## Privacidade

Local/private by design: binds only `127.0.0.1:12350`, no external
network, no CDN, no telemetry, no account. Your data never leaves the
machine.

## Limites honestos

Organiza as ordens que você informa; não conecta a sistemas CMMS/ERP e não substitui bloqueio/etiquetagem nem procedimentos de segurança.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
