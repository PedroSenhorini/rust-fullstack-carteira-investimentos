use askama::Template;
use axum::{
    Form, Router,
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use axum_extra::extract::{CookieJar, cookie::Cookie};
use serde::Deserialize;

use crate::{
    app::AppState,
    auth::user::{UnauthenticatedUser, User},
    error::AppError,
    models::Asset,
    repository::Repository,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/login", get(login_page).post(login))
        .route("/dashboard", get(dashboard))
        .route("/holdings", axum::routing::post(upsert_holding))
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage;

async fn login_page() -> Result<Html<String>, AppError> {
    let html = LoginPage.render()?;
    Ok(Html(html))
}

#[derive(Deserialize)]
struct LoginForm {
    username: String,
    password: String,
}

async fn login(
    repository: Repository,
    jar: CookieJar,
    Form(request): Form<LoginForm>,
) -> Result<impl IntoResponse, AppError> {
    let unauth_user = UnauthenticatedUser::new(request.username, request.password);
    let user = match unauth_user.authenticate(&repository).await {
        Ok(user) => user,
        Err(AppError::UserDoesNotExist) => unauth_user.register(&repository).await?,
        Err(other_err) => return Err(other_err),
    };

    let token = user.auth_token()?;
    let cookie = Cookie::build(("token", token)).http_only(true);

    Ok((jar.add(cookie), Redirect::to("/")))
}

async fn index(maybe_user: Option<User>) -> Result<Response, AppError> {
    match maybe_user {
        Some(_) => Ok(Redirect::to("/dashboard").into_response()),
        None => Ok(Redirect::to("/login").into_response()),
    }
}

/// Representação já formatada de uma posição, pronta para o template
/// (evita fazer formatação de números dentro do HTML).
struct HoldingView {
    name: String,
    quantity: String,
    unit_value: String,
    total_value: String,
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardPage {
    username: String,
    holdings: Vec<HoldingView>,
    total_value: String,
    assets: Vec<Asset>,
}

async fn dashboard(user: User, repository: Repository) -> Result<Html<String>, AppError> {
    let holdings = repository.list_holdings(user.id()).await?;
    let assets = repository.list_assets().await?;

    let total: f64 = holdings.iter().map(|holding| holding.total_value()).sum();

    let holdings = holdings
        .into_iter()
        .map(|holding| HoldingView {
            name: holding.name.clone(),
            quantity: format!("{:.4}", holding.quantity),
            unit_value: format!("{:.2}", holding.unit_value),
            total_value: format!("{:.2}", holding.total_value()),
        })
        .collect();

    let page = DashboardPage {
        username: user.username().clone(),
        holdings,
        total_value: format!("{:.2}", total),
        assets,
    };

    Ok(Html(page.render()?))
}

#[derive(Deserialize)]
struct UpsertHoldingForm {
    asset_id: i64,
    quantity: f64,
}

async fn upsert_holding(
    user: User,
    repository: Repository,
    Form(form): Form<UpsertHoldingForm>,
) -> Result<impl IntoResponse, AppError> {
    repository
        .upsert_holding(user.id(), form.asset_id, form.quantity)
        .await?;

    Ok(Redirect::to("/dashboard"))
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;

    #[sqlx::test(fixtures("bitcoin_asset", "test_user", "bitcoin_holding"))]
    async fn test_list_holdings_computes_totals(db: PgPool) {
        let repository: Repository = db.into();

        let holdings = repository.list_holdings(1).await.expect("success");

        assert_eq!(holdings.len(), 1);
        assert_eq!(holdings[0].name, "Bitcoin");
        assert_eq!(holdings[0].quantity, 2.5);
        // unit_value (10.0) * quantity (2.5) = 25.0
        assert_eq!(holdings[0].total_value(), 25.0);
    }

    #[sqlx::test(fixtures("bitcoin_asset", "test_user"))]
    async fn test_upsert_holding_creates_and_updates(db: PgPool) {
        let repository: Repository = db.into();

        // Ainda não existe nenhuma posição para esse usuário.
        assert!(repository.list_holdings(1).await.expect("success").is_empty());

        // Primeira compra: cria a posição.
        repository
            .upsert_holding(1, 1, 1.0)
            .await
            .expect("insert succeeds");

        let holdings = repository.list_holdings(1).await.expect("success");
        assert_eq!(holdings[0].quantity, 1.0);

        // Segunda operação sobre o mesmo ativo: atualiza em vez de duplicar.
        repository
            .upsert_holding(1, 1, 3.0)
            .await
            .expect("update succeeds");

        let holdings = repository.list_holdings(1).await.expect("success");
        assert_eq!(holdings.len(), 1);
        assert_eq!(holdings[0].quantity, 3.0);
    }
}
