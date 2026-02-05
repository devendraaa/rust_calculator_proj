// web microservice for calculating multiple type of numbers //
use actix_web::{get, web, App, HttpServer, Responder};

#[get("/")]
async fn index() -> impl Responder {
    "Welcome to the calculator microservice!"
}

#[get("/add/{a}/{b}")]
async fn add(path: web::Path<(f64, f64)>) -> impl Responder {
    let (a, b) = path.into_inner();
    web::Json(calc::add(a, b))
}

#[get("/subtract/{a}/{b}")]
async fn subtract(path: web::Path<(f64, f64)>) -> impl Responder {
    let (a, b) = path.into_inner();
    web::Json(calc::subtract(a, b))
}

#[get("/multiply/{a}/{b}")]
async fn multiply(path: web::Path<(f64, f64)>) -> impl Responder {
    let (a, b) = path.into_inner();
    web::Json(calc::multiply(a, b))
}

#[get("/divide/{a}/{b}")]
async fn divide(path: web::Path<(f64, f64)>) -> impl Responder {
    let (a, b) = path.into_inner();
    web::Json(calc::divide(a, b))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(index)
            .service(add)
            .service(subtract)
            .service(multiply)
            .service(divide)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
