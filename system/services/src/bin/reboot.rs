//! reboot [recovery]: root runs /sbin/reboot (or LINUX_REBOOT_CMD_RESTART2 for recovery), the session user asks taunix-hwd.
fn main() {
    let req = match std::env::args().nth(1).as_deref() {
        Some("recovery" | "--recovery") => taunix_system::hwd::Request::RebootRecovery,
        _ => taunix_system::hwd::Request::Reboot,
    };
    taunix_system::power::main(req)
}
