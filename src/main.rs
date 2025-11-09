use std::ffi::OsStr;
use std::{thread, time};
use sysinfo::{ProcessRefreshKind, RefreshKind, System};

fn main() {
    let mut system = System::new_all();

    loop {
        system.refresh_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything().without_cpu()),
        );

        let mut fellowship_processes = system.processes_by_exact_name(OsStr::new("fellowship-Win64-Shipping.exe"));
        let fellowship_live = fellowship_processes.next().is_some();

        println!("{{ \"Fellowship\": {} }}", fellowship_live);

        thread::sleep(time::Duration::from_secs(2));
    }
}