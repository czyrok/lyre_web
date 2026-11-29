use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::project::data::project_view_loop::ProjectViewLoop;

fn is_project_details_path(pathname: &str) -> bool {
    pathname
        .strip_prefix("/projects/")
        .is_some_and(|rest| !rest.trim_matches('/').is_empty())
}

#[component]
pub fn ProjectViewLoopReset() -> impl IntoView {
    let project_view_loop = expect_context::<ProjectViewLoop>();
    let pathname = use_location().pathname;

    Effect::new(move || {
        if !is_project_details_path(&pathname.get()) {
            project_view_loop.reset();
        }
    });
}
