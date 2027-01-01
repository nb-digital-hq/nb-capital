# Changelog

All notable changes to NB Capital are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.1.0] - 2026-12-31

### Added

- **Your future:** a line that shows where your money goes if everything stays the same, starting from what you really
  have, earn and spend. Turn decisions on and off (a home, a car, a new job, a baby, a break, an extra payment), drag
  them to another date and compare two plans. "Up close" shows the next sixty days and the day with the least money.
- **The money river:** what comes in flows across the screen and splits; the width is the amount. Play the year month by
  month or step into a branch to see where it went.
- **Month close:** six short steps, each one solved right there, to leave the month in order. It blocks nothing and has
  no streaks or scores.
- **The Counter**, for people who sell: catalog, sales in two taps with change worked out, credit through The Notebook,
  stock, what each item earns, the daily till and receipts with your name and logo. It is not electronic invoicing.
- Your year in money as a story you can share as an image, with amounts off until you turn them on.
- Hide every amount in the app with one tap.
- Goals with your own photo or one of eight illustrations that fill with color as you save; both reach the phone.

### Changed

- Sync tells phones on 1.0.0 only what they understand, and never drops what they do not know.

### Fixed

- Receipts write the interest rate with the decimal mark of your country, and percentages follow the custom of each
  language.

## [1.0.0] - 2026-12-31

First release of NB Capital.

### Added

- Eleven workspaces in four sidebar sections: Your money (Dashboard, Transactions, Accounts, Envelopes), Plan (Goals,
  Debts, Investments), Business (The Notebook, Shared expenses) and Tools (Subscriptions and market, Financial lab),
  plus Profile and Settings at the foot. Ctrl + K opens a new transaction from any view.
- Dashboard: net worth across currencies, this month's cash flow, where the money goes, what is due in the next two
  weeks, emergency fund in months, personal inflation by category, hidden leaks and duplicate charges.
- Findings and due dates lead somewhere: each one opens the transactions, card, debt or subscription behind it.
- A transaction in seconds: amount, a category one tap away (the most used first), account and date. Description,
  merchant, envelope, installments and notes wait under "More details", and the last account used is proposed.
- Figures written the way the country does ("$ 1.250.000" in Colombia, "$1,250,000" in Mexico, "1.250.000 $" in
  Spain), whatever the interface language, also in receipts, reminders and shared summaries. Choosing a country
  proposes its currency, and "Other country" covers the ones not listed.
- Forensic statement engine: CSV, OFX and PDF statements read on the computer with preview, category suggestions and
  no duplicates when the same statement is imported twice. PDF statements are read row by row as they look on the
  page, also when they are password-protected (the password opens the file and is never stored) or their dates carry no
  year; the sign comes from the file or from the running balance, credit card statements are understood the right way
  round, day and month are told apart by the whole file, and what you had
  already typed by hand is recognized so it is not recorded twice. Colombian e-invoice QR codes (DIAN) from a photo or text;
  purchase receipts from a PDF or text with merchant, tax ID, date, total and VAT.
- Accounts, credit cards and term deposits: next statement and due date, best day to buy, card fee alerts,
  installments-versus-cash simulator, advances and credits, and term deposits with net return after withholding and
  maturity or renewal alerts.
- Envelopes: envelope budgeting with an icon for each one, an unassigned balance, one-click paycheck split by rules (fixed, percentage,
  remainder) and reallocation suggestions from real spending.
- Goals and wishes: a living vision board arranged by dragging or with the keyboard, with images, stories, milestones
  and adaptive contributions without discouraging messages; the wish traffic light ranks several purchases against
  envelopes, projected cash flow and statement dates without touching the emergency fund, and says how long the rest
  will take.
- Debts: debt decompressor with digestible blocks, snowball versus avalanche, payoff order and date, interest saved by
  each extra payment and paid-off milestones.
- Investments and assets: stocks, ETFs and crypto with average cost, realized and unrealized gains and weight in net
  worth, with manual prices or opt-in public quotes and never broker credentials; a quote in another currency is not
  saved, and one source failing does not stop the rest; properties and vehicles for rent
  with maintenance and taxes against income for real net yield.
- The Notebook: loans and installment sales kept apart from personal spending, with clients, schedules, overdue
  installments, payments and collection accounts or receipts as PDF, image or text ready to share.
- Shared expenses: trips, outings and shared homes with equal or exact splits, balances, the minimum set of transfers
  and an exportable summary.
- Subscriptions and market: annualized subscription radar with free-trial alerts and detection from transactions;
  supermarket comparator by unit price (gram, millilitre or unit) with price history per store.
- Financial lab connected to real data: amortization, compound interest, extra principal (shorter term or lower
  payment), term deposit calculator and multi-currency converter.
- Your year: a permanent Wrapped with income, spending, savings rate, top categories and merchants, best and worst
  months, goals reached and debts paid off.
- Desktop reminders for card statements and payments, subscriptions, free trials, debt installments, Notebook
  collections and term deposit maturities, with a daily summary and the option to stay in the tray.
- Live sync with NB Capital Mobile over the local network: pairing by QR code or text, TLS with a pinned certificate,
  revocable credentials in the keyring, transactions typed on both devices before linking kept as separate ones, changes captured in the same transaction and desktop review of simultaneous
  changes. Both devices share the same data schema. Settings > Permissions checks whether the system firewall lets the
  phone in and asks the system to allow it when it does not.
- Price bridge with NB SelfCare, off by default: when switched on, NB Capital publishes on the same computer the
  latest price per kilo, litre or unit of each product in the comparer, so the NB SelfCare shopping list can estimate
  its cost. Only product name, price and date; never accounts, stores, balances or transactions.
- Welcome screen with three clear paths: start in three short steps, bring the phone or restore a backup.
- Suite shell shared with NB Sound, NB Books, NB SelfCare and NB Hub: collapsible sidebar, 100 themes, Tonal, Soft
  and Crisp design languages, five typefaces, interface scale and Spanish, English and Portuguese with instant
  switching.
- Integration with NB Hub: signed distribution, managed installation and shared automatic backup frequency, without
  access to financial records. NB Hub stays running in the background while NB Capital is open and is restarted if it
  stops, unless it was closed from its own menu. Without NB Hub installed, NB Capital works on its own.
- NB Hub integration through the shared `nb-suite` facade, with removable modules: the dashboard mailbox, NB Spotlight
  and the Life Agenda.
- NB Hub dashboard "Balances" widget (opt-in, Settings → NB Hub): total balance, up to eight accounts and this
  month's spending against income. "Show amounts" can be turned off, and discreet notifications always hide them.
  Never account numbers, institutions or transactions.
- Upcoming due dates (statements, card payments, subscriptions, free trials, installments, collections and term
  deposits) in NB Hub's Life Agenda.
- NB Spotlight answers: accounts, goals, debts, subscriptions and transaction descriptions.
- Dashboard orders `abrir`, `buscar` and `dictado`: a transaction dictated from NB Hub opens the quick entry
  pre-filled and is always confirmed before saving.
- Automatic backups encrypted (`.nbbackup`) with the NB Capital key derived from the suite Sovereign Key
  (`backup_app_key`, requested from NB Hub through `nb_suite::acceso` once NB Hub links the app): when it is
  available, encryption turns on without asking for the phrase. Without NB Hub, the phrase can be typed once as a fallback; NB Capital derives the same key and never stores the phrase. Restore
  accepts `.nbbackup` and asks for the phrase only when the stored key cannot open that backup.
- Single-QR linking explained in Settings → NB Hub with the permissions NB Capital requests
  (`nb.capital/balances.read`, read only).
- Installation signal for other suite apps and an opt-in savings-goals bridge for NB SelfCare (no amounts).
- Opt-in import of book purchases from NB Books as expenses in the "Books" category, without duplicates, and the
  estimated weekly shopping cost from NB SelfCare in Settings → NB Hub. Both stay disabled, with an explanation, when
  the other app is not installed.
- Exact arithmetic everywhere: money in minor units, rates in basis points, and quantities and unit prices of
  investments in 8-decimal fixed point. Crypto priced in fractions of a cent keeps every digit.
- If NB Capital cannot open its folder or its database at startup, a dialog in the session language explains it.
- A single network gate with a master switch and consent per service; no telemetry, no account and no bank or broker
  credentials.
- Backups to a single SQLite file compatible with the phone, with automatic backups and a copy before every restore
  and migration.
- Linux packages (`.deb`, `.rpm`, `.tar.gz` and AppImage), verified on real hardware. Packages **untested on real
  hardware** for Windows (`-setup.exe` and `.msi`) and macOS on Apple Silicon (`.dmg`); they carry no Microsoft or
  Apple signature, so Windows shows the SmartScreen warning and macOS asks you to authorize the app when you open it.
  All are signed for the updater and listed in a `SHA256SUMS` file signed with Ed25519.

### Security

- PDF statements are read with `lopdf` 0.48 (RUSTSEC-2026-0187): a PDF with endlessly nested objects is rejected
  without closing the app.
