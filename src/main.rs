use hyprland::data::Monitor;
use hyprland::keyword::Keyword;
use hyprland::shared::HyprDataActive;

fn main() -> hyprland::Result<()> {
    let reserved = Monitor::get_active().unwrap().reserved;
    if reserved.0 == 250 {
        let _ = Keyword::set("monitor", "HDMI-A-1, addreserved, 0, 0, 0, 0");
    } else {
        let _ = Keyword::set("monitor", "HDMI-A-1, addreserved, 0, 0, 250, 250");
    }
    Ok(())
}
