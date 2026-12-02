# apigen

    apigen csharp OUT_DIR API.toml...     Taunus.Runtime.cs and <Service>.g.cs in OUT_DIR (`@LIST` stands for the files named in LIST)
    apigen ruby OUT_DIR API.toml...       taunus.rb and taunus/runtime.rb, taunus/<service>.rb in OUT_DIR
    apigen check API.toml...

## api.toml

    service = "Clockd"                 PascalCase; the C# namespace is Taunus.Clockd, the client ClockdClient
    socket = "taunus-clockd.sock"      file name in $XDG_RUNTIME_DIR
    doc = "..."

    [[types]]                          a struct on the wire
    name = "Alarm"
    [[types.fields]]
    name = "hour"                      the JSON key
    type = "u32"
    doc = "..."

    [[events]]                         a message from the service; it is told apart by its first field's key
    [[requests]]                       a message to the service
    const = { timer = "start" }        keys with a fixed text
    [[requests.fields]]
    name = "delete"                    the JSON key ...
    param = "id"                       ... and what the method calls the argument (optional)

    [[replies]]                        a message that answers a request: `{"reply": rid, ...}`
    reply = "Added"                    on a request: the client sends a `rid` and returns this reply (an `error` key
                                       in the answer becomes an ApiError); `reply` may name an event too
    const = { sync = true }            constants can be text, booleans and integers

A service that takes one line of text per connection (the shell) has `[[commands]]` instead:

    [[commands]]
    name = "OpenApp"
    line = "open {app_id}"             the text sent; {name} is filled from the fields
    returns = true                     the answer comes back as text (default: none)
    timeout_s = 5
    [[commands.fields]]
    name = "app_id"

Types: `u32 u64 i64 bool string`, a struct name, `[T]` (list), `[T; N]` (array), `T?` (may be null). A request's fields can
be numbers, text, booleans and structs.
