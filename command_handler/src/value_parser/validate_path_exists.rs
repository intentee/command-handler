use std::path::PathBuf;

use anyhow::Result;
use anyhow::anyhow;

pub fn validate_path_exists(path_string: &str) -> Result<PathBuf> {
    let path = PathBuf::from(path_string);

    if !path.exists() {
        return Err(anyhow!("Path does not exist: {path_string}"));
    }

    Ok(path)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::validate_path_exists;

    #[test]
    fn returns_path_when_it_exists() {
        let existing_path = env!("CARGO_MANIFEST_DIR");

        assert_eq!(
            validate_path_exists(existing_path).ok(),
            Some(PathBuf::from(existing_path)),
        );
    }

    #[test]
    fn errors_when_path_missing() {
        let missing_path = concat!(env!("CARGO_MANIFEST_DIR"), "/path_that_does_not_exist");

        assert_eq!(validate_path_exists(missing_path).ok(), None);
    }
}
