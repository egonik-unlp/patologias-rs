use std::{fmt::Display, str::FromStr};

use chrono::{NaiveDate, NaiveDateTime};
use leptos_router::params::ParamsMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FullStudyDto {
    pub parent: StudyDto,
    pub child: StudyDetailDto,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NewFullStudyDto {
    pub parent: NewStudyDto,
    pub child: StudyDetailDto,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StudyDto {
    pub id: i32,
    pub protocolo: String,
    pub fecha: NaiveDateTime,
    pub paciente: String,
    pub doctor_id: i32,
    pub material_id: i32,
    pub tipo: StudyTypeDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewStudyDto {
    pub protocolo: String,
    #[serde(deserialize_with = "de_fecha")]
    pub fecha: NaiveDateTime,
    pub paciente: String,
    pub doctor_id: i32,
    pub material_id: i32,
    pub tipo: StudyTypeDto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StudyDetailDto {
    Histopatologia(HistopatologiaDto),
    Citologia(CitologiaDto),
}

#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq)]
pub enum StudyTypeDto {
    Histopatologia,
    #[default]
    Citologia,
}

impl Display for StudyTypeDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            StudyTypeDto::Histopatologia => "Histopatologia",
            StudyTypeDto::Citologia => "Citologia",
        };
        write!(f, "{}", s)
    }
}
fn de_fecha<'de, D: serde::Deserializer<'de>>(d: D) -> Result<NaiveDateTime, D::Error> {
    let s = String::deserialize(d)?;
    NaiveDateTime::parse_from_str(&s, "%Y-%m-%dT%H:%M") // what datetime-local sends
        .or_else(|_| s.parse()) // full format, so JSON etc. still work
        .inspect_err(|error| leptos::logging::log!("Parsing error: {}", error))
        .inspect_err(|error| println!("Parsing error: {}", error))
        .map_err(serde::de::Error::custom)
}
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct CitologiaDto {
    pub microflora: String,
    pub celulas_pavimentosas: String,
    pub celulas_metaplasicas: String,
    pub leucocitos: String,
    pub hematies: String,
    pub celulas_endocervicales: String,
    pub compatible_con: String,
    pub sugerencia: String,
    pub diag_citologias: String,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NewCitologiaDto {
    pub microflora: Option<String>,
    pub celulas_pavimentosas: Option<String>,
    pub celulas_metaplasicas: Option<String>,
    pub leucocitos: Option<String>,
    pub hematies: Option<String>,
    pub celulas_endocervicales: Option<String>,
    pub compatible_con: Option<String>,
    pub sugerencia: Option<String>,
    pub diag_citologias: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct HistopatologiaDto {
    pub descripcion_macroscopica: String,
    pub diagnostico_histopatologico: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NewHistopatologiaDto {
    pub descripcion_macroscopica: Option<String>,
    pub diagnostico_histopatologico: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CitoFields {
    Microflora,
    CelulasPavimentosas,
    CelulasMetaplasicas,
    Leucocitos,
    Hematies,
    CelulasEndocervicales,
    CompatibleCon,
    Sugerencia,
    DiagCitologias,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HistoFields {
    DescripcionMacroscopica,
    DiagnosticoHistopatologico,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum ReportFieldsDto {
    Citologia(CitoFields),
    Histopatologia(HistoFields),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseReportTypeError;

impl FromStr for StudyTypeDto {
    type Err = ParseReportTypeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        match s {
            "Histopatologia" | "histopatologia" => Ok(StudyTypeDto::Histopatologia),
            "Citologia" | "citologia" => Ok(StudyTypeDto::Citologia),
            _ => Err(ParseReportTypeError),
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PaginatedResponseDto {
    pub reports: Vec<StudyDto>,
    pub offset: i64,
    /// Page size used by the server, so the client can count pages.
    pub limit: i64,
    pub total: i64,
}

impl PaginatedResponseDto {
    pub fn new(
        reports: impl IntoIterator<Item = impl Into<StudyDto>>,
        offset: i64,
        limit: i64,
        total: i64,
    ) -> Self {
        let reports = reports.into_iter().map(Into::into).collect();
        PaginatedResponseDto {
            reports,
            offset,
            limit,
            total,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchParams {
    pub q: Option<String>,
    pub protocolo: Option<String>,
    pub paciente: Option<String>,
    pub desde: Option<NaiveDate>,
    pub hasta: Option<NaiveDate>,
    pub tipo: Option<StudyTypeDto>,
    pub doctor: Option<i32>,
    pub material: Option<i32>,
    pub texto: Option<String>,
}

impl SearchParams {
    pub fn from_query(map: &ParamsMap) -> Self {
        let get_str = |k: &str| map.get(k).filter(|s| !s.trim().is_empty());
        let get_date =
            |st: Option<String>| st.and_then(|st| NaiveDate::parse_from_str(&st, "%Y-%m-%d").ok());

        let q = get_str("q");
        let protocolo = get_str("protocolo");
        let paciente = get_str("paciente");
        let desde = get_date(get_str("desde"));
        let hasta = get_date(get_str("hasta"));
        let tipo = get_str("tipo").and_then(|s| FromStr::from_str(s.as_str()).ok());
        let doctor = get_str("doctor").and_then(|x| x.parse::<i32>().ok());
        let material = get_str("material").and_then(|x| x.parse::<i32>().ok());
        let texto = get_str("texto");
        SearchParams {
            q,
            protocolo,
            paciente,
            desde,
            hasta,
            tipo,
            doctor,
            material,
            texto,
        }
    }
    /// Only the `Some` fields, URL-encoded (`None` fields are skipped by serde_urlencoded).
    pub fn to_query(&self) -> String {
        serde_urlencoded::to_string(self).unwrap_or_default()
    }
    pub fn is_empty(&self) -> bool {
        self.eq(&Self::default())
    }
}

// Claude generated these
#[cfg(test)]
mod tests {
    use super::*;

    fn params(pairs: &[(&'static str, &str)]) -> ParamsMap {
        let mut map = ParamsMap::new();
        for (k, v) in pairs {
            map.insert(*k, v.to_string());
        }
        map
    }

    #[test]
    fn empty_map_gives_default() {
        assert_eq!(
            SearchParams::from_query(&ParamsMap::new()),
            SearchParams::default()
        );
    }

    #[test]
    fn all_fields_parsed() {
        let map = params(&[
            ("q", "biopsia"),
            ("protocolo", "H-123"),
            ("paciente", "Perez"),
            ("desde", "2026-01-01"),
            ("hasta", "2026-12-31"),
            ("tipo", "Histopatologia"),
            ("doctor", "7"),
            ("material", "42"),
            ("texto", "carcinoma"),
        ]);
        let expected = SearchParams {
            q: Some("biopsia".into()),
            protocolo: Some("H-123".into()),
            paciente: Some("Perez".into()),
            desde: NaiveDate::from_ymd_opt(2026, 1, 1),
            hasta: NaiveDate::from_ymd_opt(2026, 12, 31),
            tipo: Some(StudyTypeDto::Histopatologia),
            doctor: Some(7),
            material: Some(42),
            texto: Some("carcinoma".into()),
        };
        assert_eq!(SearchParams::from_query(&map), expected);
    }

    #[test]
    fn unknown_keys_are_ignored() {
        let map = params(&[("foo", "bar"), ("page", "3")]);
        assert_eq!(SearchParams::from_query(&map), SearchParams::default());
    }

    #[test]
    fn tipo_accepts_lowercase_and_whitespace() {
        let p = SearchParams::from_query(&params(&[("tipo", "citologia")]));
        assert_eq!(p.tipo, Some(StudyTypeDto::Citologia));
        let p = SearchParams::from_query(&params(&[("tipo", "  Histopatologia ")]));
        assert_eq!(p.tipo, Some(StudyTypeDto::Histopatologia));
    }

    #[test]
    fn tipo_invalid_is_none() {
        let p = SearchParams::from_query(&params(&[("tipo", "autopsia")]));
        assert_eq!(p.tipo, None);
        let p = SearchParams::from_query(&params(&[("tipo", "")]));
        assert_eq!(p.tipo, None);
    }

    #[test]
    fn dates_invalid_or_empty_are_none() {
        for bad in [
            "",
            "2026-13-01",
            "2026-02-30",
            "01/02/2026",
            "2026-01-01T10:00",
        ] {
            let p = SearchParams::from_query(&params(&[("desde", bad), ("hasta", bad)]));
            assert_eq!(p.desde, None, "desde={bad:?}");
            assert_eq!(p.hasta, None, "hasta={bad:?}");
        }
    }

    #[test]
    fn ids_invalid_or_empty_are_none() {
        for bad in ["", "abc", "1.5", "99999999999", " 7"] {
            let p = SearchParams::from_query(&params(&[("doctor", bad), ("material", bad)]));
            assert_eq!(p.doctor, None, "doctor={bad:?}");
            assert_eq!(p.material, None, "material={bad:?}");
        }
    }

    #[test]
    fn negative_ids_are_parsed() {
        // i32 accepts negatives; documents current behaviour.
        let p = SearchParams::from_query(&params(&[("doctor", "-1")]));
        assert_eq!(p.doctor, Some(-1));
    }

    #[test]
    fn percent_encoded_values_are_decoded() {
        let p = SearchParams::from_query(&params(&[("paciente", "P%C3%A9rez%20G%C3%B3mez")]));
        assert_eq!(p.paciente.as_deref(), Some("Pérez Gómez"));
    }

    #[test]
    fn repeated_key_uses_last_value() {
        let p = SearchParams::from_query(&params(&[("doctor", "1"), ("doctor", "2")]));
        assert_eq!(p.doctor, Some(2));
    }

    fn round_trip(p: &SearchParams) -> SearchParams {
        let pairs: Vec<(String, String)> = serde_urlencoded::from_str(&p.to_query()).unwrap();
        let map: ParamsMap = pairs.into_iter().collect();
        SearchParams::from_query(&map)
    }

    /// One SearchParams per field, each with only that field set.
    fn one_field_set() -> Vec<SearchParams> {
        let d = SearchParams::default;
        vec![
            SearchParams {
                q: Some("x".into()),
                ..d()
            },
            SearchParams {
                protocolo: Some("x".into()),
                ..d()
            },
            SearchParams {
                paciente: Some("x".into()),
                ..d()
            },
            SearchParams {
                desde: NaiveDate::from_ymd_opt(2026, 1, 1),
                ..d()
            },
            SearchParams {
                hasta: NaiveDate::from_ymd_opt(2026, 1, 1),
                ..d()
            },
            SearchParams {
                tipo: Some(StudyTypeDto::Citologia),
                ..d()
            },
            SearchParams {
                doctor: Some(1),
                ..d()
            },
            SearchParams {
                material: Some(1),
                ..d()
            },
            SearchParams {
                texto: Some("x".into()),
                ..d()
            },
        ]
    }

    #[test]
    fn is_empty_default() {
        assert!(SearchParams::default().is_empty());
    }

    #[test]
    fn is_empty_false_when_any_field_set() {
        for p in one_field_set() {
            assert!(!p.is_empty(), "{p:?}");
        }
    }

    #[test]
    fn is_empty_after_blank_or_invalid_query() {
        let map = params(&[
            ("q", ""),
            ("protocolo", "   "),
            ("paciente", ""),
            ("desde", "no-date"),
            ("hasta", ""),
            ("tipo", "autopsia"),
            ("doctor", "abc"),
            ("material", ""),
            ("texto", " "),
            ("page", "2"),
        ]);
        assert!(SearchParams::from_query(&map).is_empty());
    }

    #[test]
    fn is_empty_matches_to_query() {
        let d = SearchParams::default();
        assert_eq!(d.is_empty(), d.to_query().is_empty());
        for p in one_field_set() {
            assert_eq!(p.is_empty(), p.to_query().is_empty(), "{p:?}");
        }
    }

    #[test]
    fn is_empty_false_for_some_empty_string() {
        // is_empty only checks for None; from_query is what turns "" into None.
        let p = SearchParams {
            q: Some(String::new()),
            ..Default::default()
        };
        assert!(!p.is_empty());
    }

    #[test]
    fn to_query_empty_is_empty_string() {
        assert_eq!(SearchParams::default().to_query(), "");
    }

    #[test]
    fn to_query_skips_none_fields() {
        let p = SearchParams {
            doctor: Some(7),
            ..Default::default()
        };
        assert_eq!(p.to_query(), "doctor=7");
    }

    #[test]
    fn to_query_round_trips() {
        let p = SearchParams {
            q: Some("biopsia".into()),
            protocolo: Some("H-123".into()),
            paciente: Some("Pérez Gómez & hijo".into()),
            desde: NaiveDate::from_ymd_opt(2026, 1, 1),
            hasta: NaiveDate::from_ymd_opt(2026, 12, 31),
            tipo: Some(StudyTypeDto::Histopatologia),
            doctor: Some(7),
            material: Some(42),
            texto: Some("carcinoma 100% = sí?".into()),
        };
        assert_eq!(round_trip(&p), p);
    }

    #[test]
    fn to_query_round_trips_partial() {
        let p = SearchParams {
            paciente: Some("Perez".into()),
            tipo: Some(StudyTypeDto::Citologia),
            ..Default::default()
        };
        assert_eq!(round_trip(&p), p);
    }

    #[test]
    fn empty_strings_are_none() {
        // The comment in from_query says `"" -> None`; text fields should follow it too.
        let map = params(&[
            ("q", ""),
            ("protocolo", ""),
            ("paciente", ""),
            ("texto", ""),
        ]);
        assert_eq!(SearchParams::from_query(&map), SearchParams::default());
    }
}
