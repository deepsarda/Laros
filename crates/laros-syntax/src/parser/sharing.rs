//! Where an `export` may stand (Language specification → Modules → What a module shares, rule 2):
//! in server, client and worker files alone.

use laros_base::FilePath;

/// The endings of the files whose declarations may have an `export`.
const ENDINGS: [&str; 3] = [".server.lr", ".client.lr", ".worker.lr"];

/// Whether a declaration of `file` may have an `export`, which the file's name alone tells. One in
/// another letter case counts as what it was meant to be.
#[must_use]
pub fn file_takes_export(file: &FilePath) -> bool {
    let name = file.file_name().to_ascii_lowercase();
    ENDINGS
        .iter()
        .any(|ending| name.len() > ending.len() && name.ends_with(ending))
}
