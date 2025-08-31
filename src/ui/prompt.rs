use std::io::{self, Write};

pub fn confirm_deletion() -> io::Result<bool> {
    print!("Delete all of the above node_modules directories? [y/N]: ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let s = input.trim().to_lowercase();
    Ok(s == "y" || s == "yes")
}
