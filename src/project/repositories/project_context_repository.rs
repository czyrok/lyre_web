use chrono::Datelike;
use sqlx::{QueryBuilder, Row, Sqlite};

use crate::{
    core::dto::cursor_pagination_dto::CursorPaginationDto,
    project::{
        data::project_context::ProjectContext,
        dto::project_context_filter_dto::ProjectContextFilterDto,
        enums::implementation_year::ImplementationYear,
    },
    system::{
        database::local_database::LocalDatabase,
        state::environment_context::EnvironmentContext,
    },
};

#[derive(Clone, Debug)]
pub struct ProjectContextRepository {
    environment: EnvironmentContext,
}

impl ProjectContextRepository {
    pub fn new(environment: EnvironmentContext) -> Self {
        Self { environment }
    }

    // TODO: make test to check the sql string...
    // y'a des exemples ici https://docs.rs/sqlx/latest/sqlx/struct.QueryBuilder.html
    pub fn apply_filters_on_query(
        query_builder: &'_ mut QueryBuilder<'_, Sqlite>,
        filter: &ProjectContextFilterDto,
    ) {
        if let Some(searched_project_title) =
            filter.searched_project_title.clone()
        {
            let searched_project_title_parts =
                searched_project_title.split(" ");

            query_builder.push(" AND ( true = false ");

            for title_part in searched_project_title_parts {
                let title_part = title_part.to_lowercase();

                if title_part.is_empty() {
                    continue;
                }

                query_builder.push(" OR (LOWER(`projects`.`title`) LIKE ");
                query_builder.push_bind(format!("%{title_part}%"));
                query_builder.push(" ) ");

                query_builder.push(
                    " OR ( (SELECT COUNT(*) FROM `project_tags` INNER JOIN \
                     `project_tags_projects` ON \
                     `project_tags_projects`.`tag_short_name` = \
                     `project_tags`.`short_name` AND \
                     `project_tags_projects`.`project_slug` = \
                     `projects`.`slug` WHERE \
                     LOWER(`project_tags`.`short_name`) LIKE ",
                );
                query_builder.push_bind(format!("%{title_part}%"));
                query_builder.push(" ) > 0 ) ");

                query_builder.push(
                    " OR ( (SELECT COUNT(*) FROM `project_tags` INNER JOIN \
                     `project_tags_projects` ON \
                     `project_tags_projects`.`tag_short_name` = \
                     `project_tags`.`short_name` AND \
                     `project_tags_projects`.`project_slug` = \
                     `projects`.`slug` WHERE \
                     LOWER(`project_tags`.`long_name`) LIKE ",
                );
                query_builder.push_bind(format!("%{title_part}%"));
                query_builder.push(" ) > 0 ) ");
            }

            query_builder.push(" ) ");
        }

        let has_filter_tags = !filter.tags.is_empty();

        if has_filter_tags {
            let mut separated_query_builder = query_builder.separated(", ");

            separated_query_builder.push_unseparated(
                " AND ( ( SELECT COUNT(*) FROM `project_tags_projects` WHERE \
                 `project_tags_projects`.`project_slug` = `projects`.`slug` \
                 AND `project_tags_projects`.`tag_short_name` IN ( ",
            );

            for tag in filter.tags.iter() {
                separated_query_builder.push_bind(tag.clone());
            }

            separated_query_builder.push_unseparated(") ) > 0 ) ");
        }

        let has_filter_implementation_years =
            !filter.implementation_years.is_empty();

        if has_filter_implementation_years {
            let current_date = chrono::Utc::now();
            let current_year = current_date.year();
            let previous_year_1 = current_year - 1;
            let previous_year_2 = current_year - 2;

            let mut separated_query_builder = query_builder.separated(" OR ");

            separated_query_builder.push_unseparated(" AND (");

            for implementation_year in filter.implementation_years.iter() {
                let year_query = match implementation_year {
                    ImplementationYear::CurrentYear => {
                        format!(
                            " (`projects`.`start_date` >= \
                             '{current_year}-01-01' AND \
                             `projects`.`start_date` <= \
                             '{current_year}-12-31')
OR (`projects`.`end_date` >= '{current_year}-01-01' AND `projects`.`end_date` \
                             <= '{current_year}-12-31') OR \
                             (`projects`.`start_date` < \
                             '{current_year}-12-31' AND `projects`.`end_date` \
                             IS NULL) "
                        )
                    }
                    ImplementationYear::LastYear => format!(
                        " (`projects`.`start_date` >= \
                         '{previous_year_1}-01-01' AND \
                         `projects`.`start_date` <= '{previous_year_1}-12-31')
OR (`projects`.`end_date` >= '{previous_year_1}-01-01' AND \
                         `projects`.`end_date` <= '{previous_year_1}-12-31') \
                         OR (`projects`.`start_date` < \
                         '{previous_year_1}-12-31' AND `projects`.`end_date` \
                         IS NULL) "
                    ),
                    ImplementationYear::TwoYearsAgo => format!(
                        " (`projects`.`start_date` >= \
                         '{previous_year_2}-01-01' AND \
                         `projects`.`start_date` <= '{previous_year_2}-12-31')
OR (`projects`.`end_date` >= '{previous_year_2}-01-01' AND \
                         `projects`.`end_date` <= '{previous_year_2}-12-31') \
                         OR (`projects`.`start_date` < \
                         '{previous_year_2}-12-31' AND `projects`.`end_date` \
                         IS NULL) "
                    ),
                    ImplementationYear::MoreThanTwoYears => format!(
                        " `projects`.`start_date` < '{previous_year_2}-01-01' "
                    ),
                };

                separated_query_builder.push(year_query);
            }

            separated_query_builder.push_unseparated(") ");
        }
    }

    pub fn apply_pagination_cursor_after_on_query(
        query_builder: &'_ mut QueryBuilder<'_, Sqlite>,
        pagination: &CursorPaginationDto,
    ) {
        if let Some(cursor_after) = pagination.cursor_after.clone() {
            query_builder.push(
                "
                AND `projects`.`position` >= (
                    SELECT `projects`.`position`
                    FROM `projects`
                    WHERE `projects`.`slug` =
                ",
            );
            query_builder.push_bind(cursor_after);

            query_builder.push(") ");
        }
    }

    pub fn apply_pagination_limit(
        query_builder: &'_ mut QueryBuilder<'_, Sqlite>,
        pagination: &CursorPaginationDto,
    ) {
        query_builder.push("LIMIT ");
        query_builder.push_bind(pagination.limit);
    }

    fn new_project_contexts_query_builder<'query>(
    ) -> QueryBuilder<'query, Sqlite> {
        QueryBuilder::new(
            "
            SELECT    `projects`.`slug`,
                    `projects`.`next_slug`,
                    `projects`.`pinned_position`,
                    (
                    SELECT    `projects_for_next`.`title`
                    FROM      `projects` AS `projects_for_next`
                    WHERE     `projects_for_next`.`slug` = \
             `projects`.`next_slug`
                    ) AS `next_title`,
                    `projects`.`title`,
                    `projects`.`image_url`,
                    `projects`.`start_date`,
                    `projects`.`end_date`,
                    ---- https://www.sqlitetutorial.net/sqlite-json-functions/sqlite-json_group_array-function/
                    ---- https://www.sqlitetutorial.net/sqlite-json-functions/sqlite-json_object-function/
                    ---- We use `GROUP_CONCAT` instead of `JSON_GROUP_ARRAY` to keep the order of tags
                    ---- https://stackoverflow.com/questions/60572309/how-to-order-by-a-json-object-in-mysql
                    CONCAT(
                        '[',
                        GROUP_CONCAT(
                            JSON_OBJECT('short_name', `project_tags`.`short_name`, 'long_name', `project_tags`.`long_name`)
                            order by `project_tags_projects`.`position` ASC
                        ),
                        ']'
                    ) AS `tags`
            FROM      `projects`
            LEFT JOIN `project_tags_projects` ON `project_tags_projects`.`project_slug` = \
             `projects`.`slug`
            LEFT JOIN `project_tags` ON `project_tags`.`short_name` = \
             `project_tags_projects`.`tag_short_name`
             ",
        )
    }

    /**
     * It uses a cursor-based pagination
     */
    pub async fn get_project_contexts(
        &self,
        pagination: &CursorPaginationDto,
        filter: &ProjectContextFilterDto,
    ) -> Result<Vec<ProjectContext>, sqlx::Error> {
        let mut local_database =
            LocalDatabase::new(&self.environment.local_database_uri).await?;

        let mut query_builder =
            ProjectContextRepository::new_project_contexts_query_builder();

        query_builder.push(" WHERE true = true ");
        ProjectContextRepository::apply_filters_on_query(
            &mut query_builder,
            filter,
        );
        ProjectContextRepository::apply_pagination_cursor_after_on_query(
            &mut query_builder,
            pagination,
        );

        query_builder.push(
            "
            GROUP BY  `projects`.`slug`
            ORDER BY  `projects`.`position` ASC
            ",
        );
        ProjectContextRepository::apply_pagination_limit(
            &mut query_builder,
            pagination,
        );

        let query = query_builder.build_query_as();

        let project_contexts =
            query.fetch_all(&mut local_database.connection).await?;

        Ok(project_contexts)
    }

    pub async fn get_pinned_project_contexts(
        &self,
        limit: u32,
    ) -> Result<Vec<ProjectContext>, sqlx::Error> {
        let mut local_database =
            LocalDatabase::new(&self.environment.local_database_uri).await?;

        let mut query_builder =
            ProjectContextRepository::new_project_contexts_query_builder();

        query_builder.push(
            "
            WHERE     `projects`.`pinned_position` IS NOT NULL
            GROUP BY  `projects`.`slug`
            ORDER BY  `projects`.`pinned_position` ASC
            LIMIT ",
        );
        query_builder.push_bind(limit);

        let query = query_builder.build_query_as();

        let project_contexts =
            query.fetch_all(&mut local_database.connection).await?;

        Ok(project_contexts)
    }

    pub async fn get_project_context_total_count(
        &self,
        filter: &ProjectContextFilterDto,
    ) -> Result<u32, sqlx::Error> {
        let mut local_database =
            LocalDatabase::new(&self.environment.local_database_uri).await?;

        let mut query_builder: QueryBuilder<'_, Sqlite> = QueryBuilder::new(
            "
            SELECT    COUNT(DISTINCT `projects`.`slug`) AS count
            FROM      `projects`
            ",
        );

        query_builder.push(" WHERE true = true ");
        ProjectContextRepository::apply_filters_on_query(
            &mut query_builder,
            filter,
        );

        let query = query_builder.build();

        let row = query.fetch_optional(&mut local_database.connection).await?;

        let count: u32 = match row {
            Some(row) => row.try_get("count")?,
            None => 0,
        };

        Ok(count)
    }
}
