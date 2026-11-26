# taunix-voice

User daemon for the voice assistant. It listens for the wake word ("Hey Jarvis") on the little cores, records the
question until you stop speaking, transcribes it and answers with the on-device language model. The shell shows the
progress on the home screen.

- Wake word: openWakeWord models run with `tract`, from `/usr/share/taunix/voice` (downloaded at build time;
  the pretrained models are CC BY-NC-SA 4.0).
- Speech recognition: whisper.cpp (`base.en`), downloaded on the device to `~/.local/share/taunix/models/`. Built for the device only;
  PC builds test the wake word and end-of-speech detection.
- Memory: the speech model is unloaded while a language model (its own or Chat's) is loaded.

Socket: `$XDG_RUNTIME_DIR/taunix-voice.sock`, JSON lines; messages are described at the top of `src/main.rs`.

Testing without speaking into the device: `taunix-voice --feed FILE` sends raw 16 kHz mono s16le audio in place of
the microphones.

Source: `wake.rs` · `endpoint.rs` · `stt.rs` and `csrc/` · `main.rs`.
