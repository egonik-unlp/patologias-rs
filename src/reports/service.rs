use crate::core::database::repository::AsyncLayerWithHierarchy;
use crate::reports::dto::{
    FullStudyDto, NewFullStudyDto, PaginatedResponseDto, ReportFieldsDto, SearchParams, StudyDto,
};
use crate::reports::model::Study;
use crate::reports::repository::{StudyDetail, StudyRepository};

#[derive(Debug, Clone)]
pub struct ReportsService {
    repo: StudyRepository,
    /// Reports per page (`PAGE_LENGTH` in .env).
    page_length: i64,
}

// Donde tienen que desaparecer los dtos

impl ReportsService {
    pub fn new(repo: StudyRepository, page_length: i64) -> Self {
        Self {
            repo,
            page_length: page_length.max(1),
        }
    }

    /// Pages start at 1; anything lower is treated as page 1. Saturating so a huge page
    /// number gives an empty page instead of an overflow panic.
    fn offset(&self, page: i64) -> i64 {
        (page.max(1) - 1).saturating_mul(self.page_length)
    }

    pub async fn create_study(
        &self,
        full_study: NewFullStudyDto,
    ) -> anyhow::Result<(Study, StudyDetail)> {
        let (study, detail) = full_study.into_parts();
        self.repo.create(study, detail).await
    }

    pub async fn read_all_studies(&self) -> anyhow::Result<Vec<(Study, StudyDetail)>> {
        self.repo.read_all().await
    }
    pub async fn read_all_shallow(&self) -> anyhow::Result<Vec<StudyDto>> {
        self.repo.get_shallow().await
    }
    pub async fn get_suggestions(&self, field: ReportFieldsDto) -> anyhow::Result<Vec<String>> {
        self.repo.get_suggestions(field, 20).await
    }
    pub async fn get_report_by_id(&self, id: i32) -> anyhow::Result<FullStudyDto> {
        self.repo.read(id).await.map(FullStudyDto::from)
    }
    pub async fn delete_study(&self, id: i32) -> anyhow::Result<()> {
        self.repo.delete(id).await
    }
    pub async fn update_study(
        &self,
        update: NewFullStudyDto,
        id: i32,
    ) -> anyhow::Result<FullStudyDto> {
        let (study, child) = update.into_parts();
        self.repo
            .update(id, study, child)
            .await
            .map(FullStudyDto::from)
    }
    pub async fn read_studies_paginated(&self, page: i64) -> anyhow::Result<PaginatedResponseDto> {
        let offset = self.offset(page);
        self.repo
            .get_shallow_paginated(offset, self.page_length)
            .await
            .map(|(page, total)| PaginatedResponseDto::new(page, offset, self.page_length, total))
    }

    pub async fn search_page(
        &self,
        page: i64,
        query: SearchParams,
    ) -> anyhow::Result<PaginatedResponseDto> {
        let offset = self.offset(page);
        self.repo
            .search_page(offset, self.page_length, query)
            .await
            .map(|(page, total)| PaginatedResponseDto::new(page, offset, self.page_length, total))
    }
}
