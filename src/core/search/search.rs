#![allow(dead_code)]
// Probablemente tenga que usar todos campos opcionales o cuanto mucho un builder.
// Puede que quede algo falopa

use diesel::sql_types::SingleValue;
use leptos_router::params::ParamsMap;

#[diesel::declare_sql_function]
extern "SQL" {
    /// Postgres `unaccent(text)`, from the `unaccent` extension.
    fn unaccent<T: SingleValue>(x: T) -> T;
}
// core/search/search.rs
pub fn escape_like(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}
pub fn starts_with(s: &str) -> String {
    format!("{}%", escape_like(s))
}
pub fn contains(s: &str) -> String {
    format!("%{}%", escape_like(s))
}
