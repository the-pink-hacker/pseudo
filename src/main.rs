mod cli;
mod runner;

pub fn main() -> anyhow::Result<()> {
    cli::run_cli()
}
