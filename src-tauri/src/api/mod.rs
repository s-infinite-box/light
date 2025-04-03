pub mod passwd;

use rocket::get;
use super::service;
pub use passwd::get_all_passwd as get_all_passwd;
#[get("/")]
pub async fn index() -> &'static str {
    "Hello, bakeries!"
}
