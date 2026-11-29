use leptos_router::params::ParamsMap;
use serde::{Deserialize, Serialize};

use crate::project::enums::implementation_year::ImplementationYear;

#[derive(Default, Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct ProjectContextFilterDto {
    pub searched_project_title: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub implementation_years: Vec<ImplementationYear>,
}

impl ProjectContextFilterDto {
    pub fn new(
        searched_project_title: Option<String>,
        mut tags: Vec<String>,
        mut implementation_years: Vec<ImplementationYear>,
    ) -> Self {
        tags.sort();
        implementation_years.sort();

        Self {
            searched_project_title,
            tags,
            implementation_years,
        }
    }

    pub fn from_query_map(query: &ParamsMap) -> Self {
        let searched_project_title =
            query.get("q").filter(|title| !title.is_empty());
        let tags = query.get_all("tag").unwrap_or_default();
        let implementation_years = query
            .get_all("year")
            .unwrap_or_default()
            .iter()
            .filter_map(|value| ImplementationYear::from_query_value(value))
            .collect();

        Self::new(searched_project_title, tags, implementation_years)
    }

    pub fn to_query_string(&self) -> String {
        let mut query = ParamsMap::default();

        if let Some(searched_project_title) = &self.searched_project_title {
            query.insert("q", searched_project_title.clone());
        }

        for tag in &self.tags {
            query.insert("tag", tag.clone());
        }

        for implementation_year in &self.implementation_years {
            query.insert(
                "year",
                implementation_year.as_query_value().to_string(),
            );
        }

        query.to_query_string()
    }
}
