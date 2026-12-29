use {
    cli_log::*,
    std::process::ExitCode,
};

mod open_micro;
mod sidebar;
fn main() -> ExitCode {
    if let Some(result) = sidebar::dispatch() {
        return match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Cannot toggle broot: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if std::env::args().nth(1).as_deref() == Some("--open-micro") {
        return match open_micro::open() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Cannot open file in micro: {error}");
                ExitCode::FAILURE
            }
        };
    }
    init_cli_log!();
    debug!("env::args(): {:#?}", std::env::args().collect::<Vec<String>>());
    match broot::cli::run() {
        Ok(Some(launchable)) => {
            info!("launching {:#?}", launchable);
            if let Err(e) = launchable.execute(None) {
                warn!("Failed to launch {:?}", launchable);
                warn!("Error: {:?}", e);
                return e.report();
            }
        }
        Ok(None) => {}
        Err(e) => {
            // this usually happens when the passed path isn't of a directory
            warn!("Error: {}", e);
            return e.report();
        }
    };
    log_mem(Level::Info);
    info!("bye");
    ExitCode::SUCCESS
}
