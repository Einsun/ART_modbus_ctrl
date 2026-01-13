use eframe::egui;
use crate::state::SharedRegisters;

pub struct App {
    regs: SharedRegisters,
}

impl App {
    pub fn new(regs: SharedRegisters) -> Self {
        Self { regs }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let mut r = self.regs.lock().unwrap();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("寄存器控制与显示");
            ui.add_space(10.0);

            // ===== 全局启用 =====
            ui.checkbox(&mut r.enable_all, "启用数据修改");
            ui.separator();

            // ===== 表格 =====
            egui::Grid::new("register_table")
                .striped(true)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    // 表头（对应 Tk 的 row=0）
                    ui.label("名称");
                    ui.label("值");
                    ui.label("随机幅度");
                    ui.label("累加步长");
                    ui.label("倍率");
                    ui.label("实际值");
                    ui.label("输出值");
                    ui.label("启用通道");
                    ui.end_row();

                    // 8 个寄存器
                    for i in 0..8 {
                        ui.label(&r.names[i]);

                        ui.add(
                            egui::DragValue::new(&mut r.set[i])
                                .speed(0.1)
                                .fixed_decimals(2),
                        );

                        ui.add(
                            egui::DragValue::new(&mut r.random[i])
                                .speed(0.1)
                                .fixed_decimals(2),
                        );

                        ui.add(
                            egui::DragValue::new(&mut r.add[i])
                                .speed(0.1)
                                .fixed_decimals(2),
                        );

                        ui.add(
                            egui::DragValue::new(&mut r.mult[i])
                                .speed(0.1)
                                .fixed_decimals(2),
                        );

                        ui.label(format!("{:.2} {}", r.real[i], r.units[i]));
                        ui.label(format!("{:.2} {}", r.out[i], r.units[i]));

                        ui.checkbox(&mut r.enable[i], "");
                        ui.end_row();
                    }
                });
        });

        // ===== 定时刷新（对应 root.after(500)）=====
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }
}
