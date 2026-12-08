mod bulk_specs;
mod registry;
mod stub_specs;
mod types;

pub(super) use types::{ConstructorKind, ConstructorPrototypeProperty, ConstructorSpec};

pub(super) fn constructor_specs() -> Vec<ConstructorSpec> {
    let mut specs = registry::constructor_specs();
    stub_specs::insert_ordered(&mut specs);
    bulk_specs::append_bulk_constructor_specs(&mut specs);
    specs
}
