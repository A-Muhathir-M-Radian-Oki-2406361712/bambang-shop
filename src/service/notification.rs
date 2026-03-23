use std::thread;

use bambangshop::{Result, compose_error_response};
use rocket::http::Status;
use crate::controller::product;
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
}