use std::sync::{Arc, Mutex};
use std::array;
use crate::config::RegisterConfig;

#[derive(Clone)]
pub struct Registers {
    pub names: [String; 8],
    pub units: [String; 8],
    pub real: [f64; 8],
    pub out: [f64; 8],
    pub set: [f64; 8],
    pub random: [f64; 8],
    pub add: [f64; 8],
    pub mult: [f64; 8],
    pub enable: [bool; 8],
    pub enable_all: bool,
}

impl Default for Registers {
    fn default() -> Self {
        Self {
            names: array::from_fn(|i| format!("Sensor{}", i)),
            units: array::from_fn(|_| "abc".to_string()),
            real: [0.0; 8],
            out: [0.0; 8],
            set: [0.0; 8],
            random: [0.0; 8],
            add: [0.0; 8],
            mult: [1.0; 8],
            enable: [false; 8],
            enable_all: false,
        }
    }
}

impl Registers {
    /// ⭐ 从 config.ini 构造寄存器（关键函数）
    pub fn from_config(cfg: &RegisterConfig) -> Self {
        let mut r = Registers::default();

        for i in 0..8 {
            if let Some(name) = cfg.names.get(i) {
                r.names[i] = name.clone();
            }
            if let Some(unit) = cfg.units.get(i) {
                r.units[i] = unit.clone();
            }
        }

        r
    }
}
pub type SharedRegisters = Arc<Mutex<Registers>>;
