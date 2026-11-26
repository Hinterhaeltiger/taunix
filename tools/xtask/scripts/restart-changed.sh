for p in /proc/[0-9]*; do
	e=$(readlink $p/exe 2>/dev/null) || continue
	f=${e% (deleted)}
	case $f in /usr/local/bin/taunix-*|/usr/local/sbin/taunix-*) ;; *) continue ;; esac
	cmp -s $p/exe "$f" && continue
	case $f in
	*/sbin/*) echo "  ${f##*/}: reboot the device to run the new one" ;;
	*) echo "  ${f##*/}"; kill ${p#/proc/} ;;
	esac
done
