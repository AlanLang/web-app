
use axum::{Router, routing::get_service};
use std::net::SocketAddr;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::cors::{CorsLayer, Any};


#[tokio::main]
async fn main() -> anyhow::Result<()> {
  // 设置日志级别
  if std::env::var("RUST_LOG").is_err() {
    unsafe {
      std::env::set_var("RUST_LOG", "info");
    }
  }
  env_logger::init();


  let api_router = Router::new();

  // 主应用路由 - 使用 Axum 推荐的 SPA 模式
  let app = Router::new()
    .nest("/api", api_router)
    .fallback_service(
      get_service(
        ServeDir::new("./web")
          .fallback(ServeFile::new("./web/index.html"))
      )
      .handle_error(|_| async {
        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
      })
    )
    .layer(
      CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any),
    );


  // 使用配置文件中的服务器设置
  let host = "0.0.0.0";
  let port = 3330;
  let addr = format!("{}:{}", host, port)
    .parse::<SocketAddr>()
    .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], port)));
  let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
  log::info!("Listening on {}", addr);
  axum::serve(listener, app).await.unwrap();
  
  Ok(())
}
