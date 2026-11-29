use leptos::prelude::*;

use crate::{
    core::{
        data::fetch_state::FetchState,
        error::server_function_error::ServerFunctionError,
    },
    project::{
        api::project_context_api::get_pinned_project_contexts,
        data::project_context::ProjectContext,
        dto::pinned_project_contexts_dto::PinnedProjectContextsDto,
    },
};

#[derive(Clone, Copy)]
pub struct PinnedProjectContextsResource(
    OnceResource<Result<PinnedProjectContextsDto, ServerFunctionError>>,
);

impl PinnedProjectContextsResource {
    pub async fn get_project_contexts(
        &self,
    ) -> Result<Vec<ProjectContext>, FetchState> {
        self.0
            .await
            .map(|project_contexts_dto| project_contexts_dto.project_contexts)
            .map_err(FetchState::Errored)
    }
}

impl Default for PinnedProjectContextsResource {
    fn default() -> Self {
        let resource = OnceResource::new(get_pinned_project_contexts());

        Self(resource)
    }
}
