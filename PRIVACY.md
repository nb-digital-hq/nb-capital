# Privacy Statement

This statement describes, in technical and binding terms, what NB Capital does with your data. It is enforced by the
code and by automated checks that run on every change; where a guarantee depends on a check, the check is named. The
detailed Spanish reference is [docs/audit/privacy.md](docs/audit/privacy.md).

## 1. Data sovereignty

* **Everything is local.** Your profile, accounts, transactions, envelopes, goals, debts, investments, The Notebook,
  shared expenses, subscriptions, prices and settings live in your
  user directories (`~/.local/share/nb-capital` on Linux, `%APPDATA%\NB Capital` on Windows,
  `~/Library/Application Support/NB Capital` on macOS). There is no server operated by the project that receives them.
* **No account.** No feature requires registration, an email address, a licence key or a sign-in.
* **Portability.** A backup file holds every record and restores it on another computer or on NB Capital Mobile.
  Backups contain financial data without encryption; store them in a protected place.
* **Your statements never leave.** Bank statements (CSV, OFX, PDF) and e-invoice QR codes are read on your computer;
  the file is not uploaded, copied to a server or kept after the import.
* **No credentials.** No feature asks for, stores or uses bank, card or broker logins. Investment prices are entered by
  hand or fetched from public sources by symbol.

## 2. Zero telemetry

NB Capital contains **no** analytics, usage tracking, crash reporting, advertising identifiers or remote logging. The
module named `telemetry` writes local log files only, and it redacts content: logs never contain amounts, names,
merchants, descriptions, paths or keys. This is enforced by `scripts/check-registro.mjs` on every change.

## 3. Network access

Every outgoing connection passes through one module, `src-tauri/src/net.rs`. Any network client used elsewhere fails
the build checks (`scripts/check-network.mjs`). The gate enforces, in order:

1. **The global switch.** When it is off, no connection is opened at all.
2. **Per-service consent.** Each service has its own switch in Settings and states what it receives.
3. **Allowed hosts.** Each service can only reach its own hosts.

| Service | What is sent | When |
|---|---|---|
| Stock and ETF prices (stooq.com) | The symbols of the investments you marked for online prices, never quantities or costs | When you press "Update prices online" |
| Crypto prices (api.coingecko.com) | The coin identifiers you marked for online prices, never quantities or costs | When you press "Update prices online" |
| Exchange rates (open.er-api.com) | Your main currency code | When you press "Update online" in the converter |
| Updates (github.com) | Installed version and platform | When you check for updates |
| Phone link | Your records, only to your paired phones on the local network | While the link is allowed and a paired phone syncs |

## 4. Local network

* **NB Capital Mobile:** the desktop listens only on a private local address, with TLS and a pinned certificate.
  Pairing needs a one-time code valid for five minutes. Each phone keeps a revocable credential; removing a phone
  closes its access at once. Financial records travel only between your paired devices.

* **NB SelfCare price bridge (off by default):** when you switch it on in Settings > NB Hub, NB Capital writes on
  the same computer a file with the latest price per kilo, litre or unit of each product in the comparer (name,
  price, currency and date) so NB SelfCare can price its shopping list. It never contains accounts, stores, balances
  or transactions, never leaves the computer, and is deleted when you switch the bridge off.

## 5. Secrets

The link identity and the paired phones are stored in the operating-system keyring, never in settings files, the
database, backups or logs.

## 6. Notifications

Operating-system notifications can be visible to others. With discreet notifications on, reminders show no amounts,
merchants or names, only that something is due. The application does not guarantee delivery of a payment reminder;
due dates remain your responsibility.

## 7. Institutional use

This application does not report financial or usage data to any institution, bank or credit bureau. Institutional services, if any are
deployed, are separate products under their own agreements and cannot read local data through this application.

## 8. Changes

Any change to this statement is made in the same change as the code it describes, and is visible in the repository
history.
