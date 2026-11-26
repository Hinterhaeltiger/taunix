# what images of before the system services had: the shell scripts, the fixed audio nodes, doas, Flatpak,
# macropad. The session user leaves the input group (taunix-hwd reads the keys)
rm -f /usr/local/sbin/firstboot /usr/local/sbin/data-mount /usr/local/sbin/usb-gadget /usr/local/sbin/taunix-audio \
	/usr/local/sbin/taunix-factory-reset /etc/init.d/taunix-audio /etc/pipewire/pipewire.conf.d/10-taunix-speaker.conf \
	/etc/pipewire/pipewire.conf.d/11-taunix-mic.conf /usr/local/share/taunix/flathub.flatpakrepo \
	/usr/local/share/applications/macropad.desktop /usr/local/bin/macropad
rm -rf /etc/doas.d /opt/macropad
rc-update -q del taunix-audio default 2>/dev/null
rc-update -q add taunix-hwd default
rc-service -q taunix-hwd start
delgroup pad input 2>/dev/null
true
