use clipboard::{ClipboardContext, ClipboardProvider};
use commander;
use context_reg;
use std::env;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = commander::Commander::new()
    .option("-r, --register", "注册右键菜单", Some(false))
    .parse_env_or_exit();

    let is_reg = cmd.get("r").unwrap();
    if is_reg {
        let cur_path = env::current_exe().unwrap();
        let cmd_path = cur_path.to_string_lossy();
        let context_text = "复制路径";
        context_reg::reg_file_command(&"CopyCurPath", &cmd_path, context_text);
        context_reg::reg_dir_command(&"CopyCurPath", &cmd_path, context_text);
        context_reg::reg_bg_command(&"CopyCurPath", &cmd_path, context_text);
        return  Ok(());
    }

    let copy_str = cmd.get_all_args().get(0).unwrap().to_string();
    
    // 创建剪贴板上下文
    let mut ctx: ClipboardContext = ClipboardProvider::new()?;
    
    // 复制文本到剪贴板
    ctx.set_contents(copy_str)?;
    
    
    Ok(())
}