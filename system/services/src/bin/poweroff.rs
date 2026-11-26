//! poweroff: root runs /sbin/poweroff, the session user asks taunix-hwd.
fn main() {
    taunix_system::power::main(taunix_system::hwd::Request::Poweroff)
}
