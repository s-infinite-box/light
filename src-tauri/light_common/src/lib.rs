pub mod axum_util;
pub mod conf;
pub mod constants;

#[macro_export]
macro_rules! expend_axum_route {
  (
    $input_route:expr, // input_route 需要是可变的
    $method_path:expr,
    $http_method:ident,
    $handle:expr $(,)?
  ) => {
    tracing::info!(
      "route add method:{:?} path: {:?}",
      stringify!($http_method),
      $method_path
    );
    $input_route = $input_route.route($method_path, axum::routing::$http_method($handle));
  };
}
