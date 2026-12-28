//! 几何数据：`DOMPointReadOnly`、`DOMQuad`、`XRRay` 与 `XRRigidTransform`。

use super::*;
use crate::context_bootstrap::geometry_runtime::{build_dom_point_object, dom_matrix_argument_components, dom_point_components, initialize_dom_point_read_only};

const POINT: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
const POINT_NAMES: [&str; 4] = ["x", "y", "z", "w"];

/// 读取 `{x, y, z, w}` 字典，缺省成员取 `default`；非对象抛 TypeError 并返回 `None`。
fn components<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, dictionary: &str, default: [f64; 4]) -> Option<[f64; 4]> {
    let mut result = default;
    if let Some(object) = dictionary_object(scope, value, dictionary)? {
        // 字典成员按名称字典序读取：w、x、y、z。
        for index in [3, 0, 1, 2] {
            if let Some(value) = member(scope, object, POINT_NAMES[index])? { result[index] = value.number_value(scope)?; }
        }
    }
    Some(result)
}

fn read_only_point<'s>(scope: &mut v8::PinScope<'s, '_>, [x, y, z, w]: [f64; 4]) -> Option<v8::Local<'s, v8::Object>> {
    let point = new_interface_object(scope, "DOMPointReadOnly")?;
    initialize_dom_point_read_only(scope, point, x, y, z, w);
    Some(point)
}

/// 单精度的 4×4 列主序矩阵。
fn float_matrix<'s>(scope: &mut v8::PinScope<'s, '_>, values: [f64; 16]) -> Option<v8::Local<'s, v8::Value>> {
    let bytes = values.iter().flat_map(|value| (*value as f32).to_ne_bytes()).collect::<Vec<_>>();
    let store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
    v8::Float32Array::new(scope, buffer, 0, 16).map(Into::into)
}

/// 单位四元数与平移组成的列主序矩阵。
fn rigid_matrix([x, y, z, w]: [f64; 4], [tx, ty, tz, _]: [f64; 4]) -> [f64; 16] {
    [
        1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w), 0.0,
        2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w), 0.0,
        2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y), 0.0,
        tx, ty, tz, 1.0,
    ]
}

/// 除以长度；长度为 0 返回 `None`。
fn normalized(value: [f64; 4]) -> Option<[f64; 4]> {
    let length = value.iter().map(|part| part * part).sum::<f64>().sqrt();
    (length > 0.0).then(|| value.map(|part| part / length))
}

fn write_transform<'s>(scope: &mut v8::PinScope<'s, '_>, transform: v8::Local<'s, v8::Object>, position: [f64; 4], orientation: [f64; 4], matrix: [f64; 16]) -> Option<()> {
    let (position, orientation, matrix) = (read_only_point(scope, position)?, read_only_point(scope, orientation)?, float_matrix(scope, matrix)?);
    set_bulk_value(scope, transform, "XRRigidTransform::position", position.into());
    set_bulk_value(scope, transform, "XRRigidTransform::orientation", orientation.into());
    set_bulk_value(scope, transform, "XRRigidTransform::matrix", matrix);
    Some(())
}

/// `new XRRigidTransform(position, orientation)`，同时建立互为逆变换的一对对象。
fn construct_transform<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let position = components(scope, args.get(0), "DOMPointInit", POINT)?;
    let orientation = components(scope, args.get(1), "DOMPointInit", POINT)?;
    if position[3] != 1.0 { throw_type_error(scope, "W component of position must be 1.0"); return None; }
    if position.iter().chain(&orientation).any(|value| !value.is_finite()) { throw_type_error(scope, "Position and Orientation must consist of only finite values"); return None; }
    let Some(orientation) = normalized(orientation) else { throw_dom_exception_value(scope, "Orientation's length cannot be 0", "InvalidStateError"); return None };
    let matrix = rigid_matrix(orientation, position);
    let conjugate = [-orientation[0], -orientation[1], -orientation[2], orientation[3]].map(|value| value + 0.0);
    // 旋转矩阵的逆是转置，平移为转置后取反；加 0 消去 -0。
    let translated = |row: usize| -(0..3).map(|axis| matrix[row * 4 + axis] * position[axis]).sum::<f64>() + 0.0;
    let inverse_position = [translated(0), translated(1), translated(2), 1.0];
    let this = args.this();
    initialize_instance(scope, this, "XRRigidTransform");
    write_transform(scope, this, position, orientation, matrix)?;
    let inverse = new_interface_object(scope, "XRRigidTransform")?;
    write_transform(scope, inverse, inverse_position, conjugate, rigid_matrix(conjugate, inverse_position))?;
    set_bulk_value(scope, this, "XRRigidTransform::inverse", inverse.into());
    set_bulk_value(scope, inverse, "XRRigidTransform::inverse", this.into());
    Some(())
}

/// 把 -Z 方向转到 `direction` 的矩阵，平移到 `origin`；用旋转公式直接展开，避免四元数在反向时退化。
fn ray_matrix(origin: [f64; 4], [x, y, z, _]: [f64; 4]) -> [f64; 16] {
    let cosine = -z;
    if cosine < -0.9999 { return [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, origin[0], origin[1], origin[2], 1.0]; }
    let factor = 1.0 / (1.0 + cosine);
    [
        cosine + y * y * factor, -x * y * factor, x, 0.0,
        -x * y * factor, cosine + x * x * factor, y, 0.0,
        -x, -y, -z, 0.0,
        origin[0], origin[1], origin[2], 1.0,
    ].map(|value| value + 0.0)
}

/// `new XRRay(origin, direction)` 与 `new XRRay(transform)`。
fn construct_ray<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let first = args.get(0);
    if !first.is_null_or_undefined() && !first.is_object() {
        throw_type_error(scope, if args.length() == 1 { "Overload resolution failed." } else { "The provided value is not of type 'DOMPointInit'." });
        return None;
    }
    let transform = v8::Local::<v8::Object>::try_from(first).ok().filter(|first| web_api_interfaces::XRRigidTransform::is_instance(scope, *first));
    let (origin, direction) = if let Some(transform) = transform {
        let mut point = |key: &str| bulk_value(scope, transform, key).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()).map(|value| dom_point_components(scope, value));
        let (origin, rotation) = (point("XRRigidTransform::position")?, point("XRRigidTransform::orientation")?);
        let matrix = rigid_matrix(rotation, POINT);
        (origin, [-matrix[8], -matrix[9], -matrix[10], 0.0])
    } else {
        let origin = components(scope, first, "DOMPointInit", POINT)?;
        let direction = components(scope, args.get(1), "XRRayDirectionInit", [0.0, 0.0, -1.0, 0.0])?;
        if direction[..3].iter().all(|value| *value == 0.0) { throw_type_error(scope, "Unable to normalize vector of length 0."); return None; }
        if direction[3] != 0.0 { throw_type_error(scope, "Direction's `w` component must be set to 0.0f!"); return None; }
        if origin[3] != 1.0 { throw_type_error(scope, "Origin's `w` component must be set to 1.0f!"); return None; }
        (origin, normalized(direction)?)
    };
    let direction = direction.map(|value| f64::from(value as f32) + 0.0);
    let matrix = float_matrix(scope, ray_matrix(origin, direction))?;
    let (origin, direction) = (read_only_point(scope, origin)?, read_only_point(scope, direction)?);
    let this = args.this();
    initialize_instance(scope, this, "XRRay");
    set_bulk_value(scope, this, "XRRay::origin", origin.into());
    set_bulk_value(scope, this, "XRRay::direction", direction.into());
    set_bulk_value(scope, this, "XRRay::matrix", matrix);
    Some(())
}

/// 按接口名分派本文件的构造函数；抛出异常时返回 `None`。
pub(super) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str) -> Option<()> {
    let this = args.this();
    match interface {
        "XRRay" => construct_ray(scope, args),
        "XRRigidTransform" => construct_transform(scope, args),
        "DOMQuad" => {
            let mut points = [POINT; 4];
            for (index, point) in points.iter_mut().enumerate() { *point = components(scope, args.get(index as i32), "DOMPointInit", POINT)?; }
            initialize_instance(scope, this, "DOMQuad");
            write_quad(scope, this, points);
            Some(())
        }
        _ => {
            let mut point = POINT;
            for (index, part) in point.iter_mut().enumerate() {
                let value = args.get(index as i32);
                if !value.is_undefined() { *part = value.number_value(scope)?; }
            }
            initialize_instance(scope, this, "DOMPointReadOnly");
            initialize_dom_point_read_only(scope, this, point[0], point[1], point[2], point[3]);
            Some(())
        }
    }
}

const QUAD_POINTS: [(&str, &str); 4] = [("p1", "DOMQuad::p1"), ("p2", "DOMQuad::p2"), ("p3", "DOMQuad::p3"), ("p4", "DOMQuad::p4")];

fn write_quad<'s>(scope: &mut v8::PinScope<'s, '_>, quad: v8::Local<'s, v8::Object>, points: [[f64; 4]; 4]) {
    for ((_, key), [x, y, z, w]) in QUAD_POINTS.into_iter().zip(points) {
        let point = build_dom_point_object(scope, x, y, z, w);
        set_bulk_value(scope, quad, key, point.into());
    }
}

/// `DOMQuad.fromRect()` 与 `DOMQuad.fromQuad()`；函数 data 是方法名。
pub(in crate::context_bootstrap) fn dom_quad_static_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let from_rect = args.data().to_rust_string_lossy(scope) == "fromRect";
    let points = if from_rect { rect_points(scope, args.get(0)) } else { quad_points(scope, args.get(0)) };
    let Some(points) = points else { return };
    let Some(quad) = new_interface_object(scope, "DOMQuad") else { return };
    write_quad(scope, quad, points);
    rv.set(quad.into());
}

/// 矩形的四个角，顺序为左上、右上、右下、左下。
fn rect_points<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<[[f64; 4]; 4]> {
    let (mut height, mut width, mut x, mut y) = (0.0, 0.0, 0.0, 0.0);
    if let Some(rect) = dictionary_object(scope, value, "DOMRectInit")? {
        for (name, part) in [("height", &mut height), ("width", &mut width), ("x", &mut x), ("y", &mut y)] {
            if let Some(value) = member(scope, rect, name)? { *part = value.number_value(scope)?; }
        }
    }
    Some([[x, y, 0.0, 1.0], [x + width, y, 0.0, 1.0], [x + width, y + height, 0.0, 1.0], [x, y + height, 0.0, 1.0]])
}

fn quad_points<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<[[f64; 4]; 4]> {
    let mut points = [POINT; 4];
    if let Some(quad) = dictionary_object(scope, value, "DOMQuadInit")? {
        for ((name, _), point) in QUAD_POINTS.into_iter().zip(&mut points) {
            if let Some(value) = member(scope, quad, name)? { *point = components(scope, value, "DOMPointInit", POINT)?; }
        }
    }
    Some(points)
}

/// `DOMPointReadOnly.fromPoint(init)`。
pub(in crate::context_bootstrap) fn dom_point_read_only_from_point_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let point = components(scope, args.get(0), "DOMPointInit", POINT).and_then(|point| read_only_point(scope, point));
    if let Some(point) = point { rv.set(point.into()); }
}

/// `matrixTransform`、`getBounds` 与 `DOMQuad.toJSON`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    if method == "matrixTransform" {
        let matrix = dom_matrix_argument_components(scope, args, 0)?;
        let [x, y, z, w] = dom_point_components(scope, this);
        let point = build_dom_point_object(
            scope,
            matrix.m11 * x + matrix.m21 * y + matrix.m31 * z + matrix.m41 * w,
            matrix.m12 * x + matrix.m22 * y + matrix.m32 * z + matrix.m42 * w,
            matrix.m13 * x + matrix.m23 * y + matrix.m33 * z + matrix.m43 * w,
            matrix.m14 * x + matrix.m24 * y + matrix.m34 * z + matrix.m44 * w,
        );
        return Some(point.into());
    }
    let mut points = Vec::with_capacity(4);
    for (_, key) in QUAD_POINTS { points.push(v8::Local::<v8::Object>::try_from(bulk_value(scope, this, key)?).ok()?); }
    if method == "toJSON" {
        let result = v8::Object::new(scope);
        for ((name, _), point) in QUAD_POINTS.into_iter().zip(points) { result.create_data_property(scope, v8str(scope, name).into(), point.into())?; }
        return Some(result.into());
    }
    let corners = points.into_iter().map(|point| dom_point_components(scope, point)).collect::<Vec<_>>();
    let edge = |axis: usize, pick: fn(f64, f64) -> f64| corners.iter().map(|corner| corner[axis]).reduce(|left, right| if left.is_nan() || right.is_nan() { f64::NAN } else { pick(left, right) }).unwrap_or(0.0);
    let (left, top) = (edge(0, f64::min), edge(1, f64::min));
    Some(crate::context_bootstrap::dom_rect::build_dom_rect_object(scope, left, top, edge(0, f64::max) - left, edge(1, f64::max) - top).into())
}

#[cfg(test)]
mod tests {
    use super::{normalized, ray_matrix, rigid_matrix};

    #[test]
    fn matrices_match_chrome() {
        let half = normalized([0.0, 1.0, 0.0, 1.0]).expect("长度不为 0");
        assert_eq!(rigid_matrix(half, [1.0, 2.0, 3.0, 1.0]).map(|value| value.round()), [0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 1.0]);
        let ray = ray_matrix([1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(ray, [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0]);
        assert_eq!(ray_matrix([0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0])[10], -1.0);
    }
}
