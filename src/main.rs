//! ttfx — terminal text effects CLI.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match sigmaos_tools_ttfx::cli::run(&args) {
        Ok(out) => print!("{out}"),
        Err(e) => {
            eprintln!("ttfx: {e}");
            eprintln!("{}", sigmaos_tools_ttfx::cli::list_effects());
            std::process::exit(1);
        }
    }
}
