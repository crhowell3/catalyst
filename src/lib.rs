use tracing_subscriber::EnvFilter;

pub const VERSION_AND_GIT_HASH: &str = match option_env!("VERISON_AND_GIT_HASH") {
    Some(value) => value,
    None => "unknown",
};

pub fn init_logging() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();
}
