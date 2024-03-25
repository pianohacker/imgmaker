use std::collections::HashMap;

use axum::{
    extract::Query,
    http::{HeaderMap, StatusCode},
    routing::get,
    Json, Router,
};

use serde::Deserialize;

pub type AHResult<T> = anyhow::Result<T>;

mod chart;
mod weather;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(root));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:22464")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Deserialize)]
struct ChartOptions {
    width: Option<usize>,
    height: Option<usize>,
    num_colors: Option<usize>,

    #[serde(flatten)]
    extra: HashMap<String, String>,
}

async fn root(options: Query<ChartOptions>) -> (HeaderMap, Vec<u8>) {
    let mut headers = HeaderMap::new();
    headers.append("content-type", "image/png".parse().unwrap());

    (
        headers,
        chart::render_to_png(
            options.width.unwrap_or(400),
            options.height.unwrap_or(300),
            options.num_colors.unwrap_or(4),
            &options.extra,
        )
        .await
        .unwrap(),
    )
}
