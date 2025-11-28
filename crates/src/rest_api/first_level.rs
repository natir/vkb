//! API Interface

/* std use */

/* crate use */

/* project use */
use crate::rest_api;

#[rocket::get("/")]
async fn root() -> (rocket::http::Status, rocket::serde::json::Value) {
    rocket::info!("Get /api/");
    (rocket::http::Status::Ok, rest_api::get_info())
}

#[rocket::get("/info")]
async fn info() -> (rocket::http::Status, rocket::serde::json::Value) {
    rocket::info!("Get /api/info");
    (rocket::http::Status::Ok, rest_api::get_info())
}

#[rocket::get("/service-info")]
async fn service_info() -> (rocket::http::Status, rocket::serde::json::Value) {
    rocket::info!("Get /api/service-info");
    (rocket::http::Status::ImATeapot, serde_json::json!({}))
}

#[rocket::get("/filtering_terms")]
async fn filtering_terms() -> (rocket::http::Status, rocket::serde::json::Value) {
    rocket::info!("Get /api/filtering_terms");
    (rocket::http::Status::ImATeapot, serde_json::json!({}))
}

#[rocket::get("/configuration")]
async fn configuration() -> (rocket::http::Status, rocket::serde::json::Value) {
    rocket::info!("Get /api/configuration");
    (rocket::http::Status::ImATeapot, serde_json::json!({}))
}

#[rocket::get("/entry_types")]
async fn entry_types() -> (rocket::http::Status, rocket::serde::json::Value) {
    rocket::info!("Get /api/entry_types");
    (rocket::http::Status::ImATeapot, serde_json::json!({}))
}

#[rocket::get("/map")]
async fn map() -> (rocket::http::Status, rocket::serde::json::Value) {
    rocket::info!("Get /api/map");
    (rocket::http::Status::ImATeapot, serde_json::json!({}))
}

pub fn routes() -> Vec<rocket::Route> {
    rocket::routes![
        root,
        info,
        service_info,
        filtering_terms,
        configuration,
        entry_types,
        map
    ]
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
