use tracing::info;

fn main() -> anyhow::Result<()> {
    {{project-name}}::init_logging();

    info!("Hello, world!");

    Ok(())
}
