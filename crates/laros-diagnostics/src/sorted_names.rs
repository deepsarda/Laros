//! Names kept so that a search for a near one reads few of them.

use laros_base::Name;

use crate::nearest::in_lowercase;

/// Names that many searches for a near one look through, like all of a file's: sorted by their
/// length, and those of one length by their spelling, each once. A name as far from the written
/// one as the search allows is about as long, and names that start alike stand together, so
/// [`NearestName::look_through`](crate::NearestName::look_through) passes over most of them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SortedNames {
    /// Each name after how many letters it has.
    names: Vec<(usize, Name)>,
    /// Each name after its letters in lowercase.
    by_letters: Vec<(String, Name)>,
}

impl SortedNames {
    /// The names of `length` letters, sorted by their spelling.
    pub(crate) fn of_length(&self, length: usize) -> &[(usize, Name)] {
        let from = self.names.partition_point(|&(letters, _)| letters < length);
        let names = &self.names[from..];
        let to = names.partition_point(|&(letters, _)| letters == length);
        &names[..to]
    }

    /// The names whose letters are `lowercase`, whatever their case.
    pub(crate) fn with_letters_of(&self, lowercase: &str) -> &[(String, Name)] {
        let names = &self.by_letters;
        let from = names.partition_point(|(letters, _)| letters.as_str() < lowercase);
        let to = names.partition_point(|(letters, _)| letters.as_str() <= lowercase);
        &names[from..to]
    }
}

impl FromIterator<Name> for SortedNames {
    fn from_iter<I: IntoIterator<Item = Name>>(names: I) -> Self {
        let mut names: Vec<(usize, Name)> = names
            .into_iter()
            .map(|name| (name.as_str().chars().count(), name))
            .collect();
        names.sort_unstable();
        names.dedup();
        let with_letters = |(_, name): &(usize, Name)| {
            let letters = in_lowercase(name.as_str()).collect();
            (letters, name.clone())
        };
        let mut by_letters: Vec<(String, Name)> = names.iter().map(with_letters).collect();
        by_letters.sort_unstable();
        Self { names, by_letters }
    }
}
