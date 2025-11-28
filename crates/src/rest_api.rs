//! Manage REST API

/* std use */

/* crate use */

/* module declaration */
mod first_level;
mod g_variants;

/* project use */

/* public reexport */

fn get_info() -> serde_json::Value {
    serde_json::json!({
    "id": "not.set.unknow.vkb_beacon",
    "name": "vkb_beacon",
    "apiVersion": "v2.2.0",
    "environment": "dev",
    "organization": {
        "id": "not.set.unknow",
        "name": "Not set",
    "welcomeUrl": "https://unknow.set.not/",
    "contactUrl": "mailto:contact@unknow.set.not",
    }
    })
}

pub fn rocket(config: rocket::Config) -> rocket::Rocket<rocket::Build> {
    rocket::custom(&config)
        .mount("/api", first_level::routes())
        .mount("/api/g_variants", g_variants::routes())
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
    use super::*;
    use crate::error;

    #[test]
    fn info() -> error::Result<()> {
        let client =
            rocket::local::blocking::Client::tracked(rocket(rocket::Config::debug_default()))?;

        let response = client
            .get(rocket::uri!("/api", first_level::root))
            .dispatch();

        assert_eq!(response.status(), rocket::http::Status::Ok);
        assert_eq!(
            response.into_string().unwrap(),
            "{\"apiVersion\":\"v2.2.0\",\"environment\":\"dev\",\"id\":\"not.set.unknow.vkb_beacon\",\"name\":\"vkb_beacon\",\"organization\":{\"contactUrl\":\"mailto:contact@unknow.set.not\",\"id\":\"not.set.unknow\",\"name\":\"Not set\",\"welcomeUrl\":\"https://unknow.set.not/\"}}"
        );

        let client =
            rocket::local::blocking::Client::tracked(rocket(rocket::Config::debug_default()))?;

        let response = client
            .get(rocket::uri!("/api", first_level::info))
            .dispatch();

        assert_eq!(response.status(), rocket::http::Status::Ok);
        assert_eq!(
            response.into_string().unwrap(),
            "{\"apiVersion\":\"v2.2.0\",\"environment\":\"dev\",\"id\":\"not.set.unknow.vkb_beacon\",\"name\":\"vkb_beacon\",\"organization\":{\"contactUrl\":\"mailto:contact@unknow.set.not\",\"id\":\"not.set.unknow\",\"name\":\"Not set\",\"welcomeUrl\":\"https://unknow.set.not/\"}}"
        );

        Ok(())
    }
}
