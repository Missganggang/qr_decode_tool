use anyhow::{anyhow, Context, Result};
use axum::{
    extract::Multipart,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use image::DynamicImage;
use serde::Serialize;
use std::{net::SocketAddr, path::PathBuf};
use tower_http::services::ServeDir;
use tracing::{error, info};

#[derive(Serialize)]
struct DecodeItem {
    text: String,
}

#[derive(Serialize)]
struct DecodeResponse {
    ok: bool,
    count: usize,
    items: Vec<DecodeItem>,
    error: Option<String>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();

    let static_dir = PathBuf::from("static");

    let app = Router::new()
        .route("/api/decode", post(api_decode))
        // 静态站点：/ -> static/index.html
        .nest_service("/", ServeDir::new(static_dir).append_index_html_on_directories(true));

    let addr: SocketAddr = "127.0.0.1:8787".parse().unwrap();
    info!("QR Decode Tool running at http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn api_decode(mut multipart: Multipart) -> Response {
    match decode_from_multipart(&mut multipart).await {
        Ok(items) => Json(DecodeResponse {
            ok: true,
            count: items.len(),
            items,
            error: None,
        })
            .into_response(),
        Err(e) => {
            error!("decode error: {:?}", e);
            (
                StatusCode::BAD_REQUEST,
                Json(DecodeResponse {
                    ok: false,
                    count: 0,
                    items: vec![],
                    error: Some(e.to_string()),
                }),
            )
                .into_response()
        }
    }
}

async fn decode_from_multipart(multipart: &mut Multipart) -> Result<Vec<DecodeItem>> {
    let mut bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart.next_field().await? {
        // 前端用 file 字段名
        if field.name() == Some("file") {
            let data = field.bytes().await?;
            bytes = Some(data.to_vec());
            break;
        }
    }

    let bytes = bytes.ok_or_else(|| anyhow!("未收到图片字段 file（请用图片上传/粘贴）"))?;

    let img = load_image(&bytes)?;
    let items = decode_qr(img)?;

    if items.is_empty() {
        return Err(anyhow!("未识别到二维码（可能太糊/太小/码被遮挡）"));
    }
    Ok(items)
}

fn load_image(bytes: &[u8]) -> Result<DynamicImage> {
    let img = image::load_from_memory(bytes).context("图片解码失败：不支持的图片格式或图片损坏")?;
    Ok(img)
}

fn decode_qr(img: DynamicImage) -> Result<Vec<DecodeItem>> {
    let gray = img.to_luma8();

    let mut prepared = rqrr::PreparedImage::prepare(gray);
    let grids = prepared.detect_grids();

    let mut out = Vec::new();
    for grid in grids {
        if let Ok((_meta, content)) = grid.decode() {
            // content 本身就是 String
            out.push(DecodeItem { text: content });
        }
    }
    Ok(out)
}

