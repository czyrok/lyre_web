use leptos::prelude::*;

use super::next_project::NextProject;

#[derive(Clone, Copy)]
pub struct ProjectViewLoop {
    entry_slug: RwSignal<Option<String>>,
}

impl ProjectViewLoop {
    pub fn new() -> Self {
        Self {
            entry_slug: RwSignal::new(None),
        }
    }

    pub fn remember_entry(&self, slug: String) {
        if self.entry_slug.with_untracked(Option::is_none) {
            self.entry_slug.set(Some(slug));
        }
    }

    pub fn reset(&self) {
        self.entry_slug.set(None);
    }

    pub fn next_in_loop(
        &self,
        next: Option<NextProject>,
    ) -> Option<NextProject> {
        next.filter(|next| {
            self.entry_slug.with_untracked(|entry_slug| {
                entry_slug.as_deref() != Some(next.slug.as_str())
            })
        })
    }
}
