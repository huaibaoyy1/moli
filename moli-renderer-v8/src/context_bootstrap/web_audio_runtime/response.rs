//! 二阶滤波器与 IIR 滤波器的频率响应，公式与 Web Audio 规范一致。

/// 滤波器的分子与分母系数，按 z⁻¹ 的升幂排列。
pub(super) struct Coefficients {
    pub(super) numerator: Vec<f64>,
    pub(super) denominator: Vec<f64>,
}

impl Coefficients {
    fn new(numerator: [f64; 3], denominator: [f64; 3]) -> Self {
        Self { numerator: numerator.to_vec(), denominator: denominator.to_vec() }
    }

    /// 与频率无关的固定增益。
    fn gain(value: f64) -> Self {
        Self::new([value, 0.0, 0.0], [1.0, 0.0, 0.0])
    }

    /// 返回归一化频率（1 为奈奎斯特频率）处的幅度与相位；超出 0 到 1 时均为 NaN。
    ///
    /// Chrome 先把归一化频率存成单精度再计算，这里同样取舍，否则末位不同。
    pub(super) fn response(&self, frequency: f64) -> (f32, f32) {
        let frequency = f64::from(frequency as f32);
        if !(0.0..=1.0).contains(&frequency) { return (f32::NAN, f32::NAN); }
        let (sin, cos) = (-std::f64::consts::PI * frequency).sin_cos();
        let (top_re, top_im) = polynomial(&self.numerator, cos, sin);
        let (bottom_re, bottom_im) = polynomial(&self.denominator, cos, sin);
        let scale = bottom_re * bottom_re + bottom_im * bottom_im;
        let re = (top_re * bottom_re + top_im * bottom_im) / scale;
        let im = (top_im * bottom_re - top_re * bottom_im) / scale;
        (re.hypot(im) as f32, im.atan2(re) as f32)
    }
}

/// 在复数点 `re + im·i` 处求多项式的值。
fn polynomial(coefficients: &[f64], re: f64, im: f64) -> (f64, f64) {
    coefficients.iter().rev().fold((0.0, 0.0), |(sum_re, sum_im), coefficient| (sum_re * re - sum_im * im + coefficient, sum_re * im + sum_im * re))
}

/// 单精度结果的幂；Chrome 对失谐、增益和 Q 的换算都用单精度。
pub(super) fn power(base: f64, exponent: f64) -> f64 { f64::from(base.powf(exponent) as f32) }

/// 计算二阶滤波器系数；`frequency` 为归一化频率，`q` 在低通与高通中以分贝计，`gain` 以分贝计。
pub(super) fn biquad(kind: &str, frequency: f64, q: f64, gain: f64) -> Coefficients {
    let frequency = frequency.clamp(0.0, 1.0);
    let edge = frequency == 0.0 || frequency == 1.0;
    let (sin, cos) = (std::f64::consts::PI * frequency).sin_cos();
    let amplitude = power(10.0, gain / 40.0);
    match kind {
        "lowpass" if edge => Coefficients::gain(frequency),
        "highpass" if edge => Coefficients::gain(1.0 - frequency),
        "lowpass" | "highpass" => {
            let alpha = sin / (2.0 * power(10.0, q / 20.0));
            let (middle, outer) = if kind == "lowpass" { (1.0 - cos, (1.0 - cos) / 2.0) } else { (-1.0 - cos, (1.0 + cos) / 2.0) };
            Coefficients::new([outer, middle, outer], [1.0 + alpha, -2.0 * cos, 1.0 - alpha])
        }
        "lowshelf" if edge => Coefficients::gain(if frequency == 1.0 { amplitude * amplitude } else { 1.0 }),
        "highshelf" if edge => Coefficients::gain(if frequency == 0.0 { amplitude * amplitude } else { 1.0 }),
        "lowshelf" | "highshelf" => {
            let alpha = 0.5 * sin * std::f64::consts::SQRT_2;
            let slope = 2.0 * amplitude.sqrt() * alpha;
            let (plus, minus) = (amplitude + 1.0, amplitude - 1.0);
            // 高架滤波器是低架滤波器把 cos 取反后的镜像。
            let sign = if kind == "lowshelf" { 1.0 } else { -1.0 };
            let cos = sign * cos;
            Coefficients::new(
                [amplitude * (plus - minus * cos + slope), sign * 2.0 * amplitude * (minus - plus * cos), amplitude * (plus - minus * cos - slope)],
                [plus + minus * cos + slope, sign * -2.0 * (minus + plus * cos), plus + minus * cos - slope],
            )
        }
        "bandpass" if edge => Coefficients::gain(0.0),
        _ if edge => Coefficients::gain(1.0),
        "bandpass" if q <= 0.0 => Coefficients::gain(1.0),
        "peaking" if q <= 0.0 => Coefficients::gain(amplitude * amplitude),
        "notch" if q <= 0.0 => Coefficients::gain(0.0),
        _ if q <= 0.0 => Coefficients::gain(-1.0),
        _ => {
            let alpha = sin / (2.0 * q);
            let middle = -2.0 * cos;
            let denominator = [1.0 + alpha, middle, 1.0 - alpha];
            match kind {
                "bandpass" => Coefficients::new([alpha, 0.0, -alpha], denominator),
                "peaking" => Coefficients::new([1.0 + alpha * amplitude, middle, 1.0 - alpha * amplitude], [1.0 + alpha / amplitude, middle, 1.0 - alpha / amplitude]),
                "notch" => Coefficients::new([1.0, middle, 1.0], denominator),
                _ => Coefficients::new([1.0 - alpha, middle, 1.0 + alpha], denominator),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// 期望值取自 Chrome 156：频率 1000 Hz、detune 100、Q 2、gain 6、采样率 44100，在 100、1000、5000 Hz 处的幅度。
    #[test]
    fn biquad_response_matches_chrome() {
        let frequency = 1000.0 / 22050.0 * super::power(2.0, 100.0 / 1200.0);
        for (kind, expected) in [
            ("lowpass", [1.006_091_2, 1.320_059_2, 0.042_488_45]),
            ("highpass", [0.008_929_537, 1.175_550_6, 1.028_604_4]),
            ("bandpass", [0.047_473_103, 0.974_125_74, 0.105_408_445]),
            ("lowshelf", [1.995_145, 1.467_792_2, 1.001_272_8]),
            ("highshelf", [1.000_058_9, 1.359_363_1, 1.992_726_2]),
            ("peaking", [1.001_684_1, 1.921_445, 1.008_312]),
            ("notch", [0.998_872_5, 0.226_006_64, 0.994_429]),
            ("allpass", [1.0, 1.0, 1.0]),
        ] {
            let filter = super::biquad(kind, frequency, 2.0, 6.0);
            for (hertz, expected) in [100.0, 1000.0, 5000.0].into_iter().zip(expected) {
                let (magnitude, _) = filter.response(hertz / 22050.0);
                assert!((magnitude - expected as f32).abs() < 1e-5, "{kind} {hertz}: {magnitude}");
            }
            assert!(filter.response(1.5).0.is_nan());
        }
    }
}
