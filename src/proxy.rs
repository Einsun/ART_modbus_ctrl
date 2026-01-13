use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{config::AppConfig, state::SharedRegisters, protocol::*};

pub async fn start_proxy(cfg: AppConfig, regs: SharedRegisters) {
    let listener = TcpListener::bind((
        cfg.network.local_host.as_str(),
        cfg.network.local_port,
    ))
    .await
    .unwrap();

    loop {
        let (local, _) = listener.accept().await.unwrap();
        let cfg = cfg.clone();
        let regs = regs.clone();

        tokio::spawn(async move {
            let remote = TcpStream::connect((
                cfg.network.remote_host.as_str(),
                cfg.network.remote_port,
            ))
            .await
            .unwrap();

            let (lr, lw) = local.into_split();
            let (rr, rw) = remote.into_split();

            let cfg1 = cfg.clone();
            let cfg2 = cfg.clone();
            let regs1 = regs.clone();
            let regs2 = regs.clone();

            let a = tokio::spawn(async move {
                forward(lr, rw, cfg1, regs1).await;
            });

            let b = tokio::spawn(async move {
                forward(rr, lw, cfg2, regs2).await;
            });

            let _ = tokio::join!(a, b);
        });
    }
}

async fn forward(
    mut reader: tokio::net::tcp::OwnedReadHalf,
    mut writer: tokio::net::tcp::OwnedWriteHalf,
    cfg: AppConfig,
    regs: SharedRegisters,
) {
    let mut buf = vec![0u8; cfg.network.buffer_size];

    loop {
        let n = match reader.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        // ---- IP 替换逻辑 ----
        // Python: if len(mutable) >= 15 and mutable[7:11] == b'\x14\x1c\x1b\x06':
        if n >= 15 && &buf[7..11] == b"\x14\x1c\x1b\x06" {
            // 获取本地写端 IP
            if let Ok(addr) = writer.as_ref().peer_addr() {
                if let std::net::IpAddr::V4(v4) = addr.ip() {
                    let ip_bytes = v4.octets();
                    buf[11..15].copy_from_slice(&ip_bytes);
                }
            }
        }
        if n == 27 {
            let mut r = regs.lock().unwrap();
            if r.enable_all {
                for i in 0..8 {
                    let raw = u16::from_be_bytes([buf[11 + i * 2], buf[12 + i * 2]]);
                    r.real[i] = scale_to_real(raw, cfg.registers.min[i], cfg.registers.max[i]);

                    let new_raw = if r.enable[i] {
                        let v = randomize(r.set[i], r.random[i]);
                        let raw = scale_to_raw(v, cfg.registers.min[i], cfg.registers.max[i], r.mult[i]);
                        r.out[i] = scale_to_real(raw, cfg.registers.min[i], cfg.registers.max[i]);
                        r.set[i] += r.add[i];
                        raw
                    } else {
                        raw
                    };

                    buf[11 + i * 2..13 + i * 2].copy_from_slice(&new_raw.to_be_bytes());
                }
            }
        }

        if writer.write_all(&buf[..n]).await.is_err() {
            break;
        }
    }
}
