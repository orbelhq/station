use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

/// How many lines a project keeps; older lines are dropped.
const CAPACITY: usize = 1000;

/// One line of a server, made readable: when it came, how serious it is, and what it says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LogLine {
    /// Milliseconds since the Unix epoch.
    pub at: u64,
    pub level: Level,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Info,
    Warn,
    Error,
}

impl LogLine {
    /// A line of the app itself, when it says why a project does not start.
    pub(crate) fn error(message: String) -> Self {
        Self {
            at: now(),
            level: Level::Error,
            message,
        }
    }
}

/// The last lines a server wrote, shared between the threads that read its output and the app.
#[derive(Debug, Clone, Default)]
pub struct Logs {
    lines: Arc<Mutex<VecDeque<LogLine>>>,
}

impl Logs {
    pub fn push(&self, line: LogLine) {
        let mut lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);

        if lines.len() == CAPACITY {
            lines.pop_front();
        }

        lines.push_back(line);
    }

    #[must_use]
    pub fn lines(&self) -> Vec<LogLine> {
        let lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);

        lines.iter().cloned().collect()
    }

    /// Reads `stream` line by line on its own thread until the process closes it.
    pub fn follow(&self, stream: impl Read + Send + 'static) -> JoinHandle<()> {
        let logs = self.clone();

        std::thread::spawn(move || {
            // A line that is not UTF-8 is kept: a server blocks once nobody reads what it writes.
            for line in BufReader::new(stream).split(b'\n').map_while(std::io::Result::ok) {
                logs.push(readable(String::from_utf8_lossy(&line).trim_end_matches('\r')));
            }
        })
    }
}

/// Reads a JSON log line of the server as its level and message; any other line is kept without its colors,
/// with the level that it names.
#[must_use]
pub fn readable(line: &str) -> LogLine {
    let entry = serde_json::from_str::<serde_json::Value>(line).unwrap_or_default();
    let (level, message) = if let (Some(level), Some(message)) = (entry["level"].as_str(), entry["msg"].as_str()) {
        (Level::named(level), message.to_owned())
    } else if let (Some(level), Some(message)) = (entry["level"].as_str(), entry["message"].as_str()) {
        (Level::named(level), with_fields(message, &entry))
    } else {
        let text = without_colors(line);
        (Level::named(&text), text)
    };

    LogLine {
        at: now(),
        level,
        message,
    }
}

/// A message of the Orbel API in Node.js or Kotlin, then its other fields: `request method=GET path=/v1 status=200`.
fn with_fields(message: &str, entry: &serde_json::Value) -> String {
    entry
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(name, _)| !matches!(name.as_str(), "time" | "level" | "message"))
        .fold(message.to_owned(), |text, (name, value)| {
            let value = value.as_str().map_or_else(|| value.to_string(), str::to_owned);

            format!("{text} {name}={value}")
        })
}

/// The time, in milliseconds since the Unix epoch.
#[must_use]
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| u64::try_from(time.as_millis()).unwrap_or(u64::MAX))
}

impl Level {
    /// The level that a level name or a whole line names; a line that names none is information.
    fn named(text: &str) -> Self {
        let text = text.to_lowercase();
        let has = |words: &[&str]| {
            words
                .iter()
                .any(|word| text.split(|c: char| !c.is_alphanumeric()).any(|w| w == *word))
        };

        if has(&["error", "fatal", "panic", "critical"]) {
            Self::Error
        } else if has(&["warn", "warning"]) {
            Self::Warn
        } else {
            Self::Info
        }
    }
}

/// Drops the terminal color codes (`ESC [ ... m`) that containers write when they run with a TTY.
fn without_colors(line: &str) -> String {
    let mut text = String::with_capacity(line.len());
    let mut chars = line.chars();

    while let Some(char) = chars.next() {
        if char == '\u{1b}' {
            chars.by_ref().find(|&code| code == 'm');
        } else {
            text.push(char);
        }
    }

    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> (Level, String) {
        let line = readable(line);

        (line.level, line.message)
    }

    #[test]
    fn it_reads_server_json_lines() {
        let line = r#"{"level":"warn","ts":1797621057.1,"logger":"http","msg":"slow request"}"#;

        assert_eq!(read(line), (Level::Warn, "slow request".to_owned()));

        let line = r#"{"time":"2026-12-25T21:06:55Z","level":"error","message":"request","path":"/v1","status":500}"#;
        assert_eq!(read(line), (Level::Error, "request path=/v1 status=500".to_owned()));
        assert_eq!(read("plain text"), (Level::Info, "plain text".to_owned()));
        assert_eq!(
            read("api-1  | \u{1b}[31mERROR\u{1b}[0m failed"),
            (Level::Error, "api-1  | ERROR failed".to_owned())
        );
        assert!(readable("x").at > 0);
    }

    #[test]
    fn it_follows_a_stream_past_a_line_that_is_not_utf_8() {
        let logs = Logs::default();

        logs.follow(b"caf\xe9\r\nready\n".as_slice()).join().unwrap();

        let messages: Vec<String> = logs.lines().into_iter().map(|line| line.message).collect();
        assert_eq!(messages, ["caf\u{fffd}", "ready"]);
    }

    #[test]
    fn it_keeps_only_the_last_lines() {
        let logs = Logs::default();

        for n in 0..=CAPACITY {
            logs.push(readable(&n.to_string()));
        }

        let lines = logs.lines();
        assert_eq!(lines.len(), CAPACITY);
        assert_eq!(lines.first().map(|line| line.message.as_str()), Some("1"));
    }
}
