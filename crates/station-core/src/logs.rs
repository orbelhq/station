use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::sync::{Arc, Mutex, PoisonError};

/// How many lines a project keeps; older lines are dropped.
const CAPACITY: usize = 1000;

/// The last lines a server wrote, shared between the threads that read its output and the app.
#[derive(Debug, Clone, Default)]
pub struct Logs {
    lines: Arc<Mutex<VecDeque<String>>>,
}

impl Logs {
    pub fn push(&self, line: String) {
        let mut lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);

        if lines.len() == CAPACITY {
            lines.pop_front();
        }

        lines.push_back(line);
    }

    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let lines = self.lines.lock().unwrap_or_else(PoisonError::into_inner);

        lines.iter().cloned().collect()
    }

    /// Reads `stream` line by line on its own thread until the process closes it.
    pub fn follow(&self, stream: impl Read + Send + 'static) {
        let logs = self.clone();

        std::thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(std::io::Result::ok) {
                logs.push(readable(&line));
            }
        });
    }
}

/// Turns a JSON log line of the server into `LEVEL message`; any other line is kept without its colors.
#[must_use]
pub fn readable(line: &str) -> String {
    let Ok(entry) = serde_json::from_str::<serde_json::Value>(line) else {
        return without_colors(line);
    };

    match (entry["level"].as_str(), entry["msg"].as_str()) {
        (Some(level), Some(message)) => format!("{} {message}", level.to_uppercase()),
        _ => line.to_owned(),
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

    #[test]
    fn it_reads_server_json_lines() {
        let line = r#"{"level":"info","ts":1797621057.1,"logger":"http","msg":"server running"}"#;

        assert_eq!(readable(line), "INFO server running");
        assert_eq!(readable("plain text"), "plain text");
        assert_eq!(
            readable("api-1  | \u{1b}[34mINFO\u{1b}[0m started"),
            "api-1  | INFO started"
        );
    }

    #[test]
    fn it_keeps_only_the_last_lines() {
        let logs = Logs::default();

        for n in 0..=CAPACITY {
            logs.push(n.to_string());
        }

        let lines = logs.lines();
        assert_eq!(lines.len(), CAPACITY);
        assert_eq!(lines.first().map(String::as_str), Some("1"));
    }
}
