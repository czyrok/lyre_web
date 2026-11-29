use std::fmt::Display;

use crate::{
    core::{
        behaviors::use_case::UseCase,
        error::{
            named::internal_server_error::InternalServerError,
            server_function_error::ServerFunctionError,
        },
    },
    project::{
        data::project::Project,
        dto::pinned_project_contexts_dto::PinnedProjectContextsDto,
        services::project_context_service::ProjectContextService,
    },
};

pub struct GetPinnedProjectContextsUseCase {
    project_context_service: ProjectContextService,
}

impl GetPinnedProjectContextsUseCase {
    pub fn new(project_context_service: ProjectContextService) -> Self {
        Self {
            project_context_service,
        }
    }

    fn to_server_function_error<TError: Display>(
        error: TError,
    ) -> ServerFunctionError {
        let internal_server_error =
            InternalServerError::new_unable_to_get_project_contexts(format!(
                "Unable to get the project contexts: '{error}'",
            ));

        internal_server_error.into()
    }
}

impl UseCase<(), PinnedProjectContextsDto> for GetPinnedProjectContextsUseCase {
    async fn run(
        &mut self,
        _: (),
    ) -> Result<PinnedProjectContextsDto, ServerFunctionError> {
        let project_contexts = self
            .project_context_service
            .get_pinned_project_contexts(Project::PINNED_PROJECT_COUNT as u32)
            .await
            .map_err(
                GetPinnedProjectContextsUseCase::to_server_function_error,
            )?;

        Ok(PinnedProjectContextsDto::new(project_contexts))
    }
}
