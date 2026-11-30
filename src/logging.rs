use chrono::Local;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

const LOG_FILE_NAME: &str = "dont_starve_access_service.log";

/// File logger that rotates the previous run's log into one backup on startup.
pub struct Logger {
    writer: BufWriter<File>,
    path: PathBuf,
}

impl Logger {
    /// Open the log beside the running executable, rotating the previous run.
    pub fn start() -> io::Result<Self> {
        let executable = std::env::current_exe()?;
        let directory = executable
            .parent()
            .ok_or_else(|| io::Error::other("the executable path has no parent directory"))?;
        Self::open(directory.join(LOG_FILE_NAME))
    }

    fn open(path: PathBuf) -> io::Result<Self> {
        let backup = backup_path(&path);
        if path.exists() {
            if backup.exists() {
                fs::remove_file(&backup)?;
            }
            fs::rename(&path, &backup)?;
        }

        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&path)?;

        Ok(Self {
            writer: BufWriter::new(file),
            path,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn info(&mut self, message: &str) -> io::Result<()> {
        self.write_line("INFO", message)
    }

    pub fn warn(&mut self, message: &str) -> io::Result<()> {
        self.write_line("WARN", message)
    }

    pub fn error(&mut self, message: &str) -> io::Result<()> {
        self.write_line("ERROR", message)
    }

    pub fn request(
        &mut self,
        method: &str,
        target: &str,
        status: u16,
        duration_ms: u128,
    ) -> io::Result<()> {
        let path = target.split_once('?').map_or(target, |(path, _)| path);
        let level = match status {
            400..=499 => "WARN",
            0 | 500..=599 => "ERROR",
            _ => "INFO",
        };
        let message = format!(
            "request method={} path={} status={} duration_ms={}",
            log_field(method),
            log_field(path),
            status,
            duration_ms
        );
        self.write_line(level, &message)
    }

    fn write_line(&mut self, level: &str, message: &str) -> io::Result<()> {
        // Local includes the machine's configured timezone and its UTC offset.
        // Keep the timestamp and message on separate lines for easy scanning.
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f %:z");
        writeln!(self.writer, "{timestamp}")?;
        writeln!(self.writer, "[{level}] {message}")?;
        self.writer.flush()
    }
}

fn backup_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(OsString::from)
        .unwrap_or_else(|| OsString::from(LOG_FILE_NAME));
    name.push(".1");
    path.with_file_name(name)
}

fn log_field(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if character.is_control() {
            escaped.push_str(&format!("\\u{{{:x}}}", u32::from(character)));
        } else {
            escaped.push(character);
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::{Logger, backup_path};
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

    fn test_path() -> PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "dont-starve-access-service-logger-{}-{id}.log",
            std::process::id()
        ))
    }

    #[test]
    fn startup_rotates_current_log_and_keeps_only_one_backup() -> io::Result<()> {
        let path = test_path();
        let backup = backup_path(&path);
        let older_backup = backup_path(&backup);
        fs::write(&path, "previous run\n")?;
        fs::write(&backup, "older backup\n")?;

        let mut logger = Logger::open(path.clone())?;
        logger.info("new run")?;
        drop(logger);

        assert_eq!(fs::read_to_string(&backup)?, "previous run\n");
        assert!(fs::read_to_string(&path)?.contains("new run"));
        assert!(!older_backup.exists());

        fs::remove_file(path)?;
        fs::remove_file(backup)?;
        Ok(())
    }

    #[test]
    fn request_log_records_method_path_status_and_duration() -> io::Result<()> {
        let path = test_path();
        let mut logger = Logger::open(path.clone())?;
        logger.request("POST", "/speak?interrupt=true", 200, 12)?;
        drop(logger);

        let contents = fs::read_to_string(&path)?;
        let lines: Vec<&str> = contents.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(chrono::DateTime::parse_from_str(lines[0], "%Y-%m-%d %H:%M:%S%.3f %:z").is_ok());
        assert_eq!(
            lines[1],
            "[INFO] request method=POST path=/speak status=200 duration_ms=12"
        );
        assert!(!contents.contains("interrupt=true"));
        fs::remove_file(path)?;
        Ok(())
    }
}
