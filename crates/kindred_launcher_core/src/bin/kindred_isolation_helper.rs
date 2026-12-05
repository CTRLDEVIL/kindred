#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    kindred_launcher_core::proton::run_isolation_helper(&args)
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("network isolation needs Linux");
    std::process::exit(1);
}
