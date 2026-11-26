# Key and auth services (root)

Two root daemons. Root has no password; these decide what the session may get. Both accept a caller only after
`src/verify.rs` shows it is the expected program: right binary, not traced, non-dumpable, only trusted code mapped.

## taunix-keyd

Hands out per-user encryption keys, each only to the one program it belongs to (`browser` →
`/usr/local/bin/taunix-webview`). Socket `/run/taunix-keyd.sock`; keys in `/data/keys/UID/NAME`.

## taunix-authd

The only holder of the passcode. It checks codes for the shell and Settings, slows down repeated wrong codes (also
across restarts), signs proofs that the passcode was entered, and turns rooted debugging on and off (it starts and
stops `tdtd --root`). Socket `/run/taunix-authd.sock`; state in `/data/keys/authd`.

    taunix-authd pubkey                        the public key (hex)
    taunix-authd request PURPOSE               ask the user, print the signed token
    taunix-authd verify TOKEN PURPOSE NONCE    check a token (exit 0 = valid)

The full request list is at the top of `src/bin/authd.rs`.

Nothing the session user can write may ever grant root.

Source: `main.rs` (keyd) · `bin/authd.rs` · `guard.rs` (authd's state) · `verify.rs` · `lib.rs`.
OpenRC: `image/rootfs/etc/init.d/taunix-keyd`, `taunix-authd`.
