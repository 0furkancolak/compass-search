//! Options the user wants in every search, from a file with one option per line.
//!
//! Only a file of the user is read, never one in the searched directory: otherwise a downloaded
//! project could hide its files from a search.

use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::PathBuf;

use crate::small_file;

#[cfg(test)]
mod tests;

const PATH_VARIABLE: &str = "COMPASS_SEARCH_CONFIG";
const RELATIVE_PATH: &str = "compass-search/config";

pub struct Config {
    pub path: PathBuf,
    pub options: Vec<String>,
}

/// Returns `None` if the user has no such file.
pub fn read() -> Result<Option<Config>, Box<dyn Error>> {
    let variable = |name| env::var_os(name).filter(|value| !value.is_empty());
    let named_path = variable(PATH_VARIABLE).map(PathBuf::from);
    let is_named = named_path.is_some();
    let Some(path) = named_path.or_else(|| {
        default_path(variable("XDG_CONFIG_HOME"), variable("HOME").or_else(|| variable("USERPROFILE")))
    }) else {
        return Ok(None);
    };

    let file = match File::open(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && !is_named => return Ok(None),
        file => file.map_err(Into::into),
    };
    let options = file.and_then(small_file::read_text).and_then(|text| parse(&text));
    match options {
        Ok(options) => Ok(Some(Config { path, options })),
        Err(error) => Err(format!("{}: {error}", path.display()).into()),
    }
}

/// `XDG_CONFIG_HOME` counts only if it is absolute, as its specification demands.
fn default_path(config_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let config_home = config_home.map(PathBuf::from).filter(|path| path.is_absolute());
    let directory = config_home.or_else(|| Some(PathBuf::from(home?).join(".config")))?;
    Some(directory.join(RELATIVE_PATH))
}

fn parse(text: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let mut options = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !line.starts_with('-') || line == "--" {
            let number = index + 1;
            return Err(format!("line {number}: expected one option per line, such as --max-depth=3").into());
        }
        options.push(line.to_owned());
    }
    Ok(options)
}
