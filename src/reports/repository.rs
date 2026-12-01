use crate::core::search::search::unaccent;
use crate::core::search::search::{contains, starts_with};
use anyhow::Context;
use chrono::NaiveTime;
use diesel::pg::Pg;
use diesel::{
    BoolExpressionMethods, ExpressionMethods, PgTextExpressionMethods, QueryDsl, RunQueryDsl,
    TextExpressionMethods,
};
//TODO: This eventually goes.
use crate::reports::dto::SearchParams;
use crate::{
    core::database::{
        connection::{interact, interact_with_connection},
        repository::{rank_suggestions, DatabaseRepository},
        schema::{citologias, histopatologias, studies},
    },
    impl_repository,
    reports::{
        dto::{CitoFields, HistoFields, ReportFieldsDto, StudyDto},
        model::{
            Citologia, Histopatologia, NewCitologia, NewHistopatologia, NewStudy, Study, StudyType,
        },
    },
    suggestions,
};

impl_repository!(
    async, Study, studies, i32, NewStudy,
    children(study_id) {
        Citologia: citologias, NewCitologia;
        Histopatologia: histopatologias, NewHistopatologia;
    },
    kind = tipo: StudyType,
);
impl StudyRepository {
    pub async fn get_suggestions(
        &self,
        field: ReportFieldsDto,
        limit: usize,
    ) -> anyhow::Result<Vec<String>> {
        let raw_suggestions = interact_with_connection(&self.pool, |conn| match field {
            ReportFieldsDto::Citologia(cito_fields) => match cito_fields {
                CitoFields::Microflora => suggestions!(conn, citologias, citologias::microflora),
                CitoFields::CelulasPavimentosas => {
                    suggestions!(conn, citologias, citologias::celulas_pavimentosas)
                }
                CitoFields::CelulasMetaplasicas => {
                    suggestions!(conn, citologias, citologias::celulas_metaplasicas)
                }
                CitoFields::Leucocitos => {
                    suggestions!(conn, citologias, citologias::leucocitos)
                }
                CitoFields::Hematies => {
                    suggestions!(conn, citologias, citologias::hematies)
                }
                CitoFields::CelulasEndocervicales => {
                    suggestions!(conn, citologias, citologias::celulas_endocervicales)
                }
                CitoFields::CompatibleCon => {
                    suggestions!(conn, citologias, citologias::compatible_con)
                }
                CitoFields::Sugerencia => suggestions!(conn, citologias, citologias::sugerencia),
                CitoFields::DiagCitologias => {
                    suggestions!(conn, citologias, citologias::diag_citologias)
                }
            },
            ReportFieldsDto::Histopatologia(histo_fields) => match histo_fields {
                HistoFields::DescripcionMacroscopica => suggestions!(
                    conn,
                    histopatologias,
                    histopatologias::descripcion_macroscopica
                ),
                HistoFields::DiagnosticoHistopatologico => suggestions!(
                    conn,
                    histopatologias,
                    histopatologias::diagnostico_histopatologico
                ),
            },
        })
        .await?;
        Ok(rank_suggestions(
            raw_suggestions
                .into_iter()
                .filter_map(|(v, n)| Some((v?, n))),
            limit,
        ))
    }
    pub async fn get_shallow(&self) -> anyhow::Result<Vec<StudyDto>> {
        let repo = self.clone();
        interact(&self.pool, move |conn| {
            repo._read_all(conn)
                .map(|val| val.into_iter().map(Into::into).collect())
        })
        .await
    }
    pub async fn get_shallow_paginated(
        &self,
        offset: i64,
        limit: i64,
    ) -> anyhow::Result<(Vec<Study>, i64)> {
        let repo = self.clone();
        interact(&repo.pool, move |conn| {
            let count: Result<i64, _> = studies::table.count().get_result(conn).map_err(Into::into);
            let page: Result<Vec<Study>, _> = studies::table
                .order_by(studies::created_at.desc())
                .offset(offset)
                .limit(limit)
                .load(conn)
                .map_err(Into::into);
            page.and_then(|p| count.map(|c| (p, c)))
        })
        .await
    }

    pub async fn search_page(
        &self,
        offset: i64,
        limit: i64,
        params: SearchParams,
    ) -> anyhow::Result<(Vec<Study>, i64)> {
        let count_query = build_filter_query(&params).count();
        let values_query = build_filter_query(&params)
            .order_by(studies::created_at.desc())
            .offset(offset)
            .limit(limit);
        interact(&self.pool, |conn| {
            let count: Result<i64, _> = count_query.get_result(conn);
            let values: Result<Vec<Study>, _> = values_query.get_results(conn);
            count
                .and_then(|c| values.map(|v| (v, c)))
                .context("Searching Database")
        })
        .await
    }
}

fn build_filter_query(params: &SearchParams) -> studies::BoxedQuery<'static, Pg> {
    let mut query = studies::table.into_boxed();
    if let Some(value) = &params.q {
        query = query.filter(
            studies::protocolo
                .like(starts_with(value))
                .or(unaccent(studies::paciente).ilike(unaccent(contains(value)))),
        )
    }
    if let Some(protocolo) = &params.protocolo {
        query = query.filter(studies::protocolo.like(starts_with(protocolo.as_str())));
    }

    if let Some(paciente) = &params.paciente {
        query = query.filter(unaccent(studies::paciente).ilike(unaccent(contains(paciente))))
    }

    // `fecha` is the study date; `created_at` is only when the row was inserted.
    if let Some(date_from) = &params.desde {
        query = query.filter(studies::fecha.ge(date_from.and_time(NaiveTime::MIN)));
    }

    if let Some(date_to) = &params.hasta {
        // Before the start of the next day, so the whole `hasta` day is included.
        if let Some(next_day) = date_to.succ_opt() {
            query = query.filter(studies::fecha.lt(next_day.and_time(NaiveTime::MIN)));
        }
    }
    if let Some(texto) = &params.texto {
        // Children point to their study through `study_id`; their own `id` is unrelated.
        // Case- and accent-insensitive on both sides, like the `paciente` filter.
        let pattern = contains(texto);
        let cito_ids = citologias::table.select(citologias::study_id).filter(
            unaccent(citologias::compatible_con)
                .ilike(unaccent(pattern.clone()))
                .or(unaccent(citologias::diag_citologias).ilike(unaccent(pattern.clone()))),
        );
        let histo_ids = histopatologias::table.select(histopatologias::study_id).filter(
            unaccent(histopatologias::descripcion_macroscopica)
                .ilike(unaccent(pattern.clone()))
                .or(unaccent(histopatologias::diagnostico_histopatologico)
                    .ilike(unaccent(pattern.clone()))),
        );
        query = query.filter(
            studies::id
                .eq_any(cito_ids)
                .or(studies::id.eq_any(histo_ids)),
        )
    }

    if let Some(tipo) = &params.tipo {
        let tipo: StudyType = tipo.clone().into();
        query = query.filter(studies::tipo.eq(tipo))
    }

    if let Some(material) = &params.material {
        query = query.filter(studies::material_id.eq(material.clone()))
    }

    if let Some(doctor) = &params.doctor {
        query = query.filter(studies::doctor_id.eq(doctor.clone()))
    }

    query
}
