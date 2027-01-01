# NB Capital

<p align="center">
  <img src="docs/assets/branding/NB_Capital.svg" alt="NB Capital" width="112" height="112">
</p>

<p align="center">
  <strong>Your money, your debts, your goals and your small business in one place. On your own devices, and nowhere else.</strong>
</p>

<p align="center">
  <img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-blue.svg">
  <img alt="Version 1.1" src="https://img.shields.io/badge/version-1.1-informational.svg">
  <img alt="Platforms: Linux, Windows, macOS" src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey.svg">
  <img alt="Built with Rust and Tauri 2" src="https://img.shields.io/badge/Rust%20%2B%20Tauri%202-runtime-orange.svg">
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte%205-interface-ff3e00.svg">
  <img alt="Zero telemetry" src="https://img.shields.io/badge/telemetry-none-success.svg">
</p>

<p align="center">
  <strong>English</strong> · <a href="README.es.md">Español</a>
</p>

---

## TL;DR

NB Capital is a free, open-source personal finance app for the desktop. It reads your bank statements **on your own
computer**, finds hidden leaks and duplicate charges, splits your paycheck into envelopes in one click, shows the
shortest way out of debt and keeps the notebook of everyone who owes you money. Your phone captures expenses with NB
Capital Mobile; both devices meet over your local network. It works **fully offline**, needs **no account**, never asks
for bank or broker credentials, and sends **nothing** anywhere unless you switch on a specific service. It is part of
the NB Digital suite.

## Features

| Area                                 | What you get                                                                                                                                                                                                                                                                                                                                                  |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Dashboard**                        | Net worth across currencies, this month's cash flow, where the money goes, what is due in the next two weeks, your emergency fund in months, and personal inflation by category                                                                                                                                                                               |
| **Your future**                      | A line that carries your real money forward: drop a home, a car, a new job or a baby on it, move them to another date and compare two plans; "up close" shows the tightest day of the next sixty                                                                                                                                                              |
| **The money river**                  | Everything that came in and where it went, as a river whose width is the amount, month by month or branch by branch                                                                                                                                                                                                                                           |
| **Month close**                      | Six short steps to leave the month in order: uncategorized, repeated charges, subscriptions that went up, envelopes and what comes next. No streaks, no scores                                                                                                                                                                                                |
| **The Counter**                      | For people who sell: catalog with photos, sales in two taps, change, stock, margins, credit through The Notebook, the daily till and receipts with your logo. Not electronic invoicing                                                                                                                                                                        |
| **Forensic statements**              | Import CSV, OFX and PDF statements locally, with preview and no duplicates; read Colombian e-invoice QR codes (DIAN) from a photo or text and purchase receipts from PDF or text; detect hidden leaks and duplicate charges                                                                                                                                   |
| **Envelopes**                        | Envelope budgeting with an "unassigned" balance, one-click paycheck split by rules (fixed, percentage, remainder) and reallocation suggestions from your real spending                                                                                                                                                                                        |
| **Goals and wishes**                 | A living vision board you arrange by dragging (or with the keyboard), with images, milestones and suggested contributions; the wish traffic light tells you if a purchase fits now                                                                                                                                                                            |
| **Debts**                            | Debt decompressor comparing snowball and avalanche, payoff order and date, and the impact of an extra monthly payment                                                                                                                                                                                                                                         |
| **Cards, credits and term deposits** | Credit card forecasts (next statement, due date, best day to buy, card fee), installments-versus-cash simulator, the real cost of cash advances, term deposits with net return after withholding and maturity alerts                                                                                                                                          |
| **Investments and assets**           | Stocks, ETFs and crypto with average cost, realized and unrealized gains; manual prices or opt-in public quotes (never broker credentials); properties and rentals with net yield                                                                                                                                                                             |
| **The Notebook**                     | Loans and installment sales for small businesses: clients, schedules, overdue installments, payments and receipts as PDF, image or text                                                                                                                                                                                                                       |
| **Shared expenses**                  | Trips, outings and shared homes: equal or exact splits, balances and the minimum set of transfers to settle up                                                                                                                                                                                                                                                |
| **Subscriptions & groceries**        | Subscription radar with free-trial alerts and detection from your transactions; supermarket comparator by unit price with price history and, if you switch it on, its prices for the NB SelfCare shopping list                                                                                                                                                |
| **Financial lab**                    | Amortization tables, compound interest, extra principal (shorter term or lower payment), term deposit calculator and a multi-currency converter                                                                                                                                                                                                               |
| **Your year**                        | A permanent "Wrapped": income, spending, savings rate, top categories and merchants, best and worst months, goals reached and debts paid off                                                                                                                                                                                                                  |
| **Interface**                        | Spanish, English and Portuguese, switched instantly; the 100 suite themes, three interface styles, five typefaces and interface scaling                                                                                                                                                                                                                       |
| **NB Digital suite**                 | With NB Hub: managed installation and updates, the opt-in "Balances" dashboard widget, Spotlight search, due dates in the Life Agenda and encrypted `.nbbackup` copies with the Sovereign Key. Optional bridges, off by default, with NB SelfCare (savings goals and supermarket prices) and NB Books (book purchases). NB Capital works fully without NB Hub |

NB Capital gives you information to decide; it is not financial, tax or investment advice.

## Screenshots and video

[![A tour of NB Capital](docs/assets/screenshots/demo-poster.webp)](docs/assets/video/nb-capital-demo.mp4)

*A short tour recorded from the real application ([MP4](docs/assets/video/nb-capital-demo.mp4)).*

| Dashboard | Your future | The money river |
|---|---|---|
| ![Dashboard: net worth, the month and what is due](docs/assets/screenshots/dashboard.webp) | ![Your future: a three-year line with decisions on it](docs/assets/screenshots/your-future.webp) | ![The money river: what came in and where it went](docs/assets/screenshots/money-river.webp) |

| Month close | The Counter | The Notebook |
|---|---|---|
| ![Month close: the first of six steps](docs/assets/screenshots/month-close.webp) | ![The Counter: catalog and a sale in progress](docs/assets/screenshots/counter.webp) | ![The Notebook: a client, a loan and its payments](docs/assets/screenshots/notebook.webp) |

| Transactions | Envelopes | Goals |
|---|---|---|
| ![Transactions with filters](docs/assets/screenshots/transactions.webp) | ![Envelopes with what is left in each one](docs/assets/screenshots/envelopes.webp) | ![Goal board with illustrations that fill with color](docs/assets/screenshots/goals.webp) |

| Debts | Cards | Investments |
|---|---|---|
| ![Debts and the payoff plan](docs/assets/screenshots/debts.webp) | ![Credit cards: statement, due date and best day to buy](docs/assets/screenshots/credit-cards.webp) | ![Investments with cost and gains](docs/assets/screenshots/investments.webp) |

| Subscriptions | Shared expenses | Your year |
|---|---|---|
| ![Subscription radar](docs/assets/screenshots/subscriptions.webp) | ![Shared expenses and who settles with whom](docs/assets/screenshots/shared-expenses.webp) | ![Your year in money](docs/assets/screenshots/wrapped.webp) |

The names and amounts in these images were generated for the demonstration; they belong to no one.

## Privacy guarantees

Enforced by code and by automated checks, not by promises. The full statement is in [PRIVACY.md](PRIVACY.md).

- **Zero telemetry.** No analytics, no crash reporting, no usage tracking. Logs stay on your disk and never contain
  amounts, names, merchants or paths.
- **Your statements never leave.** CSV, OFX, PDF and QR codes are parsed on your computer.
- **No credentials.** NB Capital never asks for bank, card or broker logins.
- **One network gate.** Every outgoing connection passes through a single module with a global switch and per-service
  consent; any network client outside it fails the build checks.
- **Your devices only.** The phone link stays on your local network, encrypted with a pinned certificate. There is no
  cloud and no account.

## Architecture at a glance

```mermaid
flowchart LR
  UI["Interface<br/>SvelteKit 2 + Svelte 5<br/>Material 3"] -- "typed bridge<br/>(generated types)" --> RT["Runtime<br/>Rust + Tauri 2"]
  RT --> DB[("SQLite (WAL)<br/>schema shared with mobile")]
  RT --> SYNC["Phone link<br/>local network, TLS"]
  RT --> NET{{"net.rs<br/>single network gate"}}
  NET -. "only with consent" .-> WEB(("Public prices<br/>and rates"))
```

More detail in [docs/architecture](docs/architecture/README.md) (Spanish).

## Quick install

Download the package for your system from the [release page](https://github.com/nb-digital-hq/nb-capital/releases)
and verify it against `SHA256SUMS` and its Ed25519 signature `SHA256SUMS.sig`
([how](docs/developer/releases.md#verificar-una-descarga)).

| System                           | Package                               |
| -------------------------------- | ------------------------------------- |
| Debian, Ubuntu and derivatives   | `.deb`                                |
| Fedora, openSUSE and derivatives | `.rpm`                                |
| Arch and any other distribution  | `.tar.gz` (uses the system WebKitGTK) |
| Portable, no installation        | AppImage                              |
| Windows 10 and 11                | `-setup.exe` or `.msi`                |
| macOS on Apple Silicon           | `.dmg`                                |

Linux is the verified platform. Windows and macOS are published **untested on real hardware**. They carry no
Microsoft or Apple signature, so Windows shows a SmartScreen warning and macOS asks you to allow the app the first
time. Reports from those platforms are welcome.

To build from source:

```bash
pnpm install && pnpm build
pnpm tauri dev
```

Requirements and details: [developer setup](docs/developer/setup.md) (Spanish).

## Documentation

| If you want to...              | Read                                                                               |
| ------------------------------ | ---------------------------------------------------------------------------------- |
| Use the application            | [User guide](docs/user/README.md)                                                  |
| Understand how it is built     | [Architecture](docs/architecture/README.md)                                        |
| Know why it is built this way  | [ADR](docs/adr/README.md)                                                          |
| Evaluate it for an institution | [Institution](docs/institution/README.md)                                          |
| Contribute                     | [CONTRIBUTING.md](CONTRIBUTING.md) and [developer guide](docs/developer/README.md) |
| Work on it with an AI agent    | [AGENTS.md](AGENTS.md)                                                             |

## Licence

NB Capital is released under the Apache License 2.0. See [LICENSE](LICENSE), [NOTICE](NOTICE) and
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). "NB", "NB Digital" and "NB Capital" are trademarks of NB Digital
([TRADEMARKS.md](TRADEMARKS.md)).
