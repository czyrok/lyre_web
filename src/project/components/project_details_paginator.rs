use leptos::prelude::*;

use crate::{
    project::data::next_project::NextProject,
    shared::components::pagination::next_pagination::NextPagination,
};

#[component]
pub fn ProjectDetailsPaginator(
    #[prop(into)] next_project: Signal<Option<NextProject>>,
) -> impl IntoView {
    move || {
        next_project.get().map_or(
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
