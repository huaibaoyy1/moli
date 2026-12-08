use super::*;
use crate::native_bridge::throw_dom_exception;
use crate::util::{callback_data_index_value, get_private_value, set_private_value};
use crate::web_api_interfaces;
use crate::webidl;
use moli_geometry::{
    DOM_MATRIX_COMPONENT_COUNT, DomMatrixComponents, dom_matrix_components_from_values,
    parse_dom_matrix_value,
};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

include!("geometry_runtime/declarations.rs");
include!("geometry_runtime/point.rs");
include!("geometry_runtime/matrix.rs");
include!("geometry_runtime/helpers.rs");
