use std::path::PathBuf;

use anyhow::Result;
use anyhow::anyhow;

use crate::value_parser::validate_path_exists::validate_path_exists;

pub fn validate_is_file(path_string: &str) -> Result<PathBuf> {
    let path = validate_path_exists(path_string)?;

    if !path.is_file() {
        return Err(anyhow!("Path is not a file: {path_string}"));
    }

    Ok(path)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::validate_is_file;

    #[test]
    fn returns_path_for_existing_file() {
        let file_path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");

        assert_eq!(
            validate_is_file(file_path).ok(),
            Some(PathBuf::from(file_path)),
        );
    }

    #[test]
    fn errors_when_path_is_directory() {
        assert_eq!(validate_is_file(env!("CARGO_MANIFEST_DIR")).ok(), None);
    }

    #[test]
    fn errors_when_path_missing() {
        let missing_path = concat!(env!("CARGO_MANIFEST_DIR"), "/path_that_does_not_exist");

        assert_eq!(validate_is_file(missing_path).ok(), None);
    }
}
