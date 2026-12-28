//! 动画与效果对象的原生状态；挂在 Isolate 上，随对象回收。

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use super::*;
use crate::web_animations::{EffectTiming, Keyframe, Playback};

const STATE_ID_SLOT: &str = "__moliAnimationStateId";

/// 已请求但要等下一帧才生效的操作。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PendingTask {
    Play,
    Pause,
}

/// 动画事件；同一帧里先更新全部动画，再统一派发。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PendingEvent {
    pub(super) event_type: &'static str,
    pub(super) current_time: Option<f64>,
    pub(super) timeline_time: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum ReplaceState {
    #[default]
    Active,
    Removed,
    Persisted,
}

impl ReplaceState {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Removed => "removed",
            Self::Persisted => "persisted",
        }
    }
}

/// `Animation` 的状态。
#[derive(Default)]
pub(super) struct AnimationState {
    pub(super) playback: Playback,
    /// `updatePlaybackRate()` 设定、尚未生效的速率。
    pub(super) pending_rate: Option<f64>,
    pub(super) pending: Option<PendingTask>,
    /// 上次更新完成状态时的当前时间。
    pub(super) previous_time: Option<f64>,
    pub(super) finished_resolved: bool,
    /// 已排队等待确认“播放结束”的微任务。
    pub(super) finish_queued: bool,
    pub(super) replace_state: ReplaceState,
    pub(super) events: Vec<PendingEvent>,
}

/// `KeyframeEffect` 的状态。
#[derive(Default)]
pub(super) struct EffectState {
    pub(super) timing: EffectTiming,
    pub(super) keyframes: Rc<Vec<Keyframe>>,
}

struct Table<T> {
    entries: HashMap<u64, (v8::Weak<v8::Object>, Rc<RefCell<T>>)>,
}

/// 两张表共用的编号，保证 [`animation_order`] 随创建先后递增。
#[derive(Default)]
struct NextId(u64);

/// 对象的编号；第一次使用时分配。
fn object_id<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> (u64, bool) {
    if let Some(id) = get_private_value(scope, object, STATE_ID_SLOT).and_then(|value| v8::Local::<v8::BigInt>::try_from(value).ok()) {
        return (id.u64_value().0, false);
    }
    if scope.get_slot::<NextId>().is_none() {
        scope.set_slot(NextId::default());
    }
    let next = scope.get_slot_mut::<NextId>().expect("animation state ids");
    next.0 += 1;
    let id = next.0;
    let value = v8::BigInt::new_from_u64(scope, id);
    set_private_value(scope, object, STATE_ID_SLOT, value.into());
    (id, true)
}

/// 动画的创建先后，数值越大越后创建。
pub(super) fn animation_order<'s>(scope: &mut v8::PinScope<'s, '_>, animation: v8::Local<'s, v8::Object>) -> u64 {
    object_id(scope, animation).0
}

fn native_state<'s, T: Default + 'static>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> Rc<RefCell<T>> {
    let table = if let Some(table) = scope.get_slot::<Rc<RefCell<Table<T>>>>() {
        table.clone()
    } else {
        let table = Rc::new(RefCell::new(Table::<T> { entries: HashMap::new() }));
        scope.set_slot(table.clone());
        table
    };
    let (id, _) = object_id(scope, object);
    if let Some((_, state)) = table.borrow().entries.get(&id) {
        return state.clone();
    }
    let weak_table = Rc::downgrade(&table);
    let owner = v8::Weak::with_finalizer(
        scope,
        object,
        Box::new(move |_| {
            if let Some(table) = weak_table.upgrade() {
                table.borrow_mut().entries.remove(&id);
            }
        }),
    );
    let state = Rc::new(RefCell::new(T::default()));
    table.borrow_mut().entries.insert(id, (owner, state.clone()));
    state
}

/// `animation` 的状态；调用方须先确认接口品牌。
pub(super) fn animation_state<'s>(scope: &mut v8::PinScope<'s, '_>, animation: v8::Local<'s, v8::Object>) -> Rc<RefCell<AnimationState>> {
    native_state(scope, animation)
}

/// `effect` 的状态；调用方须先确认接口品牌。
pub(super) fn effect_state<'s>(scope: &mut v8::PinScope<'s, '_>, effect: v8::Local<'s, v8::Object>) -> Rc<RefCell<EffectState>> {
    native_state(scope, effect)
}
