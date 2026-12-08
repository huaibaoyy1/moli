include!("fetch_settlement/implementation.rs");
#[cfg(all(test, feature = "renderer-network-tests"))]
mod tests;
