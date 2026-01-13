use configparser::ini::Ini;
use std::path:: PathBuf;

#[derive(Clone)]
pub struct NetworkConfig {
    pub remote_host: String,
    pub remote_port: u16,
    pub local_host: String,
    pub local_port: u16,
    pub buffer_size: usize,
}

#[derive(Clone)]
pub struct RegisterConfig {
    pub names: Vec<String>,
    pub min: Vec<f64>,
    pub max: Vec<f64>,
    pub units: Vec<String>,
}

#[derive(Clone)]
pub struct AppConfig {
    pub network: NetworkConfig,
    pub registers: RegisterConfig,
}

impl AppConfig {
    pub fn load(filename: &str) -> Self {
        let mut ini = Ini::new();


        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));
        let cfg_path = exe_dir.join(filename);

        if cfg_path.exists() {
            ini.load(&cfg_path).expect("读取 config.ini 失败");
        } else {
            ini.set("NETWORK", "REMOTE_HOST", Some("192.168.1.220".into()));
            ini.set("NETWORK", "REMOTE_PORT", Some("502".into()));
            ini.set("NETWORK", "LOCAL_HOST", Some("0.0.0.0".into()));
            ini.set("NETWORK", "LOCAL_PORT", Some("5502".into()));
            ini.set("NETWORK", "BUFFER_SIZE", Some("4096".into()));
            ini.set("REGISTERS", "names", Some("传感器1,传感器2,传感器3,传感器4,传感器5,传感器6,传感器7,传感器8".into()));
            ini.set("REGISTERS", "min_values", Some("0,0,0,0,0,0,0,0".into()));
            ini.set("REGISTERS", "max_values", Some("100,100,100,100,100,100,100,100".into()));
            ini.set("REGISTERS", "units", Some("单位,单位,单位,单位,单位,单位,单位,单位".into()));

            ini.write(&cfg_path).unwrap();
        }

        let parse_f64 = |s: &str| {
            s.split(',')
                .map(|v| v.parse::<f64>().unwrap())
                .collect::<Vec<_>>()
        };

        AppConfig {
            network: NetworkConfig {
                remote_host: ini
                    .get("NETWORK", "REMOTE_HOST")
                    .expect("REMOTE_HOST missing"),

                remote_port: {
                    let v: u64 = ini
                        .getuint("NETWORK", "REMOTE_PORT")
                        .expect("REMOTE_PORT missing")
                        .expect("REMOTE_PORT not a valid number");
                    u16::try_from(v).expect("REMOTE_PORT out of range")
                },

                local_host: ini
                    .get("NETWORK", "LOCAL_HOST")
                    .expect("LOCAL_HOST missing"),

                local_port: {
                    let v: u64 = ini
                        .getuint("NETWORK", "LOCAL_PORT")
                        .expect("LOCAL_PORT missing")
                        .expect("LOCAL_PORT not a valid number");
                    u16::try_from(v).expect("LOCAL_PORT out of range")
                },

                buffer_size: {
                    let v: u64 = ini
                        .getuint("NETWORK", "BUFFER_SIZE")
                        .expect("BUFFER_SIZE missing")
                        .expect("BUFFER_SIZE not a valid number");
                    usize::try_from(v).expect("BUFFER_SIZE out of range")
                },
            },

            registers: RegisterConfig {
                names: ini
                    .get("REGISTERS", "names")
                    .unwrap()
                    .split(',')
                    .map(|s| s.to_string())
                    .collect(),
                min: parse_f64(&ini.get("REGISTERS", "min_values").unwrap()),
                max: parse_f64(&ini.get("REGISTERS", "max_values").unwrap()),
                units: ini
                    .get("REGISTERS", "units")
                    .unwrap()
                    .split(',')
                    .map(|s| s.to_string())
                    .collect(),
            },
        }
    }
}
