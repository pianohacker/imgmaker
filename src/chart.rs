use std::{
    borrow::Borrow,
    cell::{Cell, RefCell},
    collections::HashMap,
    f64::consts::PI,
    ffi::{CStr, CString, OsStr},
    iter,
    mem::MaybeUninit,
    ops::Deref,
    rc::Rc,
    sync::Mutex,
    time::Instant,
};

use anyhow::anyhow;
use cairo::{freetype::Face, FontFace};
use chrono::{Local, TimeZone, Timelike};
use encoding_rs::UTF_16BE;

use crate::{
    weather::{OwmOneCallHour, OwmOneCallPrecip},
    AHResult,
};

#[derive(Debug, Copy, Clone, PartialEq)]
enum Constraint {
    Fixed(f64),
    Grow(f64),
}

#[derive(Debug, Copy, Clone, Default, PartialEq)]
struct Region {
    at: f64,
    size: f64,
}

impl Region {
    fn start(&self) -> f64 {
        self.at
    }

    fn middle(&self) -> f64 {
        self.at + self.size / 2.
    }

    fn end(&self) -> f64 {
        self.at + self.size
    }
}

fn resolve_in<const N: usize>(
    container: Region,
    constraints: [Constraint; N],
) -> AHResult<[Region; N]> {
    use Constraint::*;

    let mut result = Vec::new();

    let mut at = container.start();

    let avail_size = container.size
        - constraints
            .iter()
            .filter_map(|c| match c {
                Fixed(w) => Some(w),
                _ => None,
            })
            .sum::<f64>();

    if avail_size < 0. {
        return Err(anyhow!(
            "could not fit all items, used {} of {}",
            container.size - avail_size,
            container.size
        ));
    }

    let total_grow_weight: f64 = constraints
        .iter()
        .filter_map(|c| match c {
            Grow(f) => Some(f),
            _ => None,
        })
        .sum();

    for constraint in constraints {
        let size = match constraint {
            Fixed(w) => w,
            Grow(f) => avail_size * f / total_grow_weight,
        };

        result.push(Region { at, size });

        at += size;
    }

    Ok(result.try_into().unwrap())
}

fn resolve<const N: usize>(total_size: f64, constraints: [Constraint; N]) -> AHResult<[Region; N]> {
    resolve_in(
        Region {
            at: 0.,
            size: total_size,
        },
        constraints,
    )
}

fn encode_truecolor_png(
    width: usize,
    height: usize,
    xrgb_data: impl Deref<Target = [u8]>,
) -> AHResult<Vec<u8>> {
    let mut result = Vec::new();

    let rgb_data: Vec<_> = (*xrgb_data)
        .chunks_exact(4)
        .map(|px| [px[2], px[1], px[0]])
        .flatten()
        .collect();

    {
        let mut encoder = png::Encoder::new(&mut result, width as u32, height as u32);

        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);

        let mut header = encoder.write_header()?;

        header.write_image_data(rgb_data.as_slice())?;
    }

    Ok(result)
}

fn encode_indexed_png(
    width: usize,
    height: usize,
    num_colors: usize,
    indexed_gamma: Option<f64>,
    xrgb_data: impl Deref<Target = [u8]>,
) -> AHResult<Vec<u8>> {
    let mut result = Vec::new();

    let indexed_gamma = indexed_gamma.unwrap_or(1.);
    let palette_levels: Vec<_> = (0..num_colors)
        .map(|i| ((i as f64 / (num_colors - 1) as f64).powf(indexed_gamma) * 255.).round() as u8)
        .collect();
    // let palette_levels: [u8; 4] = [0, 3, 48, 255];

    let indexed_data: Vec<_> = (*xrgb_data)
        .chunks_exact(4)
        .map(|px| {
            let x = px[0];

            palette_levels
                .iter()
                .enumerate()
                .min_by_key(|(_, l)| l.abs_diff(x))
                .unwrap()
                .0 as u8
        })
        .collect();

    {
        let mut encoder = png::Encoder::new(&mut result, width as u32, height as u32);

        encoder.set_color(png::ColorType::Indexed);
        encoder.set_filter(png::FilterType::NoFilter);
        encoder.set_palette(
            palette_levels
                .iter()
                .map(|x| [*x, *x, *x])
                .flatten()
                .collect::<Vec<u8>>(),
        );
        encoder.set_depth(png::BitDepth::Eight);

        let mut header = encoder.write_header()?;

        header.write_image_data(indexed_data.as_slice())?;
    }

    Ok(result)
}

thread_local! {
    static FT_LIB: RefCell<cairo::freetype::Library> = RefCell::new(cairo::freetype::Library::init().unwrap());
}

#[derive(Debug, Clone)]
struct FtVarAxis {
    name: String,

    minimum: u32,
    def: u32,
    maximum: u32,

    tag: u64,
    strid: String,
}

#[derive(Debug, Clone)]
struct FtNamedStyle {
    coords: Vec<u32>,
    strid: String,
    psid: Option<String>,
}

#[derive(Debug, Clone)]
struct FtMmVar {
    axes: Vec<FtVarAxis>,
    named_styles: Vec<FtNamedStyle>,
}

macro_rules! ft_checked {
    ($x:expr, $out:expr) => {{
        let err = $x;

        if err == freetype_sys::FT_Err_Ok {
            freetype::FtResult::Ok($out)
        } else {
            freetype::FtResult::Err(err.into())
        }
    }};

    ($x:expr) => {
        ft_checked!($x, ())
    };
}

fn ft_get_sfnt_name(face: &mut freetype::Face, name_id: u16) -> freetype::FtResult<String> {
    let num_sfnt_names = unsafe { freetype_sys::FT_Get_Sfnt_Name_Count(face.raw_mut()) };

    let sfnt_name = (0..num_sfnt_names)
        .find_map(|i| {
            let result = unsafe {
                let mut sfnt_name: freetype_sys::FT_SfntName = MaybeUninit::zeroed().assume_init();

                ft_checked!(
                    freetype_sys::FT_Get_Sfnt_Name(face.raw_mut(), i, &mut sfnt_name),
                    sfnt_name
                )
            };

            match result {
                Ok(s) if s.name_id == name_id => Some(Ok(s)),
                Ok(_) => None,
                Err(x) => Some(Err(x)),
            }
        })
        .unwrap_or(freetype::FtResult::Err(
            freetype::error::Error::InvalidArgument,
        ))?;

    Ok(UTF_16BE
        .decode_without_bom_handling(unsafe {
            std::slice::from_raw_parts(sfnt_name.string, sfnt_name.string_len as usize)
        })
        .0
        .to_string())
}

fn ft_get_mm_var(face: &mut freetype::Face) -> freetype::FtResult<FtMmVar> {
    let mm_var = unsafe {
        let mut mm_var: *mut freetype_sys::FT_MM_Var =
            MaybeUninit::<*mut freetype_sys::FT_MM_Var>::zeroed().assume_init();

        ft_checked!(
            freetype_sys::FT_Get_MM_Var(face.raw_mut(), &mut mm_var),
            *mm_var
        )
    }?;

    let axes = unsafe {
        std::slice::from_raw_parts(mm_var.axis, mm_var.num_axis as usize)
            .iter()
            .map(|a| {
                Ok(FtVarAxis {
                    name: CStr::from_ptr(a.name).to_str().unwrap().to_string(),

                    minimum: a.minimum as u32,
                    def: a.def as u32,
                    maximum: a.maximum as u32,

                    tag: a.tag,
                    strid: ft_get_sfnt_name(face, a.strid as u16)?,
                })
            })
    }
    .collect::<freetype::FtResult<Vec<_>>>()?;

    let named_styles = unsafe {
        std::slice::from_raw_parts(mm_var.namedstyle, mm_var.num_namedstyles as usize)
            .iter()
            .map(|n| {
                Ok(FtNamedStyle {
                    coords: std::slice::from_raw_parts(n.coords, mm_var.num_axis as usize)
                        .iter()
                        .map(|i| *i as u32)
                        .collect(),

                    strid: ft_get_sfnt_name(face, n.strid as u16)?,
                    psid: if n.psid == 0xFFFF {
                        None
                    } else {
                        Some(ft_get_sfnt_name(face, n.psid as u16)?)
                    },
                })
            })
    }
    .collect::<freetype::FtResult<Vec<_>>>()?;

    Ok(FtMmVar { axes, named_styles })
}

fn ft_set_named_instance(face: &mut freetype::Face, named_style: String) -> freetype::FtResult<()> {
    let FtMmVar { named_styles, .. } = ft_get_mm_var(face)?;

    let instance_index = match named_styles
        .iter()
        .enumerate()
        .find(|(_, n)| n.strid == named_style)
    {
        Some((i, _)) => i,
        None => return freetype::FtResult::Err(freetype::error::Error::InvalidPath),
    };

    unsafe {
        ft_checked!(freetype_sys::FT_Set_Named_Instance(
            face.raw_mut(),
            instance_index as u32 + 1
        ))
    }
}

struct CairoFace {
    face: Face,
    size: f64,
    height: f64,
}

impl CairoFace {
    fn from_bytes(bytes: impl Borrow<[u8]>, size: f64, named_style: String) -> AHResult<Self> {
        FT_LIB.with_borrow(|ft_lib| {
            let bytes = Rc::new(bytes.borrow().into());
            let mut face = ft_lib.new_memory_face(bytes, 0)?;
            face.set_char_size((size as isize) * 64, 0, 72, 0)?;
            ft_set_named_instance(&mut face, named_style)?;

            let metrics = face.size_metrics().unwrap();

            Ok(Self {
                face,
                size,
                height: (metrics.height as f64) / 64.,
            })
        })
    }
}

trait CairoHelpers {
    fn apply_face(&self, face: &CairoFace) -> AHResult<()>;
    fn show_anchored_text(
        &self,
        x: f64,
        y: f64,
        anchor: (f64, f64),
        text: impl AsRef<str>,
    ) -> AHResult<()>;
}

impl CairoHelpers for cairo::Context {
    fn apply_face(&self, face: &CairoFace) -> AHResult<()> {
        self.set_font_face(&FontFace::create_from_ft(&face.face)?);
        self.set_font_size(face.size);
        let mut font_options = cairo::FontOptions::new()?;
        font_options.set_antialias(cairo::Antialias::Gray);
        font_options.set_hint_style(cairo::HintStyle::Full);
        self.set_font_options(&font_options);

        Ok(())
    }

    fn show_anchored_text(
        &self,
        x: f64,
        y: f64,
        anchor: (f64, f64),
        text: impl AsRef<str>,
    ) -> AHResult<()> {
        let extents = self.text_extents(text.as_ref())?;

        self.move_to(
            x - anchor.0 * extents.width(),
            y - anchor.1 * extents.height() - extents.y_bearing(),
        );

        self.show_text(text.as_ref())?;

        Ok(())
    }
}

fn px_center(coord: f64) -> f64 {
    (coord + 0.5).round() - 0.5
}

fn render_graph(
    context: &cairo::Context,
    font: &CairoFace,
    h: Region,
    v: Region,
    hourly: &Vec<OwmOneCallHour>,
) -> AHResult<()> {
    let [_, graph_h, _] = resolve_in(
        h,
        [
            Constraint::Fixed(5.),
            Constraint::Grow(1.),
            Constraint::Fixed(5.),
        ],
    )?;

    let [graph_v, _, labels_v] = resolve_in(
        v,
        [
            Constraint::Grow(1.),
            Constraint::Fixed(5.),
            Constraint::Fixed(font.height),
        ],
    )?;

    let mut hourly = hourly.clone();
    hourly.sort_by(|a, b| a.dt.partial_cmp(&b.dt).unwrap());

    let min_dt = hourly[0].dt;
    let max_dt = hourly[hourly.len() - 1].dt;
    let dt_span = max_dt - min_dt;
    let dt_to_x = |dt: f64| -> f64 { graph_h.start() + (dt - min_dt) / dt_span * graph_h.size };

    let min_temp = hourly
        .iter()
        .map(|h| h.temp.min(h.feels_like))
        .min_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap();

    let max_temp = hourly
        .iter()
        .map(|h| h.temp.max(h.feels_like))
        .max_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap();

    let temp_to_y = |temp: f64| -> f64 {
        graph_v.start() + (graph_v.size) * (1. - (temp - min_temp) / (max_temp - min_temp))
    };

    let boundaries: Vec<_> = hourly
        .iter()
        .enumerate()
        .map(|(i, hour)| (i, Local.timestamp_opt(hour.dt as i64, 0).unwrap(), hour))
        .filter(|(_, dt, _)| dt.hour() % 12 == 0)
        .collect();

    for (_, _, hour) in &boundaries {
        let x = dt_to_x(hour.dt);

        context.set_source_rgb(2. / 3., 2. / 3., 2. / 3.);
        context.set_line_width(1.);

        context.new_path();
        context.move_to(
            px_center(x),
            (temp_to_y(hour.temp).min(temp_to_y(hour.feels_like)) - 5.).max(graph_v.start()),
        );
        context.line_to(
            px_center(x),
            (temp_to_y(hour.temp).max(temp_to_y(hour.feels_like)) + 5.).min(graph_v.end()),
        );
        context.stroke()?;
    }

    context.set_source_rgb(0., 0., 0.);

    context.new_path();
    context.set_line_width(1.5);
    for hour in &hourly {
        context.line_to(dt_to_x(hour.dt), temp_to_y(hour.temp));
    }
    context.stroke()?;

    context.new_path();
    context.set_line_width(1.0);
    for hour in &hourly {
        context.line_to(dt_to_x(hour.dt), temp_to_y(hour.feels_like));
    }
    context.stroke()?;

    context.apply_face(font)?;
    for (_, dt, hour) in &boundaries {
        context.set_source_rgb(0., 0., 0.);
        context.show_anchored_text(
            dt_to_x(hour.dt),
            labels_v.end(),
            (0.5, 1.0),
            format!(
                "{}",
                dt.format(if dt.hour() == 12 { "%H" } else { "%H %a" })
            ),
        )?;
    }

    let day_boundaries: Vec<_> = iter::once(0)
        .chain(
            boundaries
                .into_iter()
                .filter_map(|(i, dt, _)| if dt.hour() == 0 { Some(i) } else { None }),
        )
        .chain(iter::once(hourly.len()))
        .collect();

    let draw_minmax_label = |hour: &OwmOneCallHour, y_offset| -> AHResult<()> {
        let x = dt_to_x(hour.dt);
        let y = temp_to_y(hour.feels_like) + y_offset;

        context.set_source_rgba(1., 1., 1., 0.8);
        context.new_path();
        context.rectangle(x - 7., y - 10., 14., 11.);
        context.fill()?;

        context.set_source_rgb(0., 0., 0.);
        context.show_anchored_text(x, y, (0.5, 1.0), format!("{:.0}", hour.feels_like))?;

        Ok(())
    };

    for window in day_boundaries.windows(2) {
        let start = window[0];
        let end = window[1];

        if (end - start) < 6 {
            continue;
        }

        let has_min_feels_like = hourly[start..end]
            .iter()
            .min_by(|a, b| a.feels_like.partial_cmp(&b.feels_like).unwrap())
            .unwrap();

        let has_max_feels_like = hourly[start..end]
            .iter()
            .max_by(|a, b| a.feels_like.partial_cmp(&b.feels_like).unwrap())
            .unwrap();

        draw_minmax_label(has_min_feels_like, -5.)?;
        draw_minmax_label(has_max_feels_like, 11.)?;
    }

    Ok(())
}

static COMFORTAA_VARIABLE: &[u8] = include_bytes!("fonts/Comfortaa-VariableFont_wght.ttf");
static INTER: &[u8] = include_bytes!("fonts/Inter-VariableFont_slnt,wght.ttf");
static SILKSCREEN: &[u8] = include_bytes!("fonts/Silkscreen-8.bdf");

pub async fn render_to_png(
    width: usize,
    height: usize,
    num_colors: usize,
    extra: &HashMap<String, String>,
) -> AHResult<Vec<u8>> {
    use Constraint::*;

    let weather = crate::weather::fetch().await?;
    // let weather = crate::weather::mock_data();

    let surface = cairo::ImageSurface::create(cairo::Format::Rgb24, width as i32, height as i32)?;

    let tiny_font = CairoFace::from_bytes(INTER, 10., "Bold".to_string())?;

    let normal_font = CairoFace::from_bytes(COMFORTAA_VARIABLE, 16., "SemiBold".to_string())?;

    let large_font = CairoFace::from_bytes(COMFORTAA_VARIABLE, 36., "Regular".to_string())?;

    let device_name = extra.get("device_name");
    let wifi_dbm: Option<isize> = extra.get("wifi_dbm").and_then(|x| x.parse().ok());
    let battery_percent: Option<usize> = extra.get("battery_percent").and_then(|x| x.parse().ok());

    let [_, info_v, _, graph_v, _] = resolve(
        height as f64,
        [
            Fixed(5.),
            Fixed(large_font.height),
            Fixed(5.),
            Grow(1.),
            Fixed(5.),
        ],
    )?;

    let [dt_v, _, precip_v] = resolve_in(info_v, [Grow(1.), Fixed(5.), Grow(1.)])?;

    let [_, inner_h, _] = resolve(width as f64, [Fixed(5.), Grow(1.), Fixed(5.)])?;

    {
        let context = cairo::Context::new(&surface).unwrap();

        #[allow(unused_variables)]
        let dbgdot = |x: f64, y: f64, (r, g, b): (f64, f64, f64)| {
            context.save().unwrap();
            context.set_source_rgb(r, g, b);
            context.new_path();
            context.arc(x + 0.5, y + 0.5, 0.5, 0., 2. * PI);
            context.fill().unwrap();
            context.restore().unwrap();
        };

        context.set_source_rgb(1., 1., 1.);
        context.paint()?;

        context.set_source_rgb(0., 0., 0.);

        let now = Local.timestamp_opt(weather.current.dt as i64, 0).unwrap();

        context.apply_face(&large_font)?;
        context.show_anchored_text(
            inner_h.start(),
            info_v.middle(),
            (0., 0.5),
            &format!(
                "{:.0}°, ~{:.0}°",
                weather.current.temp, weather.current.feels_like
            ),
        )?;

        context.apply_face(&normal_font)?;
        context.show_anchored_text(
            inner_h.end(),
            dt_v.start(),
            (1.0, 0.0),
            &format!(
                "{}{}",
                now.format("%H:%M"),
                battery_percent.map_or("".to_string(), |b| format!(", {}%", b))
            ),
        )?;

        let precip_label = match weather.hourly[0] {
            OwmOneCallHour {
                snow: Some(OwmOneCallPrecip { one_hour: snow_mm }),
                ..
            } if snow_mm > 0.5 => format!("Snow: {:.1} cm", snow_mm / 10.),
            OwmOneCallHour {
                rain: Some(OwmOneCallPrecip { one_hour: rain_mm }),
                ..
            } if rain_mm > 0.5 => format!("Rain: {:.1} cm", rain_mm / 10.),
            _ => "".to_string(),
        };

        context.show_anchored_text(inner_h.end(), precip_v.end(), (1.0, 1.0), &precip_label)?;

        render_graph(&context, &tiny_font, inner_h, graph_v, &weather.hourly)?;
    }

    if extra.contains_key("truecolor") {
        encode_truecolor_png(width, height, surface.take_data().unwrap())
    } else {
        encode_indexed_png(
            width,
            height,
            num_colors,
            extra
                .get("indexed_gamma")
                .and_then(|g| g.parse::<f64>().ok()),
            surface.take_data().unwrap(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Constraint::*;
    use super::*;

    use k9::*;

    #[test]
    fn empty_resolve() -> AHResult<()> {
        assert_eq!(resolve(0., [])?, []);

        Ok(())
    }

    #[test]
    fn single_item_resolve() -> AHResult<()> {
        assert_eq!(
            resolve(100., [Fixed(100.),])?,
            [Region { at: 0., size: 100. }]
        );

        Ok(())
    }

    #[test]
    fn multi_fixed_item_resolve() -> AHResult<()> {
        assert_eq!(
            resolve(225., [Fixed(100.), Fixed(25.), Fixed(100.)])?,
            [
                Region { at: 0., size: 100. },
                Region {
                    at: 100.,
                    size: 25.
                },
                Region {
                    at: 125.,
                    size: 100.
                }
            ]
        );

        Ok(())
    }

    #[test]
    fn grow_item_resolve() -> AHResult<()> {
        assert_eq!(
            resolve(250., [Fixed(25.), Grow(1.), Fixed(75.), Grow(2.)])?,
            [
                Region { at: 0., size: 25. },
                Region { at: 25., size: 50. },
                Region { at: 75., size: 75. },
                Region {
                    at: 150.,
                    size: 100.
                },
            ]
        );

        Ok(())
    }

    #[test]
    fn undersize_fails() -> AHResult<()> {
        assert_err_matches_regex!(
            resolve(50., [Fixed(25.), Grow(1.), Fixed(75.), Grow(2.)]),
            "100.*50"
        );

        Ok(())
    }

    #[test]
    fn multi_fixed_item_resolve_in() -> AHResult<()> {
        assert_eq!(
            resolve_in(
                Region {
                    at: 25.,
                    size: 225.
                },
                [Fixed(100.), Fixed(25.), Fixed(100.)]
            )?,
            [
                Region {
                    at: 25.,
                    size: 100.
                },
                Region {
                    at: 125.,
                    size: 25.
                },
                Region {
                    at: 150.,
                    size: 100.
                }
            ]
        );

        Ok(())
    }
}
