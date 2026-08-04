use chrono::Utc;
use colored::Colorize;
use std::io::Write;

pub trait Logger {
    fn trace(&mut self, message: &str) -> std::io::Result<&mut Self>;
    fn error(&mut self, message: &str) -> std::io::Result<&mut Self>;
    fn debug(&mut self, message: &str) -> std::io::Result<&mut Self>;
    fn warning(&mut self, message: &str) -> std::io::Result<&mut Self>;
    fn sublog(&mut self, message: &str) -> std::io::Result<&mut Self>;
    fn lastlog(&mut self, message: &str) -> std::io::Result<&mut Self>;
    fn write_to_file(&mut self, message: &str) -> std::io::Result<()>;
}

pub struct MinimalLogger {
    file: Option<std::fs::File>,
}

impl MinimalLogger {
    pub fn new(file_path: &str) -> std::io::Result<Self> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file_path)?;

        Ok(Self { file: Some(file) })
    }

    pub fn get_time(&self) -> String {
        Utc::now().format("%Y-%m-%d %H:%M:%S%.3f UTC").to_string()
    }

    fn log_line(
        &mut self,
        file_prefix: &str,
        console_prefix: String,
        message: &str,
    ) -> std::io::Result<&mut Self> {
        let time = self.get_time();

        let message_to_file = format!("{file_prefix} | {time} | {message}");

        let message_to_console = format!("{console_prefix} ⌗ {time} » {message}");

        println!("{message_to_console}");
        self.write_to_file(&message_to_file)?;

        Ok(self)
    }
}

impl Default for MinimalLogger {
    fn default() -> Self {
        Self { file: None }
    }
}

impl Logger for MinimalLogger {
    fn trace(&mut self, message: &str) -> std::io::Result<&mut Self> {
        println!("  {}", "[TRACE]".cyan());
        self.log_line("→", "→".bright_black().to_string(), message)
    }

    fn error(&mut self, message: &str) -> std::io::Result<&mut Self> {
        println!("  {}", "[ERROR]".red());
        self.log_line("→", "→".red().to_string(), message)
    }

    fn debug(&mut self, message: &str) -> std::io::Result<&mut Self> {
        println!("  {}", "[DEBUG]".green());
        self.log_line("→", "→".green().to_string(), message)
    }

    fn warning(&mut self, message: &str) -> std::io::Result<&mut Self> {
        println!("  {}", "[WARNING]".magenta());
        self.log_line("→", "→".magenta().to_string(), message)
    }

    fn sublog(&mut self, message: &str) -> std::io::Result<&mut Self> {
        self.log_line("  |", "  |".to_string(), message)
    }

    fn lastlog(&mut self, message: &str) -> std::io::Result<&mut Self> {
        self.log_line("  ⤷", "  ⤷".to_string(), message)?;
        self.write_to_file("")?;
        println!();

        Ok(self)
    }

    fn write_to_file(&mut self, message: &str) -> std::io::Result<()> {
        if let Some(ref mut file) = self.file {
            writeln!(file, "{message}")?;
            file.flush()?;
        }
        Ok(())
    }
}
