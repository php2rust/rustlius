//! Functions of PHP for files. A failure gives `false` without the warning
//! of PHP. They find the files inside the program too, such as the
//! configuration of a bundle.
//!
//! Upstream: none

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use std::{env, fs, process};

use php2rs_compatibility_tools::embedded_files;
use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value, path, random};

use super::argument;
use crate::{Outcome, Php};

fn file(arguments: &[&Value], index: usize) -> Outcome<PathBuf> {
    argument(arguments, index).text().map(PathBuf::from)
}

/// `file_exists()`.
pub fn file_exists(arguments: &[&Value]) -> Outcome {
    let name = argument(arguments, 0).text()?;
    let is_embedded =
        || embedded_files::is_file(name.as_bytes()) || embedded_files::is_dir(name.as_bytes());
    Ok((Path::new(&name).exists() || is_embedded()).into())
}

/// `is_file()`.
pub fn is_file(arguments: &[&Value]) -> Outcome {
    let name = argument(arguments, 0).text()?;
    Ok((Path::new(&name).is_file() || embedded_files::is_file(name.as_bytes())).into())
}

/// `is_dir()`.
pub fn is_dir(arguments: &[&Value]) -> Outcome {
    let name = argument(arguments, 0).text()?;
    Ok((Path::new(&name).is_dir() || embedded_files::is_dir(name.as_bytes())).into())
}

/// `file_get_contents()` of a file.
pub fn file_get_contents(arguments: &[&Value]) -> Outcome {
    let name = argument(arguments, 0).text()?;
    let bytes = embedded_files::read(name.as_bytes()).or_else(|| fs::read(&name).ok());
    Ok(bytes.map_or_else(|| false.into(), |bytes| PhpString::from(bytes).into()))
}

/// `file_put_contents()` of a text.
pub fn file_put_contents(arguments: &[&Value]) -> Outcome {
    let bytes = super::ops::to_string(argument(arguments, 1))?;
    Ok(match fs::write(file(arguments, 0)?, bytes.as_bytes()) {
        Ok(()) => super::length(bytes.len()),
        Err(_) => false.into(),
    })
}

/// `unlink()`.
pub fn unlink(arguments: &[&Value]) -> Outcome {
    Ok(fs::remove_file(file(arguments, 0)?).is_ok().into())
}

/// `sys_get_temp_dir()`.
#[expect(
    clippy::unnecessary_wraps,
    reason = "each function of this module has the same form"
)]
pub fn sys_get_temp_dir(_: &[&Value]) -> Outcome {
    Ok(env::temp_dir().to_string_lossy().into_owned().into())
}

/// `tempnam()`: a new empty file that only this user can read.
pub fn tempnam(arguments: &[&Value]) -> Outcome {
    let directory = file(arguments, 0)?;
    let prefix = argument(arguments, 1).text()?;
    for _ in 0..100 {
        let number = random::random_int(0, i64::MAX)?;
        let name = directory.join(format!("{prefix}{}{number:x}", process::id()));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        if options.open(&name).is_ok() {
            return Ok(name.to_string_lossy().into_owned().into());
        }
    }
    Ok(false.into())
}

/// `dirname()` of one level.
pub fn dirname(arguments: &[&Value]) -> Outcome {
    let levels = arguments.get(1).map_or(1, |levels| levels.int());
    if levels < 1 {
        let message = "dirname(): Argument #2 ($levels) must be greater than or equal to 1";
        return Err(Thrown::new("ValueError", message, 0));
    }
    let mut path = argument(arguments, 0).text()?;
    for _ in 0..levels {
        let parent = path::dirname_str(&path);
        if parent == path {
            break;
        }
        path = parent;
    }
    Ok(path.into())
}

/// `basename()`, with the end that it removes.
pub fn basename(arguments: &[&Value]) -> Outcome {
    let text = argument(arguments, 0).text()?;
    let name = path::basename_str(&text);
    let end = argument(arguments, 1).text()?;
    let shorter = name.strip_suffix(&end).filter(|rest| !rest.is_empty());
    Ok(shorter.unwrap_or(name).into())
}

/// `filemtime()`.
pub fn filemtime(arguments: &[&Value]) -> Outcome {
    let time = fs::metadata(file(arguments, 0)?).and_then(|data| data.modified());
    let since = time
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok());
    let seconds = since.and_then(|since| i64::try_from(since.as_secs()).ok());
    Ok(seconds.map_or_else(|| false.into(), Value::Int))
}

/// `pathinfo()`: all parts, or the one of the flag.
pub fn pathinfo(arguments: &[&Value]) -> Outcome {
    let text = argument(arguments, 0).text()?;
    let base = path::basename_str(&text).to_owned();
    let extension = base.rsplit_once('.').map(|(_, end)| end.to_owned());
    let name = base.rsplit_once('.').map_or(&*base, |(name, _)| name);
    let directory = path::dirname_str(&text);
    Ok(match argument(arguments, 1) {
        Value::Null => {
            let mut parts = PhpArray::new();
            if !directory.is_empty() {
                parts.insert("dirname", directory.into());
            }
            parts.insert("basename", base.as_str().into());
            if let Some(extension) = extension {
                parts.insert("extension", extension.into());
            }
            parts.insert("filename", name.into());
            parts.into()
        }
        flag => match super::ops::to_int(flag) {
            1 => directory.into(),
            2 => base.into(),
            4 => extension.unwrap_or_default().into(),
            _ => name.into(),
        },
    })
}

/// `is_writable()`, which opens a file to know it.
pub fn is_writable(arguments: &[&Value]) -> Outcome {
    let path = file(arguments, 0)?;
    Ok(if path.is_dir() {
        fs::metadata(path).is_ok_and(|data| !data.permissions().readonly())
    } else {
        fs::OpenOptions::new().append(true).open(path).is_ok()
    }
    .into())
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::embedded_files::embed;
    use php2rs_compatibility_tools::value::Value;
    use rstest::rstest;

    /// The functions find a file that is inside the program.
    #[rstest]
    #[case::file("php-class-files/a.xml", [true, true, false])]
    #[case::directory("php-class-files", [true, false, true])]
    #[case::nothing("php-class-files/b.xml", [false, false, false])]
    fn embedded_files_are_files(#[case] path: &str, #[case] expected: [bool; 3]) {
        let file = embed("php-class-files/a.xml", b"<a/>");
        let name: Value = file.replace("php-class-files/a.xml", path).into();
        let found = [super::file_exists, super::is_file, super::is_dir]
            .map(|function| function(&[&name]).unwrap());
        assert_eq!(found, expected.map(Value::from));
    }

    #[test]
    fn an_embedded_file_has_its_text() {
        let name = embed("php-class-files/text.xml", b"<text/>").into();
        let text = super::file_get_contents(&[&name]).unwrap();
        assert_eq!(text, "<text/>".into());
    }
}
