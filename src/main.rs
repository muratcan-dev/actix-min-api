use actix_web::{get, App, HttpResponse, HttpServer, Responder};
use std::env;

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Merhaba Actix!")
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());

    println!("Server http://{}:{} adresinde çalışıyor...", host, port);

    HttpServer::new(|| App::new().service(hello))
        .bind((host, port.parse::<u16>().expect("PORT bir sayı olmalı")))? 
        .run()
        .await
}
