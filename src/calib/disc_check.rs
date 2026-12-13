//! Geometry specification check for disc presets (no hardware I/O).

use crate::media::Media;
use crate::preset::DiscGeometryPreset;

fn dvd_outer_range_mm(total_sectors: u32) -> (f64, f64) {
    let s = Media::Dvd.ladder();
    let bits = total_sectors as f64 * Media::Dvd.sector_bits() as f64;
    let nominal = (s.nominal_ri_mm.powi(2)
        + bits * Media::Dvd.bit_mm() * s.nominal_pitch_mm / std::f64::consts::PI)
        .sqrt();
    (((nominal - 0.8) * 10.0).floor() / 10.0, ((nominal + 0.8) * 10.0).ceil() / 10.0)
}

pub fn spec_problem(p: &DiscGeometryPreset) -> Option<String> {
    out_of_spec(p).map(|why| format!("测出的{why}，测量可能出错了。请重新测量这张盘"))
}

pub fn out_of_spec(p: &DiscGeometryPreset) -> Option<String> {
    let [pitch, inner] = p.media.spec();
    let mut checks = vec![
        ("轨距", p.base_pitch_um, pitch.0, pitch.1, "µm"),
        ("内圈半径", p.inner_radius_mm, inner.0, inner.1, "mm"),
    ];
    if p.media == Media::Dvd {
        let (lo, hi) = dvd_outer_range_mm(p.total_sectors);
        checks.push(("外圈半径", p.outer_radius_mm, lo, hi, "mm"));
    }
    let family = p.media.name();
    checks
        .iter()
        .find(|(_, v, lo, hi, _)| !(lo..=hi).contains(&v))
        .map(|(name, v, lo, hi, unit)| {
            format!("{name}是 {v:.4} {unit}，超出 {family} 的范围（{lo}–{hi} {unit}）")
        })
}
