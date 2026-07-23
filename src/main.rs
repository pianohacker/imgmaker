use std::{backtrace::BacktraceStatus, collections::HashMap};

use axum::{extract::Query, http::HeaderMap, routing::get, Router};

use chart::Layout;
use reqwest::StatusCode;
use serde::Deserialize;

pub type AHResult<T> = anyhow::Result<T>;

mod chart;
mod ft_var;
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
    layout: Option<Layout>,
    width: Option<usize>,
    height: Option<usize>,
    num_colors: Option<usize>,
    basic_png: Option<bool>,

    #[serde(flatten)]
    extra: HashMap<String, String>,
}

async fn root(options: Query<ChartOptions>) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut headers = HeaderMap::new();
    headers.append("content-type", "image/png".parse().unwrap());

    let chart_result = chart::render_to_png(
        options.layout.unwrap_or_default(),
        options.width.unwrap_or(400),
        options.height.unwrap_or(300),
        options.num_colors.unwrap_or(4),
        options.basic_png.unwrap_or(false),
        &options.extra,
    )
    .await;

    match chart_result {
        Ok(chart_png) => (StatusCode::OK, headers, chart_png),
        Err(e) => {
            let backtrace = e.backtrace();
            eprintln!("Something went wrong: {:#}", e);
            if backtrace.status() == BacktraceStatus::Captured {
                eprintln!("{}", backtrace);
            }

            (
                StatusCode::INTERNAL_SERVER_ERROR,
                HeaderMap::new(),
                format!("Something went wrong: {:?}", e).as_bytes().to_vec(),
            )
        }
    }
}
