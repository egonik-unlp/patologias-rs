use crate::{
    frontend::suggestions::Suggestions,
    reports::dto::{
        FullStudyDto, NewFullStudyDto, PaginatedResponseDto, ReportFieldsDto, SearchParams,
        StudyDto,
    },
};
use leptos::prelude::*;
use std::future::Future;

#[server]
pub async fn read_all() -> Result<Vec<FullStudyDto>, ServerFnError> {
    use crate::entrypoint::application_state::AppState;

    // Contexts before the first .await (see users::server::get_all_users).
    let ctx = use_context::<AppState>().unwrap();
    crate::users::guard::require_user().await?;
    ctx.reports_service
        .read_all_studies()
        .await
        .map_err(ServerFnError::new)
        .map(|v| v.into_iter().map(FullStudyDto::from).collect())
}

#[server]
pub async fn read_report(id: i32) -> Result<FullStudyDto, ServerFnError> {
    use crate::entrypoint::application_state::AppState;

    let ctx = use_context::<AppState>().unwrap();
    crate::users::guard::require_user().await?;
    ctx.reports_service
        .get_report_by_id(id)
        .await
        .map_err(ServerFnError::new)
}
#[server]
pub async fn read_all_surface() -> Result<Vec<StudyDto>, ServerFnError> {
    use crate::entrypoint::application_state::AppState;

    let ctx = use_context::<AppState>().unwrap();
    crate::users::guard::require_user().await?;
    ctx.reports_service
        .read_all_shallow()
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn get_suggestions_for_report(
    field: ReportFieldsDto,
) -> Result<Vec<String>, ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    let ctx = use_context::<AppState>().ok_or_else(|| ServerFnError::new("getting context"))?;
    crate::users::guard::require_user().await?;
    ctx.reports_service
        .get_suggestions(field)
        .await
        .map_err(ServerFnError::new)
}

impl Suggestions for ReportFieldsDto {
    fn get_suggestions(
        &self,
    ) -> impl Future<Output = Result<Vec<String>, ServerFnError>> + Send + use<> {
        get_suggestions_for_report(self.clone())
    }
}

#[server]
pub async fn create_study(study: NewFullStudyDto) -> Result<FullStudyDto, ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    use leptos::logging::log;

    log!("Creando estudio: {:?}", study);
    let context =
        use_context::<AppState>().ok_or_else(|| ServerFnError::new("Failed to get state"))?;
    crate::users::guard::require_user().await?;
    context
        .reports_service
        .create_study(study)
        .await
        .map_err(ServerFnError::new)
        .map(FullStudyDto::from)
}

#[server]
pub async fn delete_study(study_id: i32) -> Result<(), ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    let ctx = use_context::<AppState>().expect("Appstate unavailable");
    crate::users::guard::require_user().await?;
    ctx.reports_service
        .delete_study(study_id)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn update_study(
    study: NewFullStudyDto,
    study_id: i32,
) -> Result<FullStudyDto, ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    let ctx = expect_context::<AppState>();
    crate::users::guard::require_user().await?;
    ctx.reports_service
        .update_study(study, study_id)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn read_report_page(page: i64) -> Result<PaginatedResponseDto, ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    let ctx = expect_context::<AppState>();
    crate::users::guard::require_user().await?;
    ctx.reports_service
        .read_studies_paginated(page)
        .await
        .map_err(ServerFnError::new)
}

// JSON input: the default URL-encoded input drops a SearchParams whose fields are all
// None, and the server then fails with "missing field `params`".
#[server(input = server_fn::codec::Json)]
pub async fn search_page(
    params: SearchParams,
    page: i64,
) -> Result<PaginatedResponseDto, ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    let ctx = expect_context::<AppState>();
    crate::users::guard::require_user().await?;
    ctx.reports_service
        .search_page(page, params)
        .await
        .map_err(ServerFnError::new)
}
