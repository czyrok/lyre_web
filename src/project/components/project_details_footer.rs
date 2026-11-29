use leptos::prelude::*;

use crate::{
    project::data::{
        next_project::NextProject, project_view_loop::ProjectViewLoop,
    },
    shared::{
        button::components::secondary_button_as_link::SecondaryButtonAsLink,
        components::footer::Footer, enums::component_size::ComponentSize,
    },
};

#[component]
pub fn ProjectDetailsFooter(
    next_project: Option<NextProject>,
) -> impl IntoView {
    let project_view_loop = expect_context::<ProjectViewLoop>();

    let footer_action_renderer: Box<dyn Fn() -> AnyView> = Box::new(
        move || {
            let next_project = next_project.clone();

            view! {
            {move || match project_view_loop.next_in_loop(next_project.clone()) {
                Some(next) => view! {
                    <SecondaryButtonAsLink
                        size=ComponentSize::MD
                        text="Project Suivant"
                        href=format!("/projects/{}/", next.slug)
                    />
                }
                .into_any(),
                None => view! {
                    <SecondaryButtonAsLink size=ComponentSize::MD text="Accueil" href="/" />
                }
                .into_any(),
            }}
        }
        .into_any()
        },
    );

    view! {
        <Footer middle_action_renderer=footer_action_renderer />
    }
}
