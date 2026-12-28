use super::*;

mod accessors;
mod builder;
mod install;
mod value;

pub(crate) use builder::new_attr_object;
pub(in crate::native_bridge::document) use value::attr_current_value;
pub(in crate::native_bridge) use value::{attr_owner_element, attrs_are_equal};

pub(crate) use accessors::{attr_attribute_getter, attr_attribute_setter, attr_property_value, set_attr_value};
pub(crate) use install::{attr_clone_node_callback, attr_lookup_namespace_uri_callback};
