use leptos::prelude::*;

use crate::{
    project::data::{
        next_project::NextProject, project_view_loop::ProjectViewLoop,
    },
    shared::components::pagination::next_pagination::NextPagination,
};

#[component]
pub fn ProjectDetailsPaginator(
    next_project: Option<NextProject>,
) -> impl IntoView {
    let project_view_loop = expect_context::<ProjectViewLoop>();

    move || {
        project_view_loop.next_in_loop(next_project.clone()).map_or(
            view! { "" }.into_any(),
            |next| {
                view! {
                    <div class="project-details-page-bottom-part">
                        <NextPagination click_text=next.title.clone().expect("`title` should exist") href=format!("/projects/{}/", next.slug) />
                    </div>
                }.into_any()
            }
        )
    }
}
