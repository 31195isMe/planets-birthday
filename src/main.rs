use askama::Template;
use axum::{
    extract::Path,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use std::env;
use tokio::net::TcpListener;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    title: String,
    name: String,
}

struct HtmlTemplate<T>(T);

impl<T: Template> IntoResponse for HtmlTemplate<T> {
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(html) => Html(html).into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template: {err}"),
            )
                .into_response(),
        }
    }
}

async fn greet(Path(name): Path<String>) -> impl IntoResponse {
    HtmlTemplate(IndexTemplate {
        title: "Axum Website".to_string(),
        name,
    })
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/{name}", get(greet));

    // Read the PORT environment variable provided by Render (default to 3000 locally)
    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("Listening on {}", addr);
    
    axum::serve(listener, app).await.unwrap();
}
