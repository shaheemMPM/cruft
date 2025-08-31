use std::fs;
use std::io;
use std::path::Path;

pub fn delete_dir(path: &Path) -> io::Result<()> {
    fs::remove_dir_all(path)
}
