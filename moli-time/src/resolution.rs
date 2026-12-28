//! 高精度时间固定桶阈值；同一进程共用 secret，收敛与读取顺序无关。
use std::{collections::hash_map::RandomState, hash::{BuildHasher, Hasher}, sync::OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const LOWER_DIGITS: i64 = 10_000_000_000;

/// Realm出生的双坐标：epoch仅用于标准timeOrigin/legacy展示，单调微秒用于高精度差值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerformanceTimeOrigin { epoch_bits: u64, monotonic_micros: i64 }

impl PerformanceTimeOrigin {
    /// 配对同次采样的epoch毫秒及单调微秒；返回不可变原点，不验证宿主可信参数，不执行IO。
    pub fn new(epoch_millis: f64, monotonic_micros: i64) -> Self { Self { epoch_bits: epoch_millis.to_bits(), monotonic_micros } }
    /// 无参数；捕获真实出生原点，返回epoch/单调坐标，不添加人为offset；系统epoch不可用时用0。
    pub fn now() -> Self {
        let instant = Instant::now();
        let epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64() * 1000.0;
        Self::new(epoch, monotonic_micros_at(instant))
    }
    /// 无参数；返回原epoch显示值，无错误；不能以此值反推高精度单调原点。
    pub fn epoch_millis(self) -> f64 { f64::from_bits(self.epoch_bits) }
    /// 无参数；返回原生单调微秒，无错误，所有相减参与者必须在同一坐标。
    pub fn monotonic_micros(self) -> i64 { self.monotonic_micros }
}

/// 进程零点对应的“开机时长”微秒；无参数，进程内固定，2小时到7天按对数均匀随机，无错误。
///
/// 浏览器的单调零点是系统开机，两个大数相减会留下随开机时长变大的double尾差；从0起算的尾差只有1e-14量级，等同刚开机。
/// 不读取宿主真实时长：服务器常连续运行数月，与桌面用户不符。
fn boot_offset_micros() -> i64 {
    const MIN: f64 = 2.0 * 3600.0 * 1e6;
    const MAX: f64 = 7.0 * 86400.0 * 1e6;
    static OFFSET: OnceLock<i64> = OnceLock::new();
    *OFFSET.get_or_init(|| {
        let unit = (RandomState::new().build_hasher().finish() >> 11) as f64 / (1_u64 << 53) as f64;
        (MIN * (MAX / MIN).powf(unit)) as i64
    })
}

/// 将真实或同Page虚拟Instant转换为“开机以来”坐标；参数为原生时刻，返回有符号微秒并饱和边界，不修改Instant。
pub fn monotonic_micros_at(instant: Instant) -> i64 {
    static ZERO: OnceLock<Instant> = OnceLock::new();
    let zero = *ZERO.get_or_init(Instant::now);
    let relative = if instant >= zero { instant.duration_since(zero).as_micros().min(i64::MAX as u128) as i64 }
    else { -(zero.duration_since(instant).as_nanos().div_ceil(1000).min(i64::MAX as u128) as i64) };
    relative.saturating_add(boot_offset_micros())
}

/// 无参数；返回真实单调微秒，无错误，不使用Unix epoch参与DOM时间相减。
pub fn monotonic_clock_micros() -> i64 { monotonic_micros_at(Instant::now()) }

#[derive(Clone, Copy)]
struct TimeClamper { secret: u64 }

impl TimeClamper {
    /// 将单调微秒映射到100/5µs桶；参数为有符号时间及原生隔离能力，返回收敛微秒，无错误并饱和处理边界。
    fn clamp(self, micros: i64, isolated: bool) -> i64 {
        let negative = micros < 0;
        let positive = micros.saturating_abs();
        let lower = positive % LOWER_DIGITS;
        let upper = positive - lower;
        let resolution = if isolated { 5 } else { 100 };
        let mut clamped = lower - lower % resolution;
        let hash = murmur((clamped as u64) ^ self.secret);
        let fraction = f64::from_bits((hash & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000) - 1.0;
        if lower as f64 >= clamped as f64 + resolution as f64 * fraction { clamped += resolution; }
        let clamped = upper.saturating_add(clamped);
        if negative { -clamped } else { clamped }
    }

    /// 分别收敛时刻与原点再转double相减；参数为同坐标µs及原生隔离能力，返回非负DOM毫秒，无墙钟转换。
    fn elapsed(self, now: i64, origin: i64, isolated: bool) -> f64 {
        ((self.clamp(now, isolated) as f64 / 1000.0) - (self.clamp(origin, isolated) as f64 / 1000.0)).max(0.0)
    }
}

/// 固定64位混合；参数为桶起点与secret的异或，返回确定hash，无分配或错误。
fn murmur(mut value: u64) -> u64 {
    value ^= value >> 33;
    value = value.wrapping_mul(0xff51_afd7_ed55_8ccd);
    value ^= value >> 33;
    value = value.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    value ^ (value >> 33)
}

/// 无参数；返回进程固定收敛器，secret由标准库随机Hash种子产生一次，不依赖页面时间且每次读取不重新随机。
fn clamper() -> TimeClamper {
    static CLAMPER: OnceLock<TimeClamper> = OnceLock::new();
    *CLAMPER.get_or_init(|| TimeClamper { secret: RandomState::new().build_hasher().finish() })
}

/// 收敛单个微秒值；参数为原生时刻或预算duration及真实隔离能力，返回毫秒，无错误；now须分别收敛时刻/原点，idle预算须先整数相减。
pub fn coarsened_monotonic_millis(micros: i64, isolated: bool) -> f64 { clamper().clamp(micros, isolated) as f64 / 1000.0 }

/// 收敛公开的timeOrigin；参数为epoch毫秒及真实隔离能力，返回100/5µs桶上的epoch毫秒，同一输入结果稳定，无错误。
pub fn coarsened_epoch_millis(epoch_millis: f64, isolated: bool) -> f64 { coarsened_epoch_micros(epoch_millis, isolated) as f64 / 1000.0 }

/// 同 [`coarsened_epoch_millis`]，返回整数微秒；供 Temporal 换算整数纳秒，避免毫秒 double 带来约 ±122 纳秒的尾差。
pub fn coarsened_epoch_micros(epoch_millis: f64, isolated: bool) -> i64 { clamper().clamp((epoch_millis * 1000.0).round() as i64, isolated) }

/// 计算浏览器高精度相对时间；参数为同一真实/逻辑单调坐标的now及origin微秒和隔离能力，返回非负毫秒，无额外随机尾数。
pub fn dom_time_from_monotonic_micros(now: i64, origin: i64, isolated: bool) -> f64 { clamper().elapsed(now, origin, isolated) }

#[cfg(test)]
mod tests {
    use super::*;
    const CLAMPER: TimeClamper = TimeClamper { secret: 0x1234_5678_9abc_def0 };

    /// 无参数；验证固定secret的同桶阈值与重复查询稳定，返回空，结果漂移则断言失败。
    #[test]
    fn deterministic_buckets_are_stable_and_monotonic() {
        for isolated in [false, true] {
            let step = if isolated { 5 } else { 100 };
            let mut previous = i64::MIN;
            for micros in -1000..20_000 {
                let value = CLAMPER.clamp(micros, isolated);
                assert_eq!(value, CLAMPER.clamp(micros, isolated));
                assert_eq!(value % step, 0);
                assert!(value >= previous);
                assert!((value - micros).abs() <= step);
                previous = value;
            }
        }
    }

    /// 无参数；验证分别clamp再相减区别于相对floor且有自然double尾数，返回空，错误算法则断言失败。
    #[test]
    fn elapsed_uses_two_absolute_clamps() {
        let mut differs_from_relative_floor = false;
        let mut has_float_tail = false;
        for origin in 10_001..10_300 {
            let now = origin + 151;
            let actual = CLAMPER.elapsed(now, origin, false);
            let expected = CLAMPER.clamp(now, false) as f64 / 1000.0 - CLAMPER.clamp(origin, false) as f64 / 1000.0;
            assert_eq!(actual, expected.max(0.0));
            differs_from_relative_floor |= (actual - 0.1).abs() > 0.000_001;
            has_float_tail |= actual != (actual * 10.0).round() / 10.0;
        }
        assert!(differs_from_relative_floor && has_float_tail);
    }

    /// 无参数；验证大整数拆位、负数及饱和边界，返回空，溢出或逆序则断言失败。
    #[test]
    fn clamp_handles_large_and_signed_microseconds() {
        for isolated in [false, true] {
            for value in [i64::MIN, -10_000_000_001, -1, 0, 1, 10_000_000_001, i64::MAX] {
                let clamped = CLAMPER.clamp(value, isolated);
                assert_eq!(clamped, CLAMPER.clamp(value, isolated));
                assert_eq!(CLAMPER.elapsed(value, value, isolated), 0.0);
            }
            assert_eq!(CLAMPER.elapsed(1, 1000, isolated), 0.0);
        }
    }

    /// 无参数；验证idle预算对duration本身收敛且不超50ms初始预算，返回空，错误双时间戳算法则断言失败。
    #[test]
    fn remaining_duration_is_clamped_after_subtraction() {
        for isolated in [false, true] {
            for remaining in 0..=50_000 {
                let value = CLAMPER.clamp(remaining, isolated);
                assert!((0..=50_000).contains(&value));
            }
        }
    }

    /// 无参数；验证单调坐标带开机时长且now的double尾差与其量级相符，返回空，退回进程零点则断言失败。
    #[test]
    fn monotonic_coordinate_has_boot_scale_float_tail() {
        let origin = monotonic_clock_micros();
        assert!((7_200_000_000..=604_800_000_000 + 60_000_000).contains(&origin));
        let tail = (1..2000).map(|step| dom_time_from_monotonic_micros(origin + step * 100, origin, false))
            .map(|value| (value - (value * 10.0).round() / 10.0).abs()).fold(0.0, f64::max);
        assert!(tail > 1e-10 && tail < 1e-6, "{tail}");
    }

    /// 无参数；验证timeOrigin落在所属精度桶、误差不超过一桶且重复读取稳定，返回空，漏掉收敛则断言失败。
    #[test]
    fn epoch_origin_is_coarsened() {
        for (isolated, step) in [(false, 100), (true, 5)] {
            for offset in 0..1000 {
                let epoch = 1_797_687_969_716.0 + f64::from(offset) / 1000.0;
                let value = coarsened_epoch_millis(epoch, isolated);
                assert_eq!((value * 1000.0).round() as i64 % step, 0);
                assert!((value - epoch).abs() <= step as f64 / 1000.0 + 0.001);
                assert_eq!(value, coarsened_epoch_millis(epoch, isolated));
            }
        }
    }

    /// 无参数；验证负零点两侧的整数微秒平移精确，返回空，向零截断造成1µs缺口则断言失败。
    #[test]
    fn native_coordinate_preserves_integer_advances_across_zero() {
        let now = Instant::now();
        for nanos in (100..=2000).step_by(100) {
            let before = now - std::time::Duration::from_secs(1) - std::time::Duration::from_nanos(nanos);
            let after = before + std::time::Duration::from_secs(10);
            assert_eq!(monotonic_micros_at(after) - monotonic_micros_at(before), 10_000_000);
        }
    }
}
