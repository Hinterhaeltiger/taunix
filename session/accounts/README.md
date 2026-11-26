# taunix-accountsd

User daemon for the online services: it keeps the accounts, syncs calendars every 15 minutes into a local cache and
answers assistant questions.

| Kind | Service | Sign-in |
|---|---|---|
| `icloud` | iCloud calendars (CalDAV) | Apple ID and app-specific password |
| `caldav` | any CalDAV server | URL, user, password |
| `google` | Google Calendar, read-only | OAuth in the browser widget |
| `ics` | calendar link | URL |
| `microsoft` | Outlook / Exchange Online | device code (Microsoft Graph) |
| `homeassistant` | Home Assistant | URL and long-lived token |
| `claude` | Claude (Anthropic API) | API key |

Accounts are stored in `~/.config/taunix/accounts.json` (mode 600). Secrets never leave the daemon; clients get a
public view only.

Socket: `$XDG_RUNTIME_DIR/taunix-accountsd.sock`, JSON lines. The protocol is described at the top of `src/main.rs`.

Google sign-in needs an OAuth client in `build.conf` at build time (see `build.conf.example`). Without it, Google is
greyed out in Settings.

Source: `lib.rs` (account model) · `dav.rs` · `google.rs` · `graph.rs` · `ics.rs` · `assist.rs` (Home Assistant and
Claude) · `main.rs` (daemon).
