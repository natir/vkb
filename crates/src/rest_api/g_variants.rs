//! API Interface

/* std use */

/* crate use */

/* project use */

#[derive(std::fmt::Debug, serde::Deserialize, serde::Serialize, rocket::form::FromForm)]
#[serde(crate = "rocket::serde")]
struct Full {
    #[field(name = "meta")]
    meta: Meta,
    #[field(name = "query")]
    query: Query,
}

#[allow(non_snake_case)] // allow non snake case field to match parameter
#[derive(std::fmt::Debug, serde::Deserialize, serde::Serialize, rocket::form::FromForm)]
#[serde(crate = "rocket::serde")]
struct Meta {
    #[field(name = "apiVersion")]
    api_version: String,
}

#[derive(std::fmt::Debug, serde::Deserialize, serde::Serialize, rocket::form::FromForm)]
#[serde(crate = "rocket::serde")]
struct Query {
    #[field(name = "requestParameters")]
    request_parameter: RequestParameter,
}

#[derive(std::fmt::Debug, serde::Deserialize, serde::Serialize, rocket::form::FromForm)]
#[serde(crate = "rocket::serde")]
struct RequestParameter {
    #[field(name = "g_variant")]
    g_variant: GVariant,
}

#[derive(std::fmt::Debug, serde::Deserialize, serde::Serialize, rocket::form::FromForm)]
#[serde(crate = "rocket::serde")]
struct GVariant {
    #[field(name = "referenceName")]
    ref_name: Option<String>,
    #[field(name = "start")]
    start: Option<u32>,
    #[field(name = "end")]
    end: Option<u32>,

    #[field(name = "referenceBases")]
    ref_bases: Option<String>,
    #[field(name = "alternateBases")]
    alt_bases: Option<String>,

    #[field(name = "variantType")]
    variant_type: Option<String>,
    #[field(name = "aminoacideChange")]
    amino_acide_change: Option<String>,
    #[field(name = "variantMinLength")]
    variant_min_len: Option<u32>,
    #[field(name = "variantMaxLength")]
    variant_max_len: Option<u32>,

    #[field(name = "geneId")]
    gene_id: Option<String>,

    #[field(name = "allele")]
    allele: Option<String>,
}

#[rocket::get("/?<request_query..>")]
fn get(request_query: GVariant) -> (rocket::http::Status, rocket::serde::json::Value) {
    rocket::info!("Get api/g_variants request {:?}", request_query);

    (
        rocket::http::Status::Accepted,
        serde_json::json!(request_query),
    )
}

#[rocket::post("/", format = "json", data = "<request_query>")]
fn post(
    request_query: rocket::serde::json::Json<Full>,
) -> (rocket::http::Status, rocket::serde::json::Value) {
    rocket::info!("Post /api/g_variants {:?}", request_query);

    (
        rocket::http::Status::Accepted,
        serde_json::json!(*request_query),
    )
}

pub fn routes() -> Vec<rocket::Route> {
    rocket::routes![get, post,]
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
