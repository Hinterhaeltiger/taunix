---
sidebar_position: 1
title: Apps in Ruby
langs: [ruby]
sidebar_class_name: lang-item lang-ruby
---

# Apps in Ruby

A Taunus app in Ruby is a Ruby program and a [Slint](https://slint.dev) file. The window is written with the Taunus
design system (`@taunus/index.slint`), exactly as a Rust app's is; the Ruby side sets its properties and answers its
callbacks. `libtaunus_ui`, part of the system, compiles the `.slint` file when the app starts and sets the window up
the way the Rust framework does: the wallpaper's colours, text size, touch, keyboard and remote (focus engine and
Back), the on-screen keyboard, translations and the developer tools. A Ruby app looks and behaves like a Rust one —
the same file drawn by both gives the same pixels.

## Start

```sh
cargo install --git https://github.com/taunus-linux/taunix cargo-taunus
cargo taunus new          # GUI app, name "pebble", Ruby, your taunix checkout
cd pebble && ./run.sh
```

On the PC, `run.sh` needs `libtaunus_ui.so` from the checkout: `cargo build --release -p taunus-ui` there once (or set
`TAUNUS_UI_LIB` to the library). On the device Ruby, the library and the SDK are installed: push the folder with
`tdt push` and run `ruby app.rb`.

```text
pebble/
├── app.rb          the program
├── ui/app.slint    the window
└── lang/           en.json, template.json, one file per language
```

```ruby
require "taunus/ui"

app = Taunus::UI.load(File.join(__dir__, "ui/app.slint"), app_id: "com.example.Pebble", lang: File.join(__dir__, "lang"))
state = app.global(:Pebble)
state.on_greet { state.count += 1 }
app.run
```

## The window

`Taunus::UI.load(path, app_id:, lang: nil, component: nil)` compiles the file and creates its window (the last
exported component unless `component:` names one). `app.run` shows it and runs until it closes; `Taunus::UI.quit`
ends it early. The file imports the design system as in Rust; `Theme`, `Focus`, `FocusDir` and `FormFactor` are
available to it. See [UI components](../components/overview) for every widget and the
[design guidelines](../design/guidelines).

## Properties, callbacks, functions

Names are written with underscores in Ruby and dashes in Slint (`item_count` is `item-count`). They work on the
window (`app`) and on each exported global (`app.global(:Name)`):

| Slint | Ruby |
|---|---|
| `in-out property <int> count` | `g.count`, `g.count = 3`, `g.count += 1` |
| `callback picked(int, Item) -> string` | `g.on_picked { \|i, item\| "…" }` — the block's result is returned to Slint |
| `public function reset(n: int)` | `g.reset(4)` |
| a callback, from Ruby | `g.picked(1, { title: "a" })` |

An exception in a block is printed with its backtrace and the callback returns its type's default; the app goes on.
A value the property does not take (a string for an `int`, an unknown struct field) raises `Taunus::UI::Error`.

## Values

| Slint | Ruby |
|---|---|
| `int`, `float`, `length`, `duration`, `angle`, `percent` | Integer / Float (lengths in logical pixels, durations in ms) |
| `string` | String |
| `bool` | `true` / `false` |
| `color`, `brush` | `"#rrggbb"` or `"#rrggbbaa"` |
| `image` | a file path (`""` for none) |
| an enum | its value as a Symbol or String: `:very_busy` for `very-busy` |
| a struct | a Hash with Symbol keys; missing fields get their default |
| `[T]` | an Array (a copy), or a `Taunus::UI::ListModel` (live) |

## Lists

A `ListModel` is a list the window keeps in step with: give it to a property once and change it from Ruby. Changes
show at once, and when the UI edits a row (a two-way bound field, such as a `Switch` in a `for` row) the model has the
new value.

```ruby
rows = Taunus::UI::ListModel.new([{ title: "Milk", done: false }])
state.items = rows
rows << { title: "Bread" }
rows[0] = { title: "Oat milk", done: true }
rows.delete_at(1)
rows.each { |r| puts r[:title] }
```

Rows are checked against the property's element type when you change them, so a bad row raises where you wrote it.

## Threads and timers

The window lives on the thread that called `Taunus::UI.load` (the main one); touch it only there. Other Ruby
threads keep running while the event loop does: do slow work (network, files) on one and come back with `later`.

```ruby
Thread.new do
  text = fetch_weather              # slow
  Taunus::UI.later { state.weather = text }
end

clock = Taunus::UI.every(1) { state.now = Time.now.strftime("%H:%M") }
Taunus::UI.after(5) { clock.stop }
```

## Texts and languages

`lang/en.json` holds the app's texts by key, used in the `.slint` file with `@tr("pebble.title")`; add one file per
language (`de.json`, …). The design system's own texts come with it. The window follows the system language while it
runs. `Taunus::UI.language` is the current code (`"de"`) for texts the program makes itself.

## Form factors

The device's form factor applies on its own (`Theme.tv` in Slint); `Taunus::UI.tv?` tells Ruby. Use the theme's
widgets or `Tappable` for anything that can be pressed, so every screen works by touch and by remote.

## Checking the window

`TAUNUS_SHOT=shot.png ruby app.rb` draws the window once into a PNG (1280×800, or `shot.png:800x480`) instead of
showing it, with the theme's default colours. `TAUNUS_FORM_FACTOR=tv` and `TAUNUS_LANG=de` choose the form factor and
language, on the PC as well. `tdt layout` shows the running window's element tree on the device.

## Talking to the system

The [SDK](../sdk/) clients (`Taunus::Clockd::Client`, …) work in the same program; their events arrive on a reader
thread, so pass them to the window with `Taunus::UI.later`.
