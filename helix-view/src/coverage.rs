//! Test coverage of source files, as a test run collected it. The lines of a
//! file are marked in the `coverage` gutter until the file is edited or the
//! coverage is cleared.
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

/// What the tests did with the statements on a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineCoverage {
    /// Every statement ran.
    Covered,
    /// Some ran, or a branch was never taken.
    Partial,
    /// None ran.
    Missed,
}

/// The coverage of one file, by 0-based line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileCoverage {
    lines: Vec<Option<LineCoverage>>,
    /// Statements in the file, and how many of them ran.
    pub statements: usize,
    pub covered: usize,
}

impl FileCoverage {
    pub fn new(statements: usize, covered: usize) -> Self {
        Self {
            lines: Vec::new(),
            statements,
            covered,
        }
    }

    pub fn line(&self, line: usize) -> Option<LineCoverage> {
        self.lines.get(line).copied().flatten()
    }

    /// Marks a line. A line that is marked twice, as covered and as missed,
    /// is partial.
    pub fn mark(&mut self, line: usize, coverage: LineCoverage) {
        if self.lines.len() <= line {
            self.lines.resize(line + 1, None);
        }
        let mark = &mut self.lines[line];
        *mark = match (*mark, coverage) {
            (None, coverage) => Some(coverage),
            (Some(old), new) if old == new => Some(old),
            _ => Some(LineCoverage::Partial),
        };
    }

    /// The 0-based lines with no statement that ran.
    pub fn missed(&self) -> impl Iterator<Item = usize> + '_ {
        self.lines
            .iter()
            .enumerate()
            .filter(|(_, mark)| **mark == Some(LineCoverage::Missed))
            .map(|(line, _)| line)
    }

    pub fn percent(&self) -> f64 {
        percent(self.covered, self.statements)
    }
}

fn percent(covered: usize, statements: usize) -> f64 {
    if statements == 0 {
        100.0
    } else {
        covered as f64 * 100.0 / statements as f64
    }
}

/// The coverage a test run collected.
#[derive(Debug, Clone)]
pub struct Coverage {
    /// When the run started. A file changed since then is not what ran.
    pub started: SystemTime,
    pub files: HashMap<PathBuf, Arc<FileCoverage>>,
}

impl Coverage {
    /// Of a file as it is on disk: none when it has changed since the run.
    pub fn of(&self, path: &Path) -> Option<Arc<FileCoverage>> {
        let file = self.files.get(path)?;
        let modified = std::fs::metadata(path).and_then(|meta| meta.modified());
        match modified {
            Ok(modified) if modified > self.started => None,
            _ => Some(file.clone()),
        }
    }

    pub fn statements(&self) -> usize {
        self.files.values().map(|file| file.statements).sum()
    }

    pub fn covered(&self) -> usize {
        self.files.values().map(|file| file.covered).sum()
    }

    pub fn percent(&self) -> f64 {
        percent(self.covered(), self.statements())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_of_both_kinds_make_a_line_partial() {
        let mut file = FileCoverage::new(3, 2);
        file.mark(2, LineCoverage::Covered);
        file.mark(2, LineCoverage::Covered);
        file.mark(4, LineCoverage::Covered);
        file.mark(4, LineCoverage::Missed);
        file.mark(5, LineCoverage::Missed);
        assert_eq!(file.line(0), None);
        assert_eq!(file.line(2), Some(LineCoverage::Covered));
        assert_eq!(file.line(4), Some(LineCoverage::Partial));
        assert_eq!(file.line(9), None);
        assert_eq!(file.missed().collect::<Vec<_>>(), [5]);
        file.mark(2, LineCoverage::Partial);
        assert_eq!(file.line(2), Some(LineCoverage::Partial));
    }

    #[test]
    fn percent_of_nothing_is_full() {
        assert_eq!(FileCoverage::new(0, 0).percent(), 100.0);
        assert_eq!(FileCoverage::new(4, 3).percent(), 75.0);
    }
}
