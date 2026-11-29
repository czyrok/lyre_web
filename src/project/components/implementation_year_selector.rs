use leptos::prelude::*;

use crate::{
    core::{data::icon_set::IconSet, types::closure::OnClickCallback},
    project::enums::implementation_year::ImplementationYear,
    shared::{
        components::dropdown_menu::Position,
        enums::component_size::ComponentSize,
        select::{
            components::secondary_select::SecondarySelect,
            types::{
                multi_select::MultiSelectChoices, select_choice::SelectChoice,
                select_choices_behavior::SelectChoicesBehavior,
            },
        },
    },
};

#[component]
pub fn ImplementationYearSelector(
    set_selected_implementation_years: WriteSignal<Vec<ImplementationYear>>,
    scroll_trigger: RwSignal<()>,
    initial_implementation_years: Vec<ImplementationYear>,
) -> impl IntoView {
    let implementation_years = RwSignal::new(vec![]);

    let select_choices = MultiSelectChoices::new(
        [
            SelectChoice::new(
                ImplementationYear::CurrentYear,
                "Cette année".into(),
                None,
            ),
            SelectChoice::new(
                ImplementationYear::LastYear,
                "L'année dernière".into(),
                None,
            ),
            SelectChoice::new(
                ImplementationYear::TwoYearsAgo,
                "Il y a 2 ans".into(),
                None,
            ),
            SelectChoice::new(
                ImplementationYear::MoreThanTwoYears,
                "Il y a plus de 2 ans".into(),
                None,
            ),
        ]
        .into(),
        implementation_years,
    );

    let seeded_select_choices = select_choices.clone();
    Effect::new(move |_| {
        let initial_implementation_years = initial_implementation_years.clone();
        seeded_select_choices.change_all_status(
            true,
            Some(Box::new(move |choice| {
                initial_implementation_years.contains(&choice.key)
            })),
        );
    });

    Effect::new(move |previous_value: Option<Vec<ImplementationYear>>| {
        let implementation_years = implementation_years.get();

        let mut needs_trigger_update = false;

        if let Some(previous_value) = previous_value {
            needs_trigger_update = previous_value != implementation_years;
        }

        if needs_trigger_update {
            set_selected_implementation_years.set(implementation_years.clone());
        }

        implementation_years
    });

    let on_click_callback: Box<dyn OnClickCallback> =
        Box::new(move |_| scroll_trigger.set(()));
    let cloned_select_choices = select_choices.clone();
    let reset_callback: Box<dyn OnClickCallback> = Box::new(move |_| {
        cloned_select_choices.change_all_status(false, None);
    });

    view! {
        <SecondarySelect
            size=ComponentSize::LG
            icon=IconSet::Calendar
            dropdown_menu_position=Position::Bottom
            text="Date Réalisation"
            identifier="year-of-implementation-selector"
            select_choices=select_choices
            shows_active_state_when_least_one_selected=true
            shows_selected_count=true
            on_click_callback
            reset_callback
        />
    }
}
