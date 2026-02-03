use std::process::Command;

use anyhow::Context;

const MAX_ATTEMPTS: usize = 3;

fn print_wrong() {
    println!("Sorry, try again.");
}

fn print_wrong_final() {
    println!("pseudo: {MAX_ATTEMPTS} incorrect password attempts");
}

fn get_username() -> anyhow::Result<String> {
    std::env::var("USER").context("Failed to get user name.")
}

fn get_password_prompt() -> anyhow::Result<String> {
    let username = get_username()?;
    rpassword::prompt_password(format!("[pseudo] password for {}: ", username))
        .context("Failed to get password")
}

fn check_password(_password: &str) -> bool {
    rand::random()
}

fn password_prompt() -> anyhow::Result<bool> {
    for _ in 0..MAX_ATTEMPTS {
        let password = get_password_prompt()?;
        let password_check = check_password(&password);

        if password_check {
            return Ok(true);
        }

        print_wrong();
    }

    print_wrong_final();

    Ok(false)
}

pub fn run_command(command_path: &str, command_args: &[String]) -> anyhow::Result<()> {
    let password_check = password_prompt()?;
    if !password_check {
        return Ok(());
    }

    Command::new(command_path)
        .args(command_args)
        .stdout(std::io::stdout())
        .spawn()
        .with_context(|| format!("Command failed to run: {command_path:#?}"))?
        .wait()
        .with_context(|| format!("Command failed to finish running: {command_path:#?}"))?;

    Ok(())
}
