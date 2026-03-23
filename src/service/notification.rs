use std::thread;

use bambangshop::{Result, compose_error_response};
use rocket::http::Status;
use crate::repository::subscriber::SubscriberRepository;
use crate::model::subscriber::Subscriber;
use crate::model::notification::Notification;
use crate::model::product::Product;

pub struct NotificationService;

impl NotificationService {
    pub fn subscribe(product_type: &str, subscriber: Subscriber) -> Result<Subscriber> {
        let product_type_upper = product_type.to_uppercase();
        let product_type_str: &str = &product_type_upper.as_str();
        return Ok(SubscriberRepository::add(product_type_str, subscriber));
    }

    pub fn unsubscribe(product_type: &str, url: &str) -> Result<Subscriber> {
        let product_type_upper = product_type.to_uppercase();
        let product_type_str: &str = &product_type_upper.as_str();
        let result = SubscriberRepository::delete(product_type_str, url);
        if result.is_none() {
            return Err(compose_error_response(Status::NotFound, "Subscriber not found".to_owned()));
        }
        return Ok(result.unwrap());
    }
}