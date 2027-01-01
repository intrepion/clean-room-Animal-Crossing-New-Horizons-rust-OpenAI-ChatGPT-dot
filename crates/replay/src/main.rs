fn main() {
    std::process::exit(driftwillow_replay::run_io(
        &mut std::io::stdin().lock(),
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    ));
}
