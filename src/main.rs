mod actions;
mod cli;
mod scan;
mod ui;

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let args = cli::Cli::parse();

    // Resolve scan root (don’t fail if canonicalize fails; fall back to given path)
    let root: PathBuf = match args.path.canonicalize() {
        Ok(p) => p,
        Err(_) => args.path.clone(),
    };

    println!("Scanning for node_modules under: {}", root.display());

    let found = scan::node_modules::find(&root)?;
    if found.is_empty() {
        println!("No node_modules directories found.");
        return Ok(());
    }

    // Build a tree from relative paths to the scan root
    let mut tree = ui::tree::Branch::default();

    for abs in &found {
        let rel = abs.strip_prefix(&root).unwrap_or(abs);
        let components = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string());
        tree.insert(components);
    }

    println!();
    ui::tree::print_with_root(&tree, &root.display().to_string());
    println!();

    println!(
        "Found {} node_modules director{}.",
        found.len(),
        if found.len() == 1 { "y" } else { "ies" }
    );

    if !ui::prompt::confirm_deletion()? {
        println!("Aborted.");
        return Ok(());
    }

    println!("Deleting...");
    for path in &found {
        match actions::delete::delete_dir(path) {
            Ok(_) => println!("✔ Deleted: {}", path.display()),
            Err(e) => eprintln!("✖ Failed to delete {}: {}", path.display(), e),
        }
    }

    Ok(())
}
