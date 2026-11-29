use leptos::prelude::*;

use crate::shared::{
    components::link::Link, enums::component_size::ComponentSize,
};

#[component]
pub fn HighlightedSection() -> impl IntoView {
    view! {
        <div class="landing-page-section-container landing-page-highlighted-section">
            <div id="about" class="anchor"></div>

            <div class="section-text">
                <h1 class="title-size-xl">"À Propos"</h1>

                <div class="section-text-timeline">
                    <div class="timeline-item">
                        <span class="item-date">2020</span>

                        <p>
                            "Tout a commencé lors du 1er confinement. Par ennui, je me suis mis à la "
                            <strong>"programmation"</strong>
                            " (j'avais déjà un pas dans ce domaine grâce à mon père). Cela s'est traduit par la création d'une application PC pour accéder à un jeu en ligne (un serveur privé Habbo). Cette application a fini par se transformer en navigateur web, "
                            <Link size=ComponentSize::MD text="Kepler" href="/projects/kepler/" />
                            " qui a connu de nombreuses mises à jour pendant 1 an. Après mon Bac, j'ai décidé de continuer mes études dans l'informatique."
                        </p>
                    </div>

                    <div class="timeline-item">
                        <span class="item-date">2021-2024</span>

                        <p>
                            "J'ai donc intégré l'"
                            <strong>"IUT Lyon 1"</strong>
                            " en BUT Informatique où j'ai pu me spécialiser davantage dans ce domaine. Au fil de mes années en BUT, j'ai réalisé plusieurs projets perso mais aussi des projets tuteurés (dans le cadre de ma formation) qui m'ont permis d'acquérir de nouvelles compétences. En 2023, une occasion de job d'été en tant qu'indépendant s'est présentée, c'est à ce moment-là que j'ai pu découvrir le freelance (j'étais alors en 2e année)."
                        </p>
                    </div>

                    <div class="timeline-item">
                        <span class="item-date">2024</span>

                        <p>
                            "À la suite de mon BUT, j'ai décidé d'arrêter mes études pour me consacrer à temps plein au métier de freelance. Ce métier me permet une grande "
                            <strong>"flexibilité"</strong>
                            " mais aussi l'occasion de voir toutes sortes de projets différents grâce à mes clients. Par ailleurs, ça me permet de mon côté d'avancer sur des projets perso qui pourront sortir sous le pavillon de mon entreprise. Je continue alors de travailler pour "
                            <strong>"Ubikap"</strong>
                            ", mon entreprise d'alternance de 3e année, cette fois en freelance et en administrant aussi son "
                            <strong>"infrastructure"</strong>
                            "."
                        </p>
                    </div>

                    <div class="timeline-item">
                        <span class="item-date">2026</span>

                        <p>
                            "Chez Ubikap, je deviens "
                            <strong>"Lead Dev"</strong>
                            " (Angular, NodeJS, TypeScript, gRPC), en plus de l'administration de son infrastructure : une double casquette, puisque l'infra me passionne tout autant que le développement. En parallèle, j'approfondis ce domaine avec mon "
                            <Link size=ComponentSize::MD text="HomeLab" href="/projects/homelab/" />
                            " (Kubernetes, Terraform, NixOS)."
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}
