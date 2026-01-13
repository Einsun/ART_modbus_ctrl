#![windows_subsystem = "windows"]   //< Windows 系统下隐藏控制台窗口
//! MIT License
//! Copyright (c) 2026 EINSUN
//! 程序入口文件
//! 主要职责：
//! - 初始化配置与运行时状态
//! - 启动网络代理后台任务
//! - 创建并运行 GUI 窗口
//! - 提供中文字体支持
//! - 加载窗口图标
//! - 使用 tokio 异步运行时
//! - 使用 eframe / egui GUI 框架
//! - 模块划分见各个 mod 声明
//! - 作者：EINSUN
//! - 日期：2026-01-13
//! - 版本：v1.0.0
//! - 主页：https://user.qzone.qq.com/917703403/
// ================= 模块声明 =================
// 告诉 Rust：这些模块在当前 crate 中存在
// 对应文件：config.rs / state.rs / protocol.rs / proxy.rs / gui.rs
mod config;
mod state;
mod protocol;
mod proxy;
mod gui;

// ================= 标准库与依赖导入 =================
use std::sync::{Arc, Mutex}; // 线程安全的共享所有权 + 互斥锁
// use std::fs;                 // 文件系统操作
use state::Registers;        // 运行时寄存器状态
use eframe::egui;                       // egui GUI 框架
use egui::IconData;                     // 图标数据结构

// ================= 中文字体初始化函数 =================
// egui 默认不支持中文，必须手动加载支持 CJK 的字体
fn setup_fonts(ctx: &egui::Context) {
    // 引入 egui 字体相关类型
    use egui::{FontData, FontDefinitions, FontFamily};

    // 创建默认字体定义（包含默认英文字体）
    let mut fonts = FontDefinitions::default();

    // -------- 加载中文字体 --------
    // include_bytes! 会在【编译期】把字体文件嵌入到 exe 中
    // 发布程序时不需要额外携带 ttf 文件
    fonts.font_data.insert(
        "chinese".to_owned(), // 字体名称（key）
        FontData::from_static(include_bytes!(
            "../assets/fonts/SimHei.ttf" // 黑体，支持中文
        )),
    );

    // -------- 设置为默认 UI 字体 --------
    // Proportional：普通 UI 文本（label / button / checkbox）
    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, "chinese".to_owned()); // 插入到最前，优先级最高

    // -------- 设置为默认等宽字体 --------
    // Monospace：数值、表格、调试文本
    fonts
        .families
        .get_mut(&FontFamily::Monospace)
        .unwrap()
        .insert(0, "chinese".to_owned());

    // 将字体设置应用到 egui 上下文
    ctx.set_fonts(fonts);
}


// ================= 图标加载函数 =================
// 从 PNG 文件加载图标
fn load_icon() -> IconData {
    // 读取 PNG 文件
    // include_bytes! 会把文件内容编译到 exe 内
    let bytes = include_bytes!("../assets/favicon.ico");
    let image = image::load_from_memory(bytes).expect("解析图标失败").into_rgba8();
    let (width, height) = image.dimensions();

    IconData {
        rgba: image.into_raw(),
        width: width as u32,
        height: height as u32,
    }
}

// ================= 程序入口 =================
// 使用 tokio 运行时：
// - GUI 运行在主线程
// - 网络代理使用异步任务
#[tokio::main]
async fn main() {
    // -------- 1. 读取配置文件 --------
    // config.ini 位于 exe 同目录
    // 不存在则自动创建默认配置
    let cfg = config::AppConfig::load("config.ini");

    // -------- 2. 从配置创建运行时寄存器状态 --------
    // Registers::from_config：把静态配置转为可变运行状态
    // Arc：多线程共享
    // Mutex：保证并发安全
    let regs = Arc::new(Mutex::new(
        Registers::from_config(&cfg.registers)
    ));

    // -------- 3. 启动网络代理（后台任务） --------
    // clone 是必须的：
    // - tokio::spawn 要求 'static 生命周期
    // - Arc / Config 都是轻量 clone
    let proxy_cfg = cfg.clone();
    let proxy_regs = regs.clone();

    // 启动异步任务，不阻塞 GUI
    tokio::spawn(async move {
        // 网络通信 / 协议解析 / 写入寄存器
        proxy::start_proxy(proxy_cfg, proxy_regs).await;
    });

    // -------- 4. 创建 GUI 窗口配置 --------
    // let native = eframe::NativeOptions::default();
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("寄存器控制与显示")
            .with_inner_size([500.0, 300.0])
            .with_icon(load_icon()) // 设置窗口图标
            .with_resizable(true),
        ..Default::default()
    };

    // -------- 5. 启动 egui 桌面程序 --------
    eframe::run_native(
        "寄存器控制与显示", // 窗口标题（支持中文）
        native,
        Box::new(|cc| {
            // 在 App 创建前初始化字体（非常重要）
            setup_fonts(&cc.egui_ctx);

            // 创建 GUI 应用实例
            // 返回 Box<dyn eframe::App>
            Box::new(gui::App::new(regs))
        }),
    )
    .unwrap(); // GUI 启动失败直接 panic（桌面程序可接受）
}
