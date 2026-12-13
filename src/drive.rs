//! Minimal drive-geometry constants required by pure carver/preset/design code.

use crate::media::Media;

pub fn cd_user_offset() -> usize {
    if !cfg!(target_os = "windows") {
        crate::ecma130::MODE2_FORM1_USER_OFFSET
    } else {
        crate::ecma130::MODE1_USER_OFFSET
    }
}

pub fn burner_overhead(media: Media) -> u32 {
    match media {
        Media::Cd if cfg!(target_os = "windows") => 150,
        _ => 0,
    }
}

pub fn image_fits(image: u64, disc: u64) -> Result<(), String> {
    if disc == 0 {
        return Ok(());
    }
    if image > disc {
        return Err(format!("镜像有 {image} 个扇区，光盘只有 {disc} 个，放不下"));
    }
    if image < disc / 100 * 99 {
        return Err(format!(
            "镜像只有 {image} 个扇区，这张盘有 {disc} 个：镜像是按别的光盘生成的，请重新生成"
        ));
    }
    Ok(())
}
