//! Console-and-file reporting, as in the Peak and Mask probes.

use crate::Result;
use std::fs::File;
use std::io::Write;

/// Prints to the console and to the report file at once.
pub struct Report(File);

impl Report {
    pub fn create(path: &str) -> Result<Self> {
        Ok(Self(File::create(path)?))
    }

    pub fn line(&mut self, text: impl AsRef<str>) {
        println!("{}", text.as_ref());
        let _ = writeln!(self.0, "{}", text.as_ref());
        let _ = self.0.flush();
    }

    pub fn lines(&mut self, lines: impl IntoIterator<Item = impl AsRef<str>>) {
        for line in lines {
            self.line(line);
        }
    }

    pub fn heading(&mut self, title: &str) {
        self.line("");
        self.line(format!("== {title} =="));
    }
}
