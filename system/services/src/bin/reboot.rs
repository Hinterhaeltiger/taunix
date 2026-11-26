//! reboot: root runs /sbin/reboot, the session user asks taunix-hwd.
fn main() {
    taunix_system::power::main(taunix_system::hwd::Request::Reboot)
}
