use clap::Parser;

const HELP_PRINT: &str = "usage: sudo -h | -K | -k | -V
usage: pseudo -v [-ABkNnS] [-g group] [-h host] [-p prompt] [-u user]
usage: pseudo -l [-ABkNnS] [-g group] [-h host] [-p prompt] [-U user]
            [-u user] [command [arg ...]]
usage: pseudo [-ABbEHkNnPS] [-C num] [-D directory]
            [-g group] [-h host] [-p prompt] [-R directory] [-T timeout]
            [-u user] [VAR=value] [-i | -s] [command [arg ...]]
usage: pseudo -e [-ABkNnS] [-C num] [-D directory]
            [-g group] [-h host] [-p prompt] [-R directory] [-T timeout]
            [-u user] file ...";

#[derive(Debug, Parser)]
struct CliArgs {
    command: String,
    args: Vec<String>,
}

fn print_help() {
    println!("{}", HELP_PRINT);
}

pub fn run_cli() -> anyhow::Result<()> {
    let args = CliArgs::try_parse();

    match args {
        Ok(args) => crate::runner::run_command(&args.command, &args.args)?,
        Err(_) => print_help(),
    }

    Ok(())
}
