use crate::core::database::schema::materials;
use crate::core::search::search::unaccent;
use crate::core::search::search::{contains, escape_like, starts_with};
use anyhow::Context;
use diesel::pg::Pg;
use diesel::{
    BoolExpressionMethods, ExpressionMethods, PgTextExpressionMethods, QueryDsl, RunQueryDsl,
    TextExpressionMethods,
};
//TODO: This eventually goes.
use crate::reports::dto::SearchParams;
use crate::reports::LIMIT;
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
                    suggestions!(conn, citologias, citologias::celulas_pavimentosas)
                }
                CitoFields::Leucocitos => {
                    suggestions!(conn, citologias, citologias::celulas_pavimentosas)
                }
                CitoFields::Hematies => {
                    suggestions!(conn, citologias, citologias::celulas_pavimentosas)
                }
                CitoFields::CelulasEndocervicales => {
                    suggestions!(conn, citologias, citologias::celulas_endocervicales)
                }
                CitoFields::CompatibleCon => {
                    suggestions!(conn, citologias, citologias::compatible_con)
                }
                CitoFields::Sugerencia => suggestions!(conn, citologias, citologias::sugerencia),
                CitoFields::DiagCitologias => {
                    suggestions!(conn, citologias, citologias::sugerencia)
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
                    histopatologias::descripcion_macroscopica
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
    pub async fn get_shallow_paginated(&self, offset: i64) -> anyhow::Result<(Vec<Study>, i64)> {
        let repo = self.clone();
        interact(&repo.pool, move |conn| {
            let count: Result<i64, _> = studies::table.count().get_result(conn).map_err(Into::into);
            let page: Result<Vec<Study>, _> = studies::table
                .order_by(studies::created_at.desc())
                .offset(offset)
                .limit(LIMIT)
                .load(conn)
                .map_err(Into::into);
            page.and_then(|p| count.map(|c| (p, c)))
        })
        .await
    }

    pub async fn search_page(
        &self,
        offset: i64,
        params: SearchParams,
    ) -> anyhow::Result<(Vec<Study>, i64)> {
        let count_query = build_filter_query(&params).count();
        let values_query = build_filter_query(&params)
            .order_by(studies::created_at.desc())
            .offset(offset)
            .limit(LIMIT);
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

    if let Some(date_from) = &params.desde {
        query = query.filter(studies::created_at.ge(date_from.and_hms_opt(0, 0, 0).unwrap()));
    }

    if let Some(date_to) = &params.hasta {
        query = query.filter(studies::created_at.le(date_to.and_hms_opt(23, 59, 59).unwrap()));
    }
    if let Some(texto) = &params.texto {
        let pattern = contains(texto);
        let cito_ids = citologias::table.select(citologias::id).filter(
            unaccent(citologias::compatible_con)
                .like(pattern.clone())
                .or(citologias::diag_citologias.like(unaccent(pattern.clone()))),
        );
        let histo_ids = histopatologias::table.select(histopatologias::id).filter(
            unaccent(histopatologias::descripcion_macroscopica)
                .like(unaccent(pattern.clone()))
                .or(histopatologias::diagnostico_histopatologico.like(unaccent(pattern.clone()))),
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
        query = query.filter(studies::material_id.eq(doctor.clone()))
    }

    query
}
