use crate::users::dto::{NewUserDto, UserDto};
use leptos::prelude::*;
//TODO: Que la password no viaje por el cable
#[server]
pub async fn create_user(user: NewUserDto, password: String) -> Result<UserDto, ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    use crate::users::dto::RoleDto;
    use crate::users::guard::require_user;

    // Contexts before the first .await (see get_all_users).
    let ctx = use_context::<AppState>().ok_or_else(|| ServerFnError::new("Getting ctx"))?;
    let logged_user = require_user().await?;
    if !matches!(logged_user.role, RoleDto::Admin) {
        return Err(ServerFnError::new("Solo un admin puede crear usuarios"));
    }
    ctx.users_service
        .create_user(user, password)
        .await
        .map_err(ServerFnError::new)
        .map(UserDto::from)
}
#[server]
pub async fn get_all_users() -> Result<Vec<UserDto>, ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    use crate::users::guard::require_admin;
    // Read contexts before the first .await: if the component that called this during SSR
    // is disposed while we wait, its owner's contexts are cleared and a later lookup panics.
    let ctx = expect_context::<AppState>();
    require_admin().await?;
    ctx.users_service
        .get_all()
        .await
        .map_err(ServerFnError::new)
}
#[server]
pub async fn login_user(user_name: String, password: String) -> Result<UserDto, ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    use axum::http::{header::SET_COOKIE, HeaderValue};
    use axum_extra::extract::cookie::{Cookie, SameSite};
    use leptos::logging::log;
    use leptos_axum::ResponseOptions;

    let ctx = use_context::<AppState>().ok_or_else(|| ServerFnError::new("Getting ctx"))?;
    let response = expect_context::<ResponseOptions>();
    let (user, session) = ctx
        .users_service
        .login_user(user_name, password.as_str())
        .await
        .inspect_err(|err| log!("Login fallido: {err:#}"))
        // Mismo mensaje si el usuario no existe o la contraseña está mal.
        .map_err(|_| ServerFnError::new("Usuario o contraseña incorrectos"))?;

    // La cookie vence cuando vence la sesión en la base.
    let max_age = (session.expires_at - chrono::Utc::now()).num_seconds();
    let cookie = Cookie::build(("session_token", session.token))
        .path("/")
        .http_only(true)
        .secure(ctx.config.cookie_secure)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::seconds(max_age))
        .build();
    response.insert_header(
        SET_COOKIE,
        HeaderValue::from_str(&cookie.encoded().to_string()).map_err(ServerFnError::new)?,
    );
    leptos_axum::redirect("/");
    Ok(user)
}

#[server]
pub async fn logout_user() -> Result<(), ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    use axum::http::{header::SET_COOKIE, HeaderValue};
    use axum_extra::extract::cookie::CookieJar;
    use axum_extra::extract::cookie::{Cookie, SameSite};
    use leptos_axum::extract;
    use leptos_axum::ResponseOptions;
    let ctx =
        use_context::<AppState>().ok_or_else(|| ServerFnError::new("Failed to get AppState"))?;
    let response = expect_context::<ResponseOptions>();
    let jar: CookieJar = extract().await?;
    if let Some(session) = jar.get("session_token") {
        // Clear the cookie even if the session row could not be deleted.
        if let Err(err) = ctx.users_service.logout_user(session.value()).await {
            leptos::logging::log!("Logout: could not delete session: {err:#}");
        }
    }
    let mut cookie = Cookie::build(("session_token", ""))
        .path("/")
        .http_only(true)
        .secure(ctx.config.cookie_secure)
        .same_site(SameSite::Lax)
        .build();
    cookie.make_removal(); // empty value, Max-Age=0, Expires in the past

    let header = HeaderValue::from_str(&cookie.to_string()).map_err(ServerFnError::new)?;
    response.append_header(SET_COOKIE, header);

    // The login form is shown at "/" (there is no /login route).
    leptos_axum::redirect("/");
    Ok(())
}

/// `None` si no hay cookie, la sesión venció o el usuario está inactivo.
#[server]
pub async fn get_current_user() -> Result<Option<UserDto>, ServerFnError> {
    use crate::entrypoint::application_state::AppState;
    use axum_extra::extract::cookie::CookieJar;
    use leptos_axum::extract;

    let ctx =
        use_context::<AppState>().ok_or_else(|| ServerFnError::new("Failed to get AppState"))?;
    let jar: CookieJar = extract().await?;
    let Some(cookie) = jar.get("session_token") else {
        return Ok(None);
    };
    ctx.users_service
        .get_user_from_session(cookie.value())
        .await
        .map_err(ServerFnError::new)
}
