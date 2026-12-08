include!("page_surface/imports.rs");
include!("page_surface/navigation.rs");
include!("page_surface/workers.rs");
include!("page_surface/inspector_messages.rs");
include!("page_surface/command_output.rs");
include!("page_surface/observability.rs");
#[cfg(feature = "devtools-protocol")]
include!("page_surface/inspector_responses.rs");
#[cfg(feature = "devtools-protocol")]
include!("page_surface/inspector_response_tests.rs");
include!("page_surface/dom.rs");
include!("page_surface/commands.rs");
include!("page_surface/results.rs");
