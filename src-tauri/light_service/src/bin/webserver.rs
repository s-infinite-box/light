#[tokio::main]
async fn main() {
  let _ = light_service::start()
    .await
    .expect("start light service err");
}
