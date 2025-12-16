use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;


pub struct DataFile {
    pub lines: Vec<String>,
}

pub struct DataLine {
    pub line: String,
}


impl DataFile {
    pub fn from_file<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        let file = File::open(path)?;
        let reader = io::BufReader::new(file);

        let mut lines: Vec<String> = Vec::new();

        for line_result in reader.lines() {
            let line = line_result?;
            lines.push(line)
        }

        Ok(Self { lines })
    }

    pub fn iter_lines(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().map(|line| line.as_str()).filter(|line| !line.is_empty())
    }

    pub fn iter_datalines(&self) -> impl Iterator<Item = DataLine> + '_ {
        self.lines
        .iter()
        .filter(|line| !line.is_empty())
        .map(|line| DataLine{line: line.clone()})
    }
}

