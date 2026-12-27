use base64::Engine;
use discratcher_holo_solver::carver::Tone;
use discratcher_holo_solver::holo::{advisor, data_area, design, flat::Flat, model3d, turntable};
use discratcher_holo_solver::preset::DiscGeometryPreset;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RpcRequest {
    id: Value,
    op: String,
    #[serde(default)]
    params: Value,
}

#[derive(Serialize)]
struct RpcResponse {
    id: Value,
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FlatTone {
    servo_safe_dither: bool,
    max_dark_duty_cycle: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BuildIsoRequest {
    scene: model3d::Scene,
    options: turntable::Options,
    preset: DiscGeometryPreset,
    tone: FlatTone,
    output_iso_path: String,
    #[serde(default)]
    disc_image: Option<u32>,
}

struct WorkerCache {
    last: Option<(String, turntable::Solution)>,
}

impl WorkerCache {
    fn new() -> Self {
        Self { last: None }
    }

    fn solve(
        &mut self,
        scene: &model3d::Scene,
        options: &turntable::Options,
        preset: &DiscGeometryPreset,
    ) -> Result<turntable::Solution, String> {
        // A cache hit here bypasses the per-asset modification checks in the solver.
        let modified: Vec<_> = scene
            .paths()
            .map(|path| std::fs::metadata(path).and_then(|m| m.modified()).ok())
            .collect();
        let key = serde_json::to_string(&(scene, options, preset, modified)).map_err(|e| e.to_string())?;
        if let Some((k, v)) = self.last.as_ref() {
            if *k == key {
                return Ok(v.clone());
            }
        }
        let shared = design::codebook_for(scene, preset.channel_bit_length_nm * 1e-3);
        let planned = data_area::plan_scene(scene, preset, preset.image_sectors(None))
            .ok()
            .flatten();
        let drawn = data_area::picture_preset(preset, planned.as_ref());
        let sol = turntable::solve(scene, options, &shared.0, &shared.1, &drawn)?;
        self.last = Some((key, sol.clone()));
        Ok(sol)
    }
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn apply_scene_view_opts(opts: &mut turntable::Options, scene: &model3d::Scene) {
    if let Some(d) = scene.distance_mm {
        opts.distance_mm = d;
    }
    if let Some(eo) = scene.eye_offset_mm {
        opts.eye_offset_mm = eo;
    }
}

fn dispatch_rpc(cache: &mut WorkerCache, op: &str, params: Value) -> Result<(Value, bool), String> {
    match op {
        "ping" => Ok((json!({ "ok": true }), false)),
        "shutdown" => Ok((Value::Null, true)),
        "prepare" => {
            let bit_nm = params
                .get("preset")
                .and_then(|p| p.get("channelBitLengthNm"))
                .and_then(Value::as_f64)
                .or_else(|| params.get("channelBitLengthNm").and_then(Value::as_f64))
                .ok_or("missing preset.channelBitLengthNm or channelBitLengthNm")?;
            let bit_um = bit_nm * 1e-3;
            design::shared_codebook(bit_um);
            design::carve_looks(bit_um);
            Ok((json!({ "ok": true }), false))
        }
        "responseTables" => {
            let preset: DiscGeometryPreset = serde_json::from_value(
                params.get("preset").cloned().ok_or("missing preset")?,
            )
            .map_err(|e| format!("invalid preset: {e}"))?;
            let dz = params
                .get("deadZoneCarriers")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let bit_um = preset.channel_bit_length_nm * 1e-3;
            let shared = if dz {
                design::dead_zone_codebook(bit_um)
            } else {
                design::shared_codebook(bit_um)
            };
            let carve = design::carve_looks(bit_um);
            let bytes = turntable::response_tables(&shared.1, &carve, preset.base_pitch_um);
            Ok((json!({ "bytesBase64": b64(&bytes) }), false))
        }
        "loadMesh" => {
            let path = params
                .get("path")
                .and_then(Value::as_str)
                .ok_or("missing path")?;
            let mesh = model3d::load_mesh_or_builtin(path)?;
            let bytes = model3d::mesh_to_display_bytes(&mesh)?;
            Ok((json!({ "bytesBase64": b64(&bytes) }), false))
        }
        "solveWeights" => {
            let scene: model3d::Scene = serde_json::from_value(
                params.get("scene").cloned().ok_or("missing scene")?,
            )
            .map_err(|e| format!("invalid scene: {e}"))?;
            let options: turntable::Options = serde_json::from_value(
                params.get("options").cloned().ok_or("missing options")?,
            )
            .map_err(|e| format!("invalid options: {e}"))?;
            let preset: DiscGeometryPreset = serde_json::from_value(
                params.get("preset").cloned().ok_or("missing preset")?,
            )
            .map_err(|e| format!("invalid preset: {e}"))?;
            let tone: FlatTone = serde_json::from_value(
                params.get("tone").cloned().ok_or("missing tone")?,
            )
            .map_err(|e| format!("invalid tone: {e}"))?;
            let s = cache.solve(&scene, &options, &preset)?;
            let flat = if s.flat.pictures.is_empty() {
                vec![]
            } else {
                let t = Tone::from_duty(tone.servo_safe_dither, tone.max_dark_duty_cycle);
                Flat::load(s.flat.clone(), &scene, Some(1024))?.preview_layer(t)
            };
            let bytes = turntable::weight_layers(&s.solved, &flat);
            Ok((json!({ "bytesBase64": b64(&bytes) }), false))
        }
        "referenceDvdPreset" => {
            let size_cm = params
                .get("discSizeCm")
                .and_then(Value::as_u64)
                .map(|n| if n == 8 { 8 } else { 12 })
                .unwrap_or(12);
            let preset = advisor::reference_dvd_preset(size_cm);
            Ok((serde_json::to_value(preset).map_err(|e| e.to_string())?, false))
        }
        "advise" => {
            let scene: Option<model3d::Scene> = match params.get("scene") {
                Some(v) if !v.is_null() => Some(
                    serde_json::from_value(v.clone())
                        .map_err(|e| format!("invalid scene: {e}"))?,
                ),
                _ => None,
            };
            let preset: DiscGeometryPreset = serde_json::from_value(
                params.get("preset").cloned().ok_or("missing preset")?,
            )
            .map_err(|e| format!("invalid preset: {e}"))?;
            let lamp_mm: [f64; 3] = params
                .get("lampMm")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .or_else(|| scene.as_ref().and_then(|s| s.lamp_mm))
                .unwrap_or(turntable::LAMP_MM);
            let distance_mm = params
                .get("distanceMm")
                .and_then(Value::as_f64)
                .or_else(|| scene.as_ref().and_then(|s| s.distance_mm))
                .unwrap_or(design::DEFAULT_DISTANCE_MM);
            let goal = params.get("goal").and_then(Value::as_str);
            let view_count = params
                .get("viewCount")
                .and_then(Value::as_u64)
                .map(|n| n as usize);
            let frame_count = params
                .get("frameCount")
                .and_then(Value::as_u64)
                .map(|n| n as usize);
            let report = advisor::analyze_scene_optics(
                scene.as_ref(),
                &preset,
                lamp_mm,
                distance_mm,
                goal,
                view_count,
                frame_count,
            );
            Ok((serde_json::to_value(report).map_err(|e| e.to_string())?, false))
        }
        "renderPreview" => {
            let scene: model3d::Scene = serde_json::from_value(
                params.get("scene").cloned().ok_or("missing scene")?,
            )
            .map_err(|e| format!("invalid scene: {e}"))?;
            let mut opts: turntable::Options = params
                .get("options")
                .cloned()
                .map(serde_json::from_value)
                .transpose()
                .map_err(|e| format!("invalid options: {e}"))?
                .unwrap_or_default();
            apply_scene_view_opts(&mut opts, &scene);
            if let Some(eo) = params
                .get("eyeOffsetMm")
                .and_then(|v| serde_json::from_value::<[f64; 2]>(v.clone()).ok())
            {
                opts.eye_offset_mm = eo;
            }
            let preset: DiscGeometryPreset = serde_json::from_value(
                params.get("preset").cloned().ok_or("missing preset")?,
            )
            .map_err(|e| format!("invalid preset: {e}"))?;

            let sol = cache.solve(&scene, &opts, &preset)?;
            let shared = design::codebook_for(&scene, preset.channel_bit_length_nm * 1e-3);
            let planned = data_area::plan_scene(&scene, &preset, preset.image_sectors(None))
                .ok()
                .flatten();
            let drawn = data_area::picture_preset(&preset, planned.as_ref());
            let lamp_mm = scene.lamp_mm.unwrap_or(turntable::LAMP_MM);
            let turn_deg = params.get("turnDeg").and_then(Value::as_f64).unwrap_or(0.0);
            let tilt_deg = params.get("tiltDeg").and_then(Value::as_f64).unwrap_or(0.0);
            let head_x_mm = params.get("headXMm").and_then(Value::as_f64).unwrap_or(0.0);
            let size = params
                .get("size")
                .and_then(Value::as_u64)
                .map(|n| n as usize)
                .unwrap_or(512);
            let groove = params
                .get("groove")
                .and_then(Value::as_f64)
                .map(|v| v as f32)
                .unwrap_or(0.15);

            let render = advisor::render_solution_preview_png_with_eye(
                &sol.solved,
                &shared.1,
                &drawn,
                lamp_mm,
                opts.distance_mm,
                opts.eye_offset_mm,
                turn_deg,
                tilt_deg,
                head_x_mm,
                size,
                groove,
            )?;

            Ok((
                json!({
                    "width": render.width,
                    "height": render.height,
                    "meanLuma": render.mean_luma,
                    "p95Luma": render.p95_luma,
                    "maxLuma": render.max_luma,
                    "litCoverageRatio": render.lit_coverage_ratio,
                    "clippedRatio": render.clipped_ratio,
                    "pngBase64": b64(&render.png_bytes),
                }),
                false,
            ))
        }
        other => Err(format!("unknown worker op: {other}")),
    }
}

fn run_worker() {
    let mut cache = WorkerCache::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();

    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = match serde_json::from_str::<RpcRequest>(trimmed) {
            Ok(req) => {
                let id = req.id.clone();
                match dispatch_rpc(&mut cache, &req.op, req.params) {
                    Ok((val, should_exit)) => {
                        let r = RpcResponse {
                            id,
                            ok: true,
                            result: Some(val),
                            error: None,
                        };
                        let _ = writeln!(stdout, "{}", serde_json::to_string(&r).unwrap());
                        let _ = stdout.flush();
                        if should_exit {
                            break;
                        }
                        continue;
                    }
                    Err(e) => RpcResponse {
                        id,
                        ok: false,
                        result: None,
                        error: Some(e),
                    },
                }
            }
            Err(e) => RpcResponse {
                id: Value::Null,
                ok: false,
                result: None,
                error: Some(format!("invalid RPC JSON: {e}")),
            },
        };
        let _ = writeln!(stdout, "{}", serde_json::to_string(&resp).unwrap());
        let _ = stdout.flush();
    }
}

fn spawn_cancel_listener(cancel: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if trimmed.eq_ignore_ascii_case("cancel") || trimmed.contains("\"cancel\"") {
                cancel.store(true, Ordering::Relaxed);
                break;
            }
        }
    });
}

fn run_build_iso(args: &[String]) -> Result<(), String> {
    let mut req_path: Option<String> = None;
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--request" => {
                i += 1;
                req_path = args.get(i).cloned();
            }
            other => return Err(format!("unknown argument for build-iso: {other}")),
        }
        i += 1;
    }

    let raw = if let Some(path) = req_path {
        std::fs::read_to_string(Path::new(&path))
            .map_err(|e| format!("failed to read request file '{path}': {e}"))?
    } else {
        let mut buf = String::new();
        io::Read::read_to_string(&mut io::stdin(), &mut buf)
            .map_err(|e| format!("failed to read request from stdin: {e}"))?;
        buf
    };

    let req: BuildIsoRequest =
        serde_json::from_str(&raw).map_err(|e| format!("invalid build-iso request: {e}"))?;

    let cancel = Arc::new(AtomicBool::new(false));
    if args.iter().any(|a| a == "--request") {
        spawn_cancel_listener(cancel.clone());
    }

    let mut cache = WorkerCache::new();
    let sol = cache.solve(&req.scene, &req.options, &req.preset)?;
    let shared = design::codebook_for(&req.scene, req.preset.channel_bit_length_nm * 1e-3);
    let image_sectors = req.preset.image_sectors(req.disc_image);
    let flat = if sol.flat.pictures.is_empty() {
        None
    } else {
        Some(Flat::load(sol.flat.clone(), &req.scene, None)?)
    };
    let tone = Tone::from_duty(req.tone.servo_safe_dither, req.tone.max_dark_duty_cycle);
    let data = data_area::plan_scene(&req.scene, &req.preset, image_sectors)?;

    let summary = design::build_iso(
        &req.preset,
        image_sectors,
        &shared.0,
        &sol.solved,
        flat.as_ref().map(|f| (f, tone)),
        data.as_ref(),
        &req.output_iso_path,
        &cancel,
        &|p| {
            let ev = json!({
                "type": "progress",
                "percent": p.percent,
                "mbPerS": p.mb_per_s,
                "maxSectorDarkRatio": p.max_sector_dark_ratio,
            });
            let mut out = io::stdout().lock();
            let _ = writeln!(out, "{ev}");
            let _ = out.flush();
        },
    )?;

    let done = json!({
        "type": "done",
        "summary": summary,
    });
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{done}");
    let _ = out.flush();
    Ok(())
}

fn status_json() -> Value {
    json!({
        "ok": true,
        "ready": true,
        "addonInstalled": true,
        "detail": "Holo Solver Optical Engine ready (H1-H2 hogels, radial strips, sectors, enhanced colour, dead-zone fill, advisor, preview, colored 3D mesh)",
        "detailZh": "全息光学求解引擎已就绪（H1-H2 方块阵列、同心圆环、扇区分帧、增强彩色求解、盲区填充、光学顾问与彩色网格）",
        "summary": "Holo Solver Optical Engine (H1-H2 hogels, radial strips, sectors, enhanced colour, dead-zone fill, advisor, preview, colored 3D mesh)",
        "version": env!("CARGO_PKG_VERSION"),
        "features": [
            "holoSolver",
            "meshLoader",
            "advisor",
            "renderPreview",
            "uiPanels"
        ]
    })
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let sub = args.get(1).map(|s| s.as_str()).unwrap_or("status");
    match sub {
        "status" => println!("{}", status_json()),
        "worker" => run_worker(),
        "build-iso" => {
            if let Err(e) = run_build_iso(&args) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_payload_reports_ready_and_features() {
        let s = status_json();
        assert_eq!(s["ready"], true);
        let feats = s["features"].as_array().unwrap();
        assert!(feats.iter().any(|v| v == "holoSolver"));
        assert!(feats.iter().any(|v| v == "uiPanels"));
    }

    #[test]
    fn worker_dispatches_reference_preset_load_mesh_and_advise() {
        let mut cache = WorkerCache::new();
        let (preset_val, exit) =
            dispatch_rpc(&mut cache, "referenceDvdPreset", json!({ "discSizeCm": 12 })).unwrap();
        assert!(!exit);
        assert!(preset_val["outerRadiusMm"].as_f64().unwrap() > 50.0);

        let (mesh_val, exit) =
            dispatch_rpc(&mut cache, "loadMesh", json!({ "path": "builtin:star" })).unwrap();
        assert!(!exit);
        let b64_str = mesh_val["bytesBase64"].as_str().unwrap();
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(b64_str)
            .unwrap();
        assert!(decoded.len() > 24);

        let (adv_val, _) =
            dispatch_rpc(&mut cache, "advise", json!({ "preset": preset_val, "goal": "animation" }))
                .unwrap();
        assert!(adv_val["disc"].is_object() && adv_val["recommended"].is_object());
    }

    #[test]
    fn worker_rejects_unknown_op_and_handles_shutdown() {
        let mut cache = WorkerCache::new();
        assert!(dispatch_rpc(&mut cache, "nonexistentOp", json!({})).is_err());
        let (_, exit) = dispatch_rpc(&mut cache, "shutdown", json!({})).unwrap();
        assert!(exit);
    }

    #[test]
    fn worker_cache_reloads_an_edited_model() {
        use std::fs;
        use std::io::Write;
        use std::time::Duration;

        let path = std::env::temp_dir().join(format!("discratcher-plugin-model-{}.obj", std::process::id()));
        let _ = fs::remove_file(&path);
        let scene: model3d::Scene = serde_json::from_value(json!({
            "version": 3,
            "positions": [{
                "id": "p",
                "phiDeg": 0,
                "items": [{
                    "kind": "model",
                    "id": "m",
                    "name": "m",
                    "path": path,
                    "positionMm": [0, 40, 0],
                    "rotationDeg": [0, 0, 0],
                    "scaleMm": 20
                }]
            }]
        }))
        .unwrap();
        let opts = turntable::Options { grid: 64, ..Default::default() };
        let preset = discratcher_holo_solver::preset::reference_preset();
        let mut cache = WorkerCache::new();

        let mut file = fs::File::create(&path).unwrap();
        file.write_all(b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n").unwrap();
        drop(file);
        let first = cache.solve(&scene, &opts, &preset).unwrap().solved;

        let modified = fs::metadata(&path).unwrap().modified().unwrap();
        fs::write(&path, "v 0 0 0\nv 1 0 0\nv 1 1 0\nf 1 2 3\n").unwrap();
        // Make the edit visible even on filesystems with coarse timestamps.
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(modified + Duration::from_secs(4)).unwrap();
        drop(file);
        let edited = cache.solve(&scene, &opts, &preset).unwrap().solved;

        let _ = fs::remove_file(&path);
        assert!(first.weights != edited.weights);
    }
}
