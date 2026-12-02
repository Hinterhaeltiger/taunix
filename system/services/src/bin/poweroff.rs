//! poweroff: root runs /sbin/poweroff, the session user asks taunus-hwd.
fn main() {
    taunus_system::power::main(taunus_system::hwd::Request::Poweroff)
}
