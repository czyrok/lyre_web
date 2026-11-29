use leptos::prelude::*;

use crate::{
    project::data::next_project::NextProject,
    shared::{
        button::components::secondary_button_as_link::SecondaryButtonAsLink,
        components::footer::Footer, enums::component_size::ComponentSize,
    },
};

#[component]
pub fn ProjectDetailsFooter(
    #[prop(into)] next_project: Signal<Option<NextProject>>,
) -> impl IntoView {
    let footer_action_renderer: Box<dyn Fn() -> AnyView> = Box::new(move || {
        view! {
            {move || match next_project.get() {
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
    });

    view! {
        <Footer middle_action_renderer=footer_action_renderer />
    }
}
