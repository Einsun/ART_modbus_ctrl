use rand::Rng;

pub fn scale_to_real(raw: u16, min: f64, max: f64) -> f64 {
    raw as f64 / 65535.0 * (max - min) + min
}

pub fn scale_to_raw(val: f64, min: f64, max: f64, mult: f64) -> u16 {
    let mut v = (val - min) / (max - min) * 65535.0 * mult;
    v = v.clamp(0.0, 65535.0);
    v as u16
}

pub fn randomize(base: f64, amp: f64) -> f64 {
    base + rand::thread_rng().gen::<f64>() * amp
}
