# Resources

Files for the image that are neither programs nor configuration.

## ringtones/

Sounds for alarms, timers and other apps. Put `.flac`, `.mp3`, `.oga`, `.ogg`, `.opus` or `.wav` files here; the
next `cargo xtask rootfs` (then `deploy`) or `cargo xtask sync` brings them to the device, as
`/usr/share/taunus/ringtones/`. A removed file also leaves the device.

Name and artist come from the file's tags (without a title: the file name). Apps read them through the
`taunus-ringtones` crate (`libs/media/ringtones`). The built-in "Chime" is always there.

The folder's content is ignored by git: music is usually not yours to publish.
