# taunus-browser

A web browser (one page, address bar, back / forward / reload), and a `WebView` element other Slint apps can embed.

    taunus-browser [URL]

Two binaries:

| Binary | What it is |
|---|---|
| `taunus-browser` | the app: Slint UI plus a small nested Wayland compositor |
| `taunus-webview` | the engine (GTK4 + WebKitGTK), the compositor's only client |

The engine's window is composed into an image shown in Slint; touch, pointer and keys go back to it, and a focused
text field raises the on-screen keyboard. The engine draws in software.

`taunus-webview` is installed with mode 0711, so the kernel keeps it non-dumpable. Only then does `taunus-keyd` give
it the key that protects saved logins.

Embedding: `ui/webview.slint` (`WebView` element and `WebPage` global), wired with `taunus_browser::bind!`.
Settings uses it for Google sign-in.
