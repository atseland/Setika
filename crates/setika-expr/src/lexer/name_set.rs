//! Mengden av navn i en [`ParseContext`](super::ParseContext). En kopi er billig også med
//! tusenvis av navn: parseren kopierer konteksten for hver tekst den tolker, og radene i et stort
//! dokument gir ett navn hver.

use std::collections::HashSet;
use std::sync::Arc;

/// Så mange navn ligger i den delen som kopieres, før de legges i en delt bunke.
const RECENT: usize = 32;

/// De fleste navnene ligger i delte bunker, de sist tilkomne for seg. En kopi deler bunkene og
/// kopierer bare de siste. Hver bunke er større enn den neste, så det er få av dem, og hvert navn
/// flyttes få ganger. Et navn står ett sted.
#[derive(Debug, Clone, Default)]
pub(super) struct NameSet {
    sealed: Vec<Arc<HashSet<String>>>,
    recent: HashSet<String>,
}

impl NameSet {
    pub(super) fn contains(&self, name: &str) -> bool {
        self.recent.contains(name) || self.sealed.iter().any(|set| set.contains(name))
    }

    pub(super) fn insert(&mut self, name: String) {
        if self.contains(&name) {
            return;
        }
        self.recent.insert(name);
        if self.recent.len() >= RECENT {
            self.seal();
        }
    }

    /// Legg de sist tilkomne i en bunke, sammen med bunkene som ikke er større.
    fn seal(&mut self) {
        let mut top = std::mem::take(&mut self.recent);
        while let Some(set) = self.sealed.pop_if(|set| set.len() <= top.len()) {
            top.extend(Arc::unwrap_or_clone(set));
        }
        self.sealed.push(Arc::new(top));
    }

    pub(super) fn remove(&mut self, name: &str) {
        if self.recent.remove(name) {
            return;
        }
        if let Some(set) = self.sealed.iter_mut().find(|set| set.contains(name)) {
            Arc::make_mut(set).remove(name);
        }
    }

    /// Alle navnene, uten noen bestemt rekkefølge.
    pub(super) fn iter(&self) -> impl Iterator<Item = &String> {
        self.sealed.iter().flat_map(|set| set.iter()).chain(&self.recent)
    }

    fn len(&self) -> usize {
        self.recent.len() + self.sealed.iter().map(|set| set.len()).sum::<usize>()
    }
}

/// Like når navnene er de samme, uansett hvordan de er delt i bunker.
impl PartialEq for NameSet {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().all(|name| other.contains(name))
    }
}

impl Eq for NameSet {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn behaves_like_a_set_across_sealed_piles_and_copies() {
        let mut set = NameSet::default();
        let mut plain = BTreeSet::new();
        for i in 0..1000 {
            let name = format!("a_{}", i % 700);
            set.insert(name.clone());
            plain.insert(name);
        }
        let copy = set.clone();
        for i in (0..700).step_by(3) {
            let name = format!("a_{i}");
            set.remove(&name);
            plain.remove(&name);
        }
        let mut names: Vec<&String> = set.iter().collect();
        names.sort_unstable();
        assert_eq!(names, plain.iter().collect::<Vec<_>>());
        assert!(!set.contains("a_0") && set.contains("a_1"));
        // Kopien er ikke rørt, og likhet ser bare på navnene.
        assert!(copy.contains("a_0"));
        assert_eq!(copy.iter().count(), 700);
        let mut again = NameSet::default();
        plain.iter().rev().for_each(|name| again.insert(name.clone()));
        assert_eq!(set, again);
        // Få bunker: hver er større enn den neste. En kopi kopierer bare de siste navnene.
        assert!(copy.sealed.len() < 8);
        assert!(copy.recent.len() < RECENT);
        assert!(Arc::ptr_eq(&copy.sealed[0], &copy.clone().sealed[0]));
    }
}
