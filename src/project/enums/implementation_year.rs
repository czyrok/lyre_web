use serde::{Deserialize, Serialize};

#[derive(
    Serialize, Deserialize, Hash, PartialEq, Eq, PartialOrd, Ord, Clone, Debug,
)]
pub enum ImplementationYear {
    CurrentYear,
    LastYear,
    TwoYearsAgo,
    MoreThanTwoYears,
}

impl ImplementationYear {
    pub fn as_query_value(&self) -> &'static str {
        match self {
            Self::CurrentYear => "current-year",
            Self::LastYear => "last-year",
            Self::TwoYearsAgo => "two-years-ago",
            Self::MoreThanTwoYears => "more-than-two-years",
        }
    }

    pub fn from_query_value(value: &str) -> Option<Self> {
        match value {
            "current-year" => Some(Self::CurrentYear),
            "last-year" => Some(Self::LastYear),
            "two-years-ago" => Some(Self::TwoYearsAgo),
            "more-than-two-years" => Some(Self::MoreThanTwoYears),
            _ => None,
        }
    }
}
