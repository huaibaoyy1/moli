use super::{GlobalKind, GlobalSpec};

pub(super) const SPECS: &[GlobalSpec] = &[
    GlobalSpec { name: "originAgentCluster", enumerable: true, configurable: true, kind: GlobalKind::Accessor, setter: false, length: 0 },
    GlobalSpec { name: "viewport", enumerable: true, configurable: true, kind: GlobalKind::Accessor, setter: true, length: 0 },
    GlobalSpec { name: "onpageswap", enumerable: true, configurable: true, kind: GlobalKind::Accessor, setter: true, length: 0 },
    GlobalSpec { name: "fence", enumerable: true, configurable: true, kind: GlobalKind::Accessor, setter: false, length: 0 },
    GlobalSpec { name: "launchQueue", enumerable: true, configurable: true, kind: GlobalKind::Accessor, setter: false, length: 0 },
    GlobalSpec { name: "onscrollsnapchange", enumerable: true, configurable: true, kind: GlobalKind::Accessor, setter: true, length: 0 },
    GlobalSpec { name: "onscrollsnapchanging", enumerable: true, configurable: true, kind: GlobalKind::Accessor, setter: true, length: 0 },
    GlobalSpec { name: "ongamepadconnected", enumerable: true, configurable: true, kind: GlobalKind::Accessor, setter: true, length: 0 },
    GlobalSpec { name: "ongamepaddisconnected", enumerable: true, configurable: true, kind: GlobalKind::Accessor, setter: true, length: 0 },
    GlobalSpec { name: "requestResize", enumerable: true, configurable: true, kind: GlobalKind::Method, setter: false, length: 0 },
    GlobalSpec { name: "webkitRequestFileSystem", enumerable: true, configurable: true, kind: GlobalKind::Method, setter: false, length: 3 },
    GlobalSpec { name: "webkitResolveLocalFileSystemURL", enumerable: true, configurable: true, kind: GlobalKind::Method, setter: false, length: 2 },
];
