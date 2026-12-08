//! 使用独立 IANA 数据处理 Page 的 Date 墙钟，不设置进程默认时区。
use temporal_rs::{PlainDateTime, TimeZone, options::Disambiguation, provider::{COMPILED_TZ_PROVIDER, TimeZoneProvider}};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalDateFields {
    pub year: i32,
    pub month_zero_based: u8,
    pub day: u8,
    pub weekday_sunday_zero: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub millisecond: u16,
}

fn offset_datetime_from_unix_millis(timestamp_ms: f64) -> Option<time::OffsetDateTime> {
    if !timestamp_ms.is_finite() {
        return None;
    }
    let whole_millis = timestamp_ms.trunc();
    if whole_millis < i128::MIN as f64 || whole_millis > i128::MAX as f64 {
        return None;
    }
    // Multiplying an epoch-sized millisecond value by 1e6 in f64 first loses
    // precision (current dates are already around 1.7e18 nanoseconds). Split
    // the value before scaling so integral ECMAScript Date milliseconds remain
    // exact and only the sub-millisecond remainder is rounded.
    let whole_nanos = (whole_millis as i128).checked_mul(1_000_000)?;
    let fractional_nanos = ((timestamp_ms - whole_millis) * 1_000_000.0).round() as i128;
    time::OffsetDateTime::from_unix_timestamp_nanos(whole_nanos.checked_add(fractional_nanos)?).ok()
}

fn unix_millis_from_offset_datetime(datetime: time::OffsetDateTime) -> f64 {
    const NANOS_PER_MILLISECOND: i128 = 1_000_000;
    let nanos = datetime.unix_timestamp_nanos();
    let whole_millis = nanos.div_euclid(NANOS_PER_MILLISECOND);
    let fractional_nanos = nanos.rem_euclid(NANOS_PER_MILLISECOND);
    whole_millis as f64 + fractional_nanos as f64 / NANOS_PER_MILLISECOND as f64
}

fn resolve_time_zone_offset(datetime: time::OffsetDateTime, timezone: &str) -> time::UtcOffset {
    let Some(offset_seconds) =
        time_zone_offset_seconds_at(datetime.unix_timestamp_nanos(), timezone)
    else {
        return time::UtcOffset::UTC;
    };
    time::UtcOffset::from_whole_seconds(offset_seconds).unwrap_or(time::UtcOffset::UTC)
}

/// Resolves the IANA time-zone offset used by local `Date` operations.
///
/// The lookup is timestamp-sensitive, so daylight-saving transitions follow
/// the same tzdb data used by Temporal instead of a fixed per-zone table.
pub fn time_zone_offset_seconds(timestamp_ms: f64, timezone: &str) -> Option<i32> {
    let datetime = offset_datetime_from_unix_millis(timestamp_ms)?;
    time_zone_offset_seconds_at(datetime.unix_timestamp_nanos(), timezone)
}

pub fn local_time_zone_offset_seconds(timestamp_ms: f64) -> Option<i32> {
    let datetime = offset_datetime_from_unix_millis(timestamp_ms)?;
    Some(
        time::UtcOffset::local_offset_at(datetime)
            .unwrap_or(time::UtcOffset::UTC)
            .whole_seconds(),
    )
}

/// Returns whether the compiled IANA database recognizes a time-zone name.
///
/// Protocol surfaces must reject an unknown override before publishing it to
/// a target. Date formatting deliberately has a UTC fallback for defensive
/// rendering, so using an offset lookup as validation after committing state
/// would turn an invalid CDP command into a misleading success.
pub fn is_valid_time_zone_identifier(timezone: &str) -> bool {
    !timezone.is_empty() && COMPILED_TZ_PROVIDER.get(timezone.as_bytes()).is_ok()
}

pub fn local_date_fields(timestamp_ms: f64, timezone: Option<&str>) -> Option<LocalDateFields> {
    let datetime = offset_datetime_from_unix_millis(timestamp_ms)?;
    let offset = timezone
        .map(|timezone| resolve_time_zone_offset(datetime, timezone))
        .unwrap_or_else(|| {
            time::UtcOffset::local_offset_at(datetime).unwrap_or(time::UtcOffset::UTC)
        });
    let datetime = datetime.to_offset(offset);
    Some(LocalDateFields {
        year: datetime.year(),
        month_zero_based: u8::from(datetime.month()).saturating_sub(1),
        day: datetime.day(),
        weekday_sunday_zero: datetime.weekday().number_days_from_sunday(),
        hour: datetime.hour(),
        minute: datetime.minute(),
        second: datetime.second(),
        millisecond: datetime.millisecond(),
    })
}

/// Projects an instant into a UTC-shaped millisecond value whose fields are
/// the instant's local wall-clock fields in `timezone`.
///
/// V8's UTC Date setters already implement ECMAScript argument conversion and
/// field balancing. The renderer uses this projection as their temporary input
/// and converts the resulting fields back with
/// [`epoch_millis_for_local_wall_clock`], avoiding a second implementation of
/// Date's normalization rules.
pub fn local_wall_clock_as_utc_millis(timestamp_ms: f64, timezone: &str) -> Option<f64> {
    let datetime = offset_datetime_from_unix_millis(timestamp_ms)?;
    let offset = resolve_time_zone_offset(datetime, timezone);
    let wall_clock = datetime
        .to_offset(offset)
        .replace_offset(time::UtcOffset::UTC);
    Some(unix_millis_from_offset_datetime(wall_clock))
}

/// Interprets the UTC fields of `wall_clock_utc_ms` as a local wall-clock time
/// in `timezone` and returns the corresponding ECMAScript epoch milliseconds.
///
/// Temporal's `Compatible` disambiguation matches legacy Date behavior: it
/// chooses the earlier instant for a repeated clock time and advances across a
/// daylight-saving gap.
pub fn epoch_millis_for_local_wall_clock(wall_clock_utc_ms: f64, timezone: &str) -> Option<f64> {
    let fields = offset_datetime_from_unix_millis(wall_clock_utc_ms)?;
    let date_time = PlainDateTime::try_new_iso(
        fields.year(),
        u8::from(fields.month()),
        fields.day(),
        fields.hour(),
        fields.minute(),
        fields.second(),
        fields.millisecond(),
        0,
        0,
    )
    .ok()?;
    let time_zone = TimeZone::try_from_identifier_str(timezone).ok()?;
    let zoned = date_time
        .to_zoned_date_time(time_zone, Disambiguation::Compatible)
        .ok()?;
    Some(zoned.epoch_milliseconds() as f64)
}

pub fn format_date_local_string(timestamp_ms: f64, timezone: Option<&str>) -> String {
    let Some(fields) = local_date_fields(timestamp_ms, timezone) else {
        return "Invalid Date".to_owned();
    };
    format!(
        "{} {} {:02} {:04} {}",
        weekday_name(fields.weekday_sunday_zero),
        month_name(fields.month_zero_based),
        fields.day,
        fields.year,
        format_date_local_time_string(timestamp_ms, timezone),
    )
}

pub fn format_date_local_date_string(timestamp_ms: f64, timezone: Option<&str>) -> String {
    let Some(fields) = local_date_fields(timestamp_ms, timezone) else {
        return "Invalid Date".to_owned();
    };
    format!(
        "{} {} {:02} {:04}",
        weekday_name(fields.weekday_sunday_zero),
        month_name(fields.month_zero_based),
        fields.day,
        fields.year,
    )
}

pub fn format_date_local_time_string(timestamp_ms: f64, timezone: Option<&str>) -> String {
    let Some(fields) = local_date_fields(timestamp_ms, timezone) else {
        return "Invalid Date".to_owned();
    };
    let offset_seconds = timezone
        .and_then(|timezone| time_zone_offset_seconds(timestamp_ms, timezone))
        .or_else(|| local_time_zone_offset_seconds(timestamp_ms))
        .unwrap_or_default();
    let sign = if offset_seconds < 0 { '-' } else { '+' };
    let offset_minutes = offset_seconds.unsigned_abs() / 60;
    let offset_hours = offset_minutes / 60;
    let offset_minutes = offset_minutes % 60;
    format!(
        "{:02}:{:02}:{:02} GMT{sign}{offset_hours:02}{offset_minutes:02}",
        fields.hour, fields.minute, fields.second,
    )
}

fn weekday_name(weekday_sunday_zero: u8) -> &'static str {
    ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
        .get(usize::from(weekday_sunday_zero))
        .copied()
        .unwrap_or("Invalid")
}

fn month_name(month_zero_based: u8) -> &'static str {
    [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .get(usize::from(month_zero_based))
    .copied()
    .unwrap_or("Invalid")
}

fn time_zone_offset_seconds_at(epoch_nanoseconds: i128, timezone: &str) -> Option<i32> {
    let id = COMPILED_TZ_PROVIDER.get(timezone.as_bytes()).ok()?;
    let seconds = COMPILED_TZ_PROVIDER
        .transition_nanoseconds_for_utc_epoch_nanoseconds(id, epoch_nanoseconds)
        .ok()?
        .0;
    i32::try_from(seconds).ok()
}
