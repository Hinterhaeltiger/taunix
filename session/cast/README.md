# taunix-castd

Makes the device a speaker for phones. Runs in the session (labwc autostart) and follows Settings › Casting.
All switches are on unless turned off.

| casting | done by | setting (`settings.json`) | builds |
|---|---|---|---|
| Bluetooth | WirePlumber (`a2dp_sink` role) | `cast_bluetooth` | all |
| AirPlay (classic, not AirPlay 2) | `shairport-sync` | `airplay_speaker` | all |
| Spotify Connect | `spotifyd` | `spotify_speaker` | debug |

- **Bluetooth**: only paired phones can play (pair in Settings › Bluetooth). Off writes
  `~/.config/wireplumber/wireplumber.conf.d/20-taunix-cast.conf` and restarts WirePlumber (a short gap in sound).
- **AirPlay**: while on, anyone on the network can play to the device.
- **Spotify**: while on, anyone on the network can pick the speaker (Spotify Premium). The phone hands over its
  own sign-in; it stays in `$XDG_RUNTIME_DIR/taunix-spotify` (memory) and is deleted when the switch goes off.
  Spotify refuses the track keys to librespot (and so `spotifyd`) for newer accounts: they sign in, but every
  track fails with `audio key error` ([librespot#1649](https://github.com/librespot-org/librespot/issues/1649)).

Sound goes through PipeWire at the device's volume. Log: `/tmp/taunix-castd.log`.
