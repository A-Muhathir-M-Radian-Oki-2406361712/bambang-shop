use rocket::fairing::AdHoc;
use rocket::response::status::Created;
use rocket::serde::json::Json;

use bambangshop::Result;
use crate::controller::{notification, product};
use crate::model::subscriber::Subscriber;
use crate::service::notification::NotificationService;
use crate::model::product::Product;
use crate::service::product::ProductService;

#[post("/subscribe/<product_type>", data = "<subscriber>")]
pub fn subscribe(product_type: &str, subscriber: Json<Subscriber>) -> Result<Created<Json<Subscriber>>> {
    return match NotificationService::subscribe(product_type, subscriber.into_inner()) {
        Ok(f) => Ok(Created::new("/").body(Json::from(f))),
        Err(e) => Err(e)
    };
}

#[post("/unsubscribe/<product_type>?<url>")]
pub fn unsubscribe(product_type: &str, url: &str) -> Result<Json<Subscriber>> {
    return match NotificationService::unsubscribe(product_type, url) {
        Ok(f) => Ok(Json::from(f)),
        Err(e) => Err(e)
    };
}

#[post("/<id>/publish")]
pub fn publish(id: usize) -> Result<Json<Product>> {
    return match ProductService::publish(id) {
        Ok(f) => Ok(Json::from(f)),
        Err(e) => Err(e)
    };
}

pub fn route_stage() -> AdHoc {
    return AdHoc::on_ignite("Initializing notification controller routes...", |rocket| async {
        rocket
            .mount("/product", routes![product::create, product::list, product::read, product::delete])
            .mount("/notification", routes![notification::subscribe, notification::unsubscribe])
    });
}





