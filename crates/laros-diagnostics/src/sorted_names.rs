//! Names kept so that a search for a near one reads few of them.

use laros_base::Name;

/// Names that many searches for a near one look through, like all of a file's: sorted by their
/// length, and those of one length by their spelling, each once. A name as far from the written
/// one as the search allows is about as long, and names that start alike stand together, so
/// [`NearestName::look_through`](crate::NearestName::look_through) passes over most of them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SortedNames {
    /// Each name after how many letters it has.
    names: Vec<(usize, Name)>,
}

impl SortedNames {
    /// The names of `length` letters, sorted by their spelling.
    pub(crate) fn of_length(&self, length: usize) -> &[(usize, Name)] {
        let from = self.names.partition_point(|&(letters, _)| letters < length);
        let names = &self.names[from..];
        let to = names.partition_point(|&(letters, _)| letters == length);
        &names[..to]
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
        Self { names }
    }
}
