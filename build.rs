fn main() {
    // 只在 Windows 下生效
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/favicon.ico"); // 设置 exe 图标
        res.compile().expect("图标编译失败");
    }
}
