use super::{ConstructorKind, ConstructorSpec};
use crate::web_api_interfaces;

pub(super) fn insert_ordered(specs: &mut Vec<ConstructorSpec>) {
    let stubs = [
        ConstructorSpec {
            interface: web_api_interfaces::URLPattern::DESCRIPTOR,
            kind: ConstructorKind::UrlPattern,
        },
        ConstructorSpec {
            interface: web_api_interfaces::AudioSinkInfo::DESCRIPTOR,
            kind: ConstructorKind::Illegal,
        },
        ConstructorSpec {
            interface: web_api_interfaces::MediaStreamEvent::DESCRIPTOR,
            kind: ConstructorKind::MediaStreamEvent,
        },
        ConstructorSpec {
            interface: web_api_interfaces::PictureInPictureEvent::DESCRIPTOR,
            kind: ConstructorKind::PictureInPictureEvent,
        },
        ConstructorSpec {
            interface: web_api_interfaces::StylePropertyMap::DESCRIPTOR,
            kind: ConstructorKind::Illegal,
        },
    ];
    insert_after(specs, "URLSearchParams", stubs[0]);
    insert_after(specs, "MediaStreamTrack", stubs[2]);
    insert_after(specs, "StylePropertyMapReadOnly", stubs[4]);
    insert_before(specs, "Permissions", stubs[3]);
    insert_after(specs, "AudioWorkletNode", stubs[1]);
    insert_after(
        specs,
        "MediaStreamTrack",
        ConstructorSpec {
            interface: web_api_interfaces::WebkitMediaStream::DESCRIPTOR,
            kind: ConstructorKind::Shell { length: 0 },
        },
    );
}

fn insert_before(specs: &mut Vec<ConstructorSpec>, anchor: &str, spec: ConstructorSpec) {
    if specs.iter().any(|item| item.interface.name() == spec.interface.name()) {
        return;
    }
    let index = specs
        .iter()
        .position(|item| item.interface.name() == anchor)
        .unwrap_or(specs.len());
    specs.insert(index, spec);
}

fn insert_after(specs: &mut Vec<ConstructorSpec>, anchor: &str, spec: ConstructorSpec) {
    if specs.iter().any(|item| item.interface.name() == spec.interface.name()) {
        return;
    }
    let index = specs
        .iter()
        .position(|item| item.interface.name() == anchor)
        .map_or(specs.len(), |index| index + 1);
    specs.insert(index, spec);
}
