use std::{thread, time};
use sysinfo::{ProcessRefreshKind, RefreshKind, System};

fn main() {
    let mut system = System::new_all();

    loop {
        system.refresh_specifics(
            RefreshKind::nothing().with_processes(ProcessRefreshKind::everything().without_cpu()),
        );

        let fellowship_live = system.processes().values().any(|process| {
            process.name() == "fellowship-Win64-Shipping.exe"
        });

        println!("{{ \"Fellowship\": {} }}", fellowship_live);

        thread::sleep(time::Duration::from_secs(2));
    }
}