use leptos::prelude::*;

use crate::{
    core::data::icon_set::IconSet,
    landing_page::resources::pinned_project_contexts_resource::PinnedProjectContextsResource,
    project::components::{
        project_card::ProjectCard, project_card_skeleton::ProjectCardSkeleton,
    },
    shared::{
        button::{
            components::primary_button_as_link::PrimaryButtonAsLink,
            types::icon_side::IconSide,
        },
        components::errors_display::ErrorsDisplay,
        enums::component_size::ComponentSize,
    },
};

#[component]
pub fn ProjectSection() -> impl IntoView {
    let resource = PinnedProjectContextsResource::default();

    view! {
        <div class="landing-page-section-container landing-page-project-section">
            <div id="projects" class="anchor"></div>

            <div class="section-text">
                <h1 class="title-size-xl">"Mes projets"</h1>

                <p>"Depuis mes débuts dans la programmation, j'ai réalisé de nombreux projets, que ce soit dans le cadre de mes études, de mon travail ou à titre personnel. Cette sélection reflète ce qui m'anime aujourd'hui : la conception d'architecture chez Ubikap, l'infrastructure avec mon homelab et l'open source. Le reste de mon parcours, du lycée à l'IUT, t'attend dans l'explorateur."</p>
            </div>

            <div class="section-projects">
                <Suspense fallback=move || view! {
                    <ProjectCardSkeleton />
                    <ProjectCardSkeleton />
                    <ProjectCardSkeleton />
                }>
                    <ErrorBoundary fallback=|errors| {
                        view! {
                            <ErrorsDisplay errors />
                        }
                    }>
                        {move || Suspend::new(async move {
                            resource.get_project_contexts().await.map(|project_contexts| {
                                view! {
                                    <For each=move || project_contexts.clone() key=|project_context| project_context.slug.clone().expect("`slug` should exist") let:project_context>
                                        <ProjectCard project_context=project_context />
                                    </For>
                                }
                            })
                        })}
                    </ErrorBoundary>
                </Suspense>
            </div>

            <div class="section-actions">
                <PrimaryButtonAsLink size=ComponentSize::LG text="Explorer" href="/projects" icon=IconSet::Compass icon_side=IconSide::Left/>
            </div>
        </div>
    }
}
