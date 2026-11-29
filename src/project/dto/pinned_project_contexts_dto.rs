use serde::{Deserialize, Serialize};

use crate::project::data::project_context::ProjectContext;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct PinnedProjectContextsDto {
    pub project_contexts: Vec<ProjectContext>,
}

impl PinnedProjectContextsDto {
    pub fn new(project_contexts: Vec<ProjectContext>) -> Self {
        Self { project_contexts }
    }
}
