//! 原生Date平台路由；注册随isolate槽销毁，不保留已关闭Page。
use std::{collections::HashMap, sync::{LazyLock, Mutex}};
use moli_time::PageClock;

static CLOCKS: LazyLock<Mutex<HashMap<usize, PageClock>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
struct ClockRegistration { address: usize, clock: PageClock }
impl Drop for ClockRegistration {
    fn drop(&mut self) { CLOCKS.lock().unwrap_or_else(|error| error.into_inner()).remove(&self.address); }
}

/// 安装所属Page时钟；参数为owner线程isolate和共享时钟，无返回值，无错误，必须在执行页面代码前调用。
pub fn install_isolate_clock(isolate: &mut v8::Isolate, clock: PageClock) {
    let address = super::unsafe_raw_isolate_addr(unsafe { isolate.as_raw_isolate_ptr() });
    isolate.set_slot(ClockRegistration { address, clock: clock.clone() });
    CLOCKS.lock().unwrap_or_else(|error| error.into_inner()).insert(address, clock);
}

/// 取得isolate时钟，未安装时懒建；参数为owner isolate，返回共享句柄，不访问其他线程V8对象。
pub fn clock_for_isolate(isolate: &mut v8::Isolate) -> PageClock {
    if let Some(slot) = isolate.get_slot::<ClockRegistration>() { return slot.clock.clone(); }
    let clock = PageClock::default();
    install_isolate_clock(isolate, clock.clone());
    clock
}

/// 借用 isolate 已安装的时钟；参数为所属 isolate，未安装返回 None，无错误。只读 isolate 槽，不锁全局表也不克隆，供取时热路径使用。
pub fn isolate_clock(isolate: &v8::Isolate) -> Option<&PageClock> { isolate.get_slot::<ClockRegistration>().map(|slot| &slot.clock) }

/// 读取当前进入isolate的时钟；无参数，未进入返回None，无错误，不用于后台任务单调计时。
pub fn current_clock() -> Option<PageClock> { CLOCKS.lock().unwrap_or_else(|error| error.into_inner()).get(&v8::Platform::current_isolate_address()).cloned() }

/// 平台Date取时回调；参数为当前isolate地址，返回按Chrome桌面版5微秒档收敛的epoch毫秒，未注册返回NaN由C++回退真实时钟。
///
/// Chrome的`gin::V8Platform`不论跨源隔离与否都用同一档，因此这里固定取高精度档。Temporal 另走 [`install_isolation_policy`] 安装的取时函数。
pub(super) extern "C" fn date_clock(isolate: *mut std::ffi::c_void) -> f64 { CLOCKS.lock().unwrap_or_else(|error| error.into_inner()).get(&(isolate as usize)).map_or(f64::NAN, |clock| moli_time::coarsened_epoch_millis(clock.now_epoch_millis(), true)) }


/// Temporal 取时：按 `isolated` 对应的精度档收敛后返回整数纳秒；未安装时钟时用真实时间。
fn temporal_epoch_nanoseconds(isolated: bool) -> i64 {
    let millis = current_clock().map_or_else(moli_time::unix_epoch_millis, |clock| clock.now_epoch_millis());
    moli_time::coarsened_epoch_micros(millis, isolated).saturating_mul(1000)
}

unsafe extern "C" fn fine_temporal_clock(_: v8::Local<v8::Context>) -> i64 { temporal_epoch_nanoseconds(true) }

unsafe extern "C" fn coarse_temporal_clock(_: v8::Local<v8::Context>) -> i64 { temporal_epoch_nanoseconds(false) }

/// 按跨源隔离结果配置 Realm：是否提供 SharedArrayBuffer，以及 Temporal 的精度档（隔离 5 微秒，否则 100 微秒）。
///
/// `isolated` 是创建 Realm 时的可信隔离结果；须在执行页面脚本前调用，隔离状态变化后可重复调用。对应 Chrome 的 `V8Initializer::InitializeContext`。
pub fn install_isolation_policy(context: &v8::Context, isolated: bool) {
    context.install_shared_array_buffer(isolated);
    context.set_temporal_host_system_utc_epoch_nanoseconds_callback(if isolated { fine_temporal_clock } else { coarse_temporal_clock });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 无参数；验证Date取时回调落在5微秒档且冻结时稳定，未注册返回NaN；返回空，泄出未收敛的纳秒则断言失败。
    #[test]
    fn date_clock_is_clamped_to_five_microseconds() {
        let address = usize::MAX;
        let isolate = address as *mut std::ffi::c_void;
        assert!(date_clock(isolate).is_nan());
        let clock = PageClock::default();
        let registration = ClockRegistration { address, clock: clock.clone() };
        CLOCKS.lock().unwrap().insert(address, clock.clone());
        for _ in 0..1000 {
            assert_eq!((date_clock(isolate) * 1000.0).round() as i64 % 5, 0);
        }
        clock.freeze();
        assert_eq!(date_clock(isolate), date_clock(isolate));
        drop(registration);
        assert!(date_clock(isolate).is_nan());
    }

    /// 无参数；验证Temporal普通页面落在100微秒档、隔离页面落在5微秒档且是整数纳秒；返回空，档位错误或带浮点尾差则断言失败。
    #[test]
    fn temporal_clock_follows_isolation_resolution() {
        for _ in 0..1000 {
            assert_eq!(temporal_epoch_nanoseconds(false) % 100_000, 0);
            assert_eq!(temporal_epoch_nanoseconds(true) % 5_000, 0);
        }
    }
}
