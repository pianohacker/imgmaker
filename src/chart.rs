use anyhow::{anyhow, bail};
use bitstream_io::BitWrite;
use cairo::{freetype::Face, FontFace};
use cairo::{Context, Pattern, TextExtents};
use chrono::{Datelike, Local, TimeZone, Timelike, Weekday};
use serde::Deserialize;
use std::cell::RefCell;
use std::{borrow::Borrow, collections::HashMap, f64::consts::PI, iter, ops::Deref, rc::Rc};

use crate::ft_var::ft_set_named_instance;
use crate::weather::{weather_description, weather_nf_icon};
use crate::{
    weather::{OwmOneCall, OwmOneCallEntry, OwmOneCallPrecip},
    AHResult,
};

#[derive(Copy, Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Layout {
    #[default]
    Small,
    LargeGlance,
    LargeDetail,
    LargeLandscape,
}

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

fn encode_indexed_data(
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

    let needed_bits = ((num_colors as f64).log2().ceil()) as usize;
    let bit_depth = match needed_bits {
        ..=1 => png::BitDepth::One,
        ..=2 => png::BitDepth::Two,
        ..=4 => png::BitDepth::Four,
        ..=8 => png::BitDepth::Eight,
        _ => bail!(
            "attempt to encode PNG with {} colors needing {} bits",
            num_colors,
            needed_bits
        ),
    };

    result.extend((*xrgb_data).chunks_exact(4).map(|px| {
        let x = px[0];

        palette_levels
            .iter()
            .enumerate()
            .min_by_key(|(_, l)| l.abs_diff(x))
            .unwrap()
            .0 as u8
    }));

    Ok(result)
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
    basic_png: bool,
    indexed_gamma: Option<f64>,
    xrgb_data: impl Deref<Target = [u8]>,
) -> AHResult<Vec<u8>> {
    let mut result = Vec::new();

    let indexed_gamma = indexed_gamma.unwrap_or(1.);
    let palette_levels: Vec<_> = (0..num_colors)
        .map(|i| ((i as f64 / (num_colors - 1) as f64).powf(indexed_gamma) * 255.).round() as u8)
        .collect();
    // let palette_levels: [u8; 4] = [0, 3, 48, 255];

    let needed_bits = ((num_colors as f64).log2().ceil()) as usize;
    let bit_depth = if basic_png {
        png::BitDepth::Eight
    } else {
        match needed_bits {
            ..=1 => png::BitDepth::One,
            ..=2 => png::BitDepth::Two,
            ..=4 => png::BitDepth::Four,
            ..=8 => png::BitDepth::Eight,
            _ => bail!(
                "attempt to encode PNG with {} colors needing {} bits",
                num_colors,
                needed_bits
            ),
        }
    };

    let indexed_pixels: Vec<u8> = (*xrgb_data)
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

    let indexed_data = if bit_depth == png::BitDepth::Eight {
        indexed_pixels
    } else {
        let mut result = Vec::new();
        let mut writer = bitstream_io::BitWriter::endian(&mut result, bitstream_io::BigEndian);
        let bpp = bit_depth as u32;

        for (i, level) in indexed_pixels.iter().enumerate() {
            if i % width == 0 {
                writer.byte_align()?;
            }

            writer.write_unsigned_var(bpp, *level)?;
        }
        writer.byte_align()?;

        result
    };

    {
        let mut encoder = png::Encoder::new(&mut result, width as u32, height as u32);

        encoder.set_color(png::ColorType::Indexed);
        encoder.set_palette(
            palette_levels
                .iter()
                .map(|x| [*x, *x, *x])
                .flatten()
                .collect::<Vec<u8>>(),
        );

        encoder.set_depth(bit_depth);
        if basic_png {
            encoder.set_filter(png::Filter::NoFilter);
        }

        let mut header = encoder.write_header()?;

        header.write_image_data(indexed_data.as_slice())?;
    }

    Ok(result)
}

thread_local! {
    static FT_LIB: RefCell<cairo::freetype::Library> = RefCell::new(cairo::freetype::Library::init().unwrap());
}

struct CairoFace {
    face: Face,
    size: f64,
    height: f64,
    em_width: f64,
}

impl CairoFace {
    fn from_bytes_with_style(bytes: impl Borrow<[u8]>, size: f64, named_style: String) -> AHResult<Self> {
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
                em_width: metrics.x_ppem as f64,
            })
        })
    }

    fn from_bytes(bytes: impl Borrow<[u8]>, size: f64) -> AHResult<Self> {
        FT_LIB.with_borrow(|ft_lib| {
            let bytes = Rc::new(bytes.borrow().into());
            let mut face = ft_lib.new_memory_face(bytes, 0)?;
            face.set_char_size((size as isize) * 64, 0, 72, 0)?;
            let metrics = face.size_metrics().unwrap();

            Ok(Self {
                face,
                size,
                height: (metrics.height as f64) / 64.,
                em_width: metrics.x_ppem as f64,
            })
        })
    }
}

struct TextBlock<'a> {
    context: &'a Context,
    face: &'a CairoFace,
    text: String,
    extents: TextExtents,
}

impl<'a> TextBlock<'a> {
    fn new(context: &'a Context, face: &'a CairoFace, text: impl AsRef<str>) -> AHResult<Self> {
        context.save()?;

        context.apply_face(face)?;
        let extents = context.text_extents(text.as_ref())?;

        context.restore()?;

        Ok(Self {
            context,
            face,
            text: text.as_ref().to_string(),
            extents,
        })
    }

    fn width(&self) -> f64 {
        self.extents.width()
    }

    fn height(&self) -> f64 {
        self.extents.height()
    }

    fn extents(&self) -> &TextExtents {
        &self.extents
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
    fn show_anchored_text_block(
        &self,
        x: f64,
        y: f64,
        anchor: (f64, f64),
        text_block: &TextBlock,
    ) -> AHResult<()>;
}

fn draw_anchored_text(
    context: &Context,
    x: f64,
    y: f64,
    anchor: (f64, f64),
    extents: &TextExtents,
    text: impl AsRef<str>,
) -> AHResult<()> {
    context.move_to(
        x - anchor.0 * extents.width(),
        y - anchor.1 * extents.height() - extents.y_bearing(),
    );

    context.show_text(text.as_ref())?;

    Ok(())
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

        draw_anchored_text(&self, x, y, anchor, &extents, text)
    }

    fn show_anchored_text_block(
        &self,
        x: f64,
        y: f64,
        anchor: (f64, f64),
        text_block: &TextBlock,
    ) -> AHResult<()> {
        draw_anchored_text(&self, x, y, anchor, &text_block.extents, &text_block.text)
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
    data: &Vec<OwmOneCallEntry>,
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

    let mut data = data.clone();
    data.sort_by(|a, b| a.dt.partial_cmp(&b.dt).unwrap());

    let min_dt = data[0].dt;
    let max_dt = data[data.len() - 1].dt;
    let dt_span = max_dt - min_dt;
    let dt_to_x = |dt: f64| -> f64 { graph_h.start() + (dt - min_dt) / dt_span * graph_h.size };

    let min_temp = data
        .iter()
        .map(|h| h.temp.min(h.feels_like))
        .min_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap();

    let max_temp = data
        .iter()
        .map(|h| h.temp.max(h.feels_like))
        .max_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap();

    let temp_to_y = |temp: f64| -> f64 {
        graph_v.start() + (graph_v.size) * (1. - (temp - min_temp) / (max_temp - min_temp))
    };

    let boundaries: Vec<_> = data
        .iter()
        .enumerate()
        .map(|(i, hour)| (i, Local.timestamp_opt(hour.dt as i64, 0).unwrap(), hour))
        .filter(|(_, dt, _)| dt.hour() % 12 == 0 && dt.minute() <= 15)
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
    for hour in &data {
        context.line_to(dt_to_x(hour.dt), temp_to_y(hour.temp));
    }
    context.stroke()?;

    context.new_path();
    context.set_line_width(1.0);
    for hour in &data {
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
        .chain(boundaries.into_iter().filter_map(|(i, dt, _)| {
            if dt.hour() == 0 && dt.minute() <= 15 {
                Some(i)
            } else {
                None
            }
        }))
        .chain(iter::once(data.len()))
        .collect();

    let draw_minmax_label = |hour: &OwmOneCallEntry, y_offset| -> AHResult<()> {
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

        let has_min_feels_like = data[start..end]
            .iter()
            .min_by(|a, b| a.feels_like.partial_cmp(&b.feels_like).unwrap())
            .unwrap();

        let has_max_feels_like = data[start..end]
            .iter()
            .max_by(|a, b| a.feels_like.partial_cmp(&b.feels_like).unwrap())
            .unwrap();

        draw_minmax_label(has_min_feels_like, -5.)?;
        draw_minmax_label(has_max_feels_like, 11.)?;
    }

    Ok(())
}

fn render_large_graph(
    context: &cairo::Context,
    font: &CairoFace,
    h: Region,
    v: Region,
    data: &Vec<OwmOneCallEntry>,
) -> AHResult<()> {
    #[allow(unused_variables)]
    let dbgdot = |x: f64, y: f64, (r, g, b): (f64, f64, f64)| {
        context.save().unwrap();
        context.set_source_rgb(r, g, b);
        context.new_path();
        context.arc(x + 0.5, y + 0.5, 2.5, 0., 2. * PI);
        context.fill().unwrap();
        context.restore().unwrap();
    };

    let weather_pattern_surface = context.target().create_similar(cairo::Content::ColorAlpha, h.size as i32, v.size as i32)?;

    {
        let context = Context::new(&weather_pattern_surface)?;

        context.set_source_rgb(11./15., 11./15., 11./15.);
        context.set_line_width(1.);

        for x in (0..((h.size + v.size) as usize)).step_by(5) {
            context.move_to(x as f64, 0.);
            context.rel_line_to(-v.size, v.size);
            context.stroke()?;
        }
    }

    let symbols_font = CairoFace::from_bytes(SYMBOLS_NERD_FONT, 24.)?;

    let [_, graph_h, _] = resolve_in(
        h,
        [
            Constraint::Fixed(5.),
            Constraint::Grow(1.),
            Constraint::Fixed(5.),
        ],
    )?;

    let [desc_0_v, _, desc_1_v, _, graph_v, _, labels_v] = resolve_in(
        v,
        [
            Constraint::Fixed(symbols_font.height),
            Constraint::Fixed(5.),
            Constraint::Fixed(symbols_font.height),
            Constraint::Fixed(5.),
            Constraint::Grow(1.),
            Constraint::Fixed(5.),
            Constraint::Fixed(font.height),
        ],
    )?;

    let mut data = data.clone();
    data.sort_by(|a, b| a.dt.partial_cmp(&b.dt).unwrap());

    let min_dt = data[0].dt;
    let max_dt = data[data.len() - 1].dt;
    let dt_span = max_dt - min_dt;
    let dt_to_x = |dt: f64| -> f64 { graph_h.start() + (dt - min_dt) / dt_span * graph_h.size };
    let hour_x_ratio = dt_to_x(data[1].dt) - dt_to_x(data[0].dt);

    let min_temp = data
        .iter()
        .map(|h| h.temp.min(h.feels_like))
        .min_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap();

    let max_temp = data
        .iter()
        .map(|h| h.temp.max(h.feels_like))
        .max_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap();

    let temp_y_ratio = -(graph_v.size) / (max_temp - min_temp);
    let temp_to_y = |temp: f64| -> f64 {
        graph_v.start() + (graph_v.size) * (1. - (temp - min_temp) / (max_temp - min_temp))
    };

    let boundaries: Vec<_> = data
        .iter()
        .enumerate()
        .map(|(i, hour)| (i, Local.timestamp_opt(hour.dt as i64, 0).unwrap(), hour))
        .filter(|(_, dt, _)| dt.hour() % 12 == 0 && dt.minute() < 15)
        .collect();

    #[derive(Debug)]
    struct WeatherSpan {
        x: f64,
        width: f64,
        id: usize,
        nf_icon: Option<char>,
    }
    let mut spans: Vec<WeatherSpan> = Vec::new();

    for hour in &data {
        let weather = match hour.weather.get(0) {
            None => continue,
            Some(w) => w,
        };

        let nf_icon = weather_nf_icon(weather.id);

        if let Some(last_span) = spans.last_mut() && last_span.nf_icon == nf_icon {
            last_span.width += hour_x_ratio;
        } else {
            spans.push(WeatherSpan{
                x: dt_to_x(hour.dt),
                width: hour_x_ratio,
                id: weather.id,
                nf_icon,
            })
        }
    }

    context.save()?;
    context.set_line_width(2.);
    for (_, _, hour) in &boundaries {
        let x = dt_to_x(hour.dt);

        context.new_path();
        context.move_to(px_center(x), graph_v.start());
        context.line_to(px_center(x), graph_v.end());
        context.set_source_rgb(10. / 15., 10. / 15., 10. / 15.);
        context.stroke()?;
    }
    context.restore()?;

    context.save()?;

    let mut i = 0;
    for span in &spans {
        let nf_icon = match &span.nf_icon {
            None => continue,
            Some(i) => i,
        };

        let desc_v = if i % 2 == 0 { &desc_0_v } else { &desc_1_v };

        context.rectangle(
            span.x,
            desc_v.end() + 5.,
            span.width,
            graph_v.end() - desc_v.end() - 10.,
        );
        context.set_source_surface(&weather_pattern_surface, h.start(), v.start())?;
        context.fill_preserve()?;
        context.set_source_rgb(11./15., 11./15., 11./15.);
        context.stroke()?;

        // We have to manage this manually as many items in `spans` are skipped.
        i += 1;
    }
    context.restore()?;

    context.save()?;
    context.apply_face(&symbols_font)?;
    context.set_line_width(1.);

    let mut i = 0;
    for span in &spans {
        let nf_icon = match &span.nf_icon {
            None => continue,
            Some(i) => i,
        };

        let desc_v = if i % 2 == 0 { &desc_0_v } else { &desc_1_v };

        context.set_source_rgb(0., 0., 0.);
        context.save()?;
        context.show_anchored_text(
            span.x + span.width / 2.,
            desc_v.end(),
            (0.5, 1.),
           nf_icon.to_string()
        )?;
        context.restore()?;

        // We have to manage this manually as many items in `spans` are skipped.
        i += 1;
    }
    context.restore()?;

    let slopes: Vec<_> = data
        .windows(2)
        .map(|w| (w[1].feels_like - w[0].feels_like) * temp_y_ratio / hour_x_ratio)
        .collect();

    let akima_slopes: Vec<_> = iter::once(slopes[0])
        .chain(iter::once((slopes[0] + slopes[1]) / 2.))
        .chain(slopes.windows(4).map(|m| {
            let denom = (m[3] - m[2]).abs() + (m[1] - m[0]).abs();
            ((m[3] - m[2]).abs() * m[1] + (m[1] - m[0]).abs() * m[2])
                / (if denom == 0. {
                    (m[1] + m[2]) / 2.
                } else {
                    denom
                })
        }))
        .chain(iter::once(
            (slopes[slopes.len() - 2] + slopes[slopes.len() - 1]) / 2.,
        ))
        .chain(iter::once(slopes[slopes.len() - 1]))
        .collect();

    context.push_group();
    context.set_source_rgb(0. / 15., 0. / 15., 0. / 15.);
    context.new_path();
    context.move_to(dt_to_x(data[0].dt), temp_to_y(data[0].feels_like));
    context.set_line_width(4.0);
    let mut x = graph_h.start();
    for (i, hour) in data[..data.len() - 1].iter().enumerate() {
        let x_0 = dt_to_x(hour.dt);
        let x_1 = dt_to_x(data[i + 1].dt);

        let a = temp_to_y(hour.feels_like);
        let b = akima_slopes[i];
        let c = (3. * slopes[i] - 2. * akima_slopes[i] - akima_slopes[i + 1]) / (x_1 - x_0);
        let d = (akima_slopes[i] + akima_slopes[i + 1] - 2. * slopes[i]) / (x_1 - x_0).powi(2);

        while x < x_1 {
            let mu = x - x_0;
            context.line_to(x, ((d * mu + c) * mu + b) * mu + a);
            x += 1.;
        }
    }
    context.stroke_preserve()?;
    let lines_pattern = context.pop_group()?;
    context.push_group();
    context.set_line_width(8.);
    context.stroke()?;
    let lines_thick_pattern = context.pop_group()?;

    context.set_source(&lines_pattern)?;
    context.paint()?;

    let lowest_y_tick = ((min_temp / 10.).ceil() * 10.) as usize;
    let highest_y_tick = ((max_temp / 10.).floor() * 10.) as usize;

    context.push_group();
    context.save()?;
    context.set_source_rgb(0., 0., 0.);
    context.set_line_width(4.);
    for temp in (lowest_y_tick..=highest_y_tick).step_by(10) {
        let y = temp_to_y(temp as f64);

        context.new_path();
        context.move_to(graph_h.start(), px_center(y));
        context.line_to(graph_h.end(), px_center(y));
        context.stroke()?;
    }
    context.restore()?;
    context.pop_group_to_source()?;
    context.mask(lines_thick_pattern)?;

    context.set_source_rgb(0., 0., 0.);
    context.apply_face(font)?;
    for (_, dt, hour) in &boundaries {
        context.set_source_rgb(0., 0., 0.);
        context.show_anchored_text(
            dt_to_x(hour.dt),
            labels_v.end(),
            (0.5, 1.0),
            format!(
                "{}",
                dt.format(if dt.hour() == 12 { "%H:00" } else { "%a" })
            ),
        )?;
    }

    let day_boundaries: Vec<_> = iter::once(0)
        .chain(
            boundaries
                .into_iter()
                .filter_map(|(i, dt, _)| if dt.hour() == 0 { Some(i) } else { None }),
        )
        .chain(iter::once(data.len()))
        .collect();

    let draw_minmax_label = |hour: &OwmOneCallEntry, y_offset| -> AHResult<()> {
        let x = dt_to_x(hour.dt);
        let y = temp_to_y(hour.feels_like) + y_offset;

        let label_block = TextBlock::new(&context, &font, format!("{:.0}", hour.feels_like))?;

        context.set_source_rgba(1., 1., 1., 0.8);
        context.new_path();
        context.rectangle(
            x - label_block.width() / 2. - 3.,
            y - label_block.height() - 3.,
            label_block.width() + 6.,
            label_block.height() + 6.,
        );
        context.fill()?;

        context.set_source_rgb(0., 0., 0.);
        context.show_anchored_text(x, y, (0.5, 1.0), label_block.text)?;

        Ok(())
    };

    for window in day_boundaries.windows(2) {
        let start = window[0];
        let end = window[1];

        if (end - start) < 6 {
            continue;
        }

        let has_min_feels_like = data[start..end]
            .iter()
            .min_by(|a, b| a.feels_like.partial_cmp(&b.feels_like).unwrap())
            .unwrap();

        let has_max_feels_like = data[start..end]
            .iter()
            .max_by(|a, b| a.feels_like.partial_cmp(&b.feels_like).unwrap())
            .unwrap();

        draw_minmax_label(has_min_feels_like, -5.)?;
        draw_minmax_label(has_max_feels_like, 11.)?;
    }

    Ok(())
}

static SYMBOLS_NERD_FONT: &[u8] = include_bytes!("fonts/SymbolsNerdFont-Regular.ttf");
static COMFORTAA_VARIABLE: &[u8] = include_bytes!("fonts/Comfortaa-VariableFont_wght.ttf");
static INTER: &[u8] = include_bytes!("fonts/Inter-VariableFont_slnt,wght.ttf");

fn render_small_layout(
    surface: impl AsRef<cairo::Surface>,
    weather: OwmOneCall,
    width: usize,
    height: usize,
    extra: &HashMap<String, String>,
) -> AHResult<()> {
    use Constraint::*;

    let tiny_font = CairoFace::from_bytes_with_style(INTER, 10., "Bold".to_string())?;

    let normal_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 16., "SemiBold".to_string())?;

    let large_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 36., "Regular".to_string())?;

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

        let now = Local.timestamp_opt(weather.data[0].dt as i64, 0).unwrap();

        context.apply_face(&large_font)?;
        context.show_anchored_text(
            inner_h.start(),
            info_v.middle(),
            (0., 0.5),
            &format!(
                "{:.0}°, ~{:.0}°",
                weather.data[0].temp, weather.data[0].feels_like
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

        let precip_label = match weather.data[0] {
            OwmOneCallEntry {
                snow: Some(OwmOneCallPrecip { one_hour: snow_mm }),
                ..
            } if snow_mm > 0.5 => format!("Snow: {:.1} cm", snow_mm / 10.),
            OwmOneCallEntry {
                rain: Some(OwmOneCallPrecip { one_hour: rain_mm }),
                ..
            } if rain_mm > 0.5 => format!("Rain: {:.1} cm", rain_mm / 10.),
            _ => "".to_string(),
        };

        context.show_anchored_text(inner_h.end(), precip_v.end(), (1.0, 1.0), &precip_label)?;

        render_graph(&context, &tiny_font, inner_h, graph_v, &weather.data)?;
    }

    Ok(())
}

fn render_large_glance_layout(
    surface: impl AsRef<cairo::Surface>,
    weather: OwmOneCall,
    width: usize,
    height: usize,
    extra: &HashMap<String, String>,
) -> AHResult<()> {
    use Constraint::*;

    const MARGIN: f64 = 36.;
    const PADDING: f64 = 18.;

    let tiny_font = CairoFace::from_bytes_with_style(INTER, 10., "Bold".to_string())?;
    let wd_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 144., "Bold".to_string())?;
    let headline_temp_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 180., "Bold".to_string())?;
    let temp_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 120., "Medium".to_string())?;
    let info_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 48., "Regular".to_string())?;
    let time_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 30., "Regular".to_string())?;

    let context = cairo::Context::new(&surface).unwrap();

    // let now = Local.timestamp_opt(weather.current.dt as i64, 0).unwrap();
    let now = Local::now();

    let wd_block = TextBlock::new(
        &context,
        &wd_font,
        &format!(
            "{}",
            match now.weekday() {
                Weekday::Sun => "U",
                Weekday::Mon => "M",
                Weekday::Tue => "T",
                Weekday::Wed => "W",
                Weekday::Thu => "R",
                Weekday::Fri => "F",
                Weekday::Sat => "S",
            }
        ),
    )?;

    let [_, title_v, _, temp_v, _, precip_v, _, mail_v, _] = resolve(
        height as f64,
        [
            Fixed(MARGIN),
            Fixed(wd_block.height() + PADDING + time_font.height),
            Fixed(MARGIN),
            Fixed(temp_font.height + PADDING + time_font.height),
            Fixed(PADDING),
            Fixed(info_font.height),
            Fixed(PADDING),
            Grow(1.),
            Fixed(MARGIN),
        ],
    )?;

    let [headline_v, _, headline_desc_v] = resolve_in(
        title_v,
        [
            Fixed(wd_block.height()),
            Fixed(PADDING),
            Fixed(time_font.height),
        ],
    )?;

    let [temp_num_v, _, temp_time_v] = resolve_in(
        temp_v,
        [
            Fixed(temp_font.height),
            Fixed(PADDING),
            Fixed(time_font.height),
        ],
    )?;

    let [_, inner_h, _] = resolve(width as f64, [Fixed(MARGIN), Grow(1.), Fixed(MARGIN)])?;

    let [now_temp_h, dt_h] = resolve_in(inner_h, [Grow(1.), Fixed(wd_font.em_width)])?;

    let [high_temp_h, _, low_temp_h] = resolve_in(inner_h, [Grow(1.), Fixed(PADDING), Grow(1.)])?;

    #[allow(unused_variables)]
    let dbgdot = |x: f64, y: f64, (r, g, b): (f64, f64, f64)| {
        context.save().unwrap();
        context.set_source_rgb(r, g, b);
        context.new_path();
        context.arc(x + 0.5, y + 0.5, 2.5, 0., 2. * PI);
        context.fill().unwrap();
        context.restore().unwrap();
    };

    context.set_source_rgb(1., 1., 1.);
    context.paint()?;

    context.set_source_rgb(0., 0., 0.);

    context.apply_face(&wd_font)?;
    context.show_anchored_text_block(dt_h.middle(), headline_v.start(), (0.5, 0.), &wd_block)?;

    context.apply_face(&time_font)?;
    context.show_anchored_text(
        dt_h.middle(),
        headline_desc_v.start(),
        (0.5, 0.),
        &format!("{}", now.format("%H:%M")),
    )?;

    context.apply_face(&headline_temp_font)?;
    context.show_anchored_text(
        now_temp_h.start(),
        title_v.middle(),
        (0., 0.5),
        &format!("{:.0}°", weather.data[0].feels_like),
    )?;

    let high_24h = weather
        .data
        .iter()
        .take(24)
        .max_by(|a, b| a.feels_like.partial_cmp(&b.feels_like).unwrap())
        .unwrap();

    let low_24h = weather
        .data
        .iter()
        .take(24)
        .min_by(|a, b| a.feels_like.partial_cmp(&b.feels_like).unwrap())
        .unwrap();

    context.apply_face(&temp_font)?;
    context.show_anchored_text(
        high_temp_h.middle(),
        temp_num_v.middle(),
        (0.5, 0.5),
        &format!("{:.0}°", high_24h.feels_like),
    )?;

    context.show_anchored_text(
        low_temp_h.middle(),
        temp_num_v.middle(),
        (0.5, 0.5),
        &format!("{:.0}°", low_24h.feels_like),
    )?;

    context.apply_face(&time_font)?;
    context.show_anchored_text(
        high_temp_h.middle(),
        temp_time_v.start(),
        (0.5, 0.),
        &format!(
            "High @ {}",
            Local
                .timestamp_opt(high_24h.dt as i64, 0)
                .unwrap()
                .format("%H:%M")
        ),
    )?;

    context.show_anchored_text(
        low_temp_h.middle(),
        temp_time_v.start(),
        (0.5, 0.),
        &format!(
            "Low @ {}",
            Local
                .timestamp_opt(low_24h.dt as i64, 0)
                .unwrap()
                .format("%H:%M")
        ),
    )?;

    // context.apply_face(&normal_font)?;
    // context.show_anchored_text(
    //     inner_h.end(),
    //     dt_v.start(),
    //     (1.0, 0.0),
    //     &format!(
    //         "{}{}",
    //         now.format("%H:%M"),
    //         battery_percent.map_or("".to_string(), |b| format!(", {}%", b))
    //     ),
    // )?;

    // let precip_label = match weather.hourly[0] {
    //     OwmOneCallHour {
    //         snow: Some(OwmOneCallPrecip { one_hour: snow_mm }),
    //         ..
    //     } if snow_mm > 0.5 => format!("Snow: {:.1} cm", snow_mm / 10.),
    //     OwmOneCallHour {
    //         rain: Some(OwmOneCallPrecip { one_hour: rain_mm }),
    //         ..
    //     } if rain_mm > 0.5 => format!("Rain: {:.1} cm", rain_mm / 10.),
    //     _ => "".to_string(),
    // };

    // context.show_anchored_text(inner_h.end(), precip_v.end(), (1.0, 1.0), &precip_label)?;

    // render_graph(&context, &tiny_font, inner_h, graph_v, &weather.hourly)?;

    Ok(())
}

fn render_large_landscape_layout(
    surface: impl AsRef<cairo::Surface>,
    weather: OwmOneCall,
    width: usize,
    height: usize,
    extra: &HashMap<String, String>,
) -> AHResult<()> {
    use Constraint::*;

    const MARGIN: f64 = 36.;
    const PADDING: f64 = 18.;

    let graph_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 30., "Bold".to_string())?;
    let wd_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 144., "Bold".to_string())?;
    let headline_temp_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 144., "Bold".to_string())?;
    let temp_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 120., "Medium".to_string())?;
    let info_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 48., "Regular".to_string())?;
    let time_font = CairoFace::from_bytes_with_style(COMFORTAA_VARIABLE, 30., "Regular".to_string())?;

    let context = cairo::Context::new(&surface).unwrap();

    // let now = Local.timestamp_opt(weather.current.dt as i64, 0).unwrap();
    let now = Local::now();

    let sizing_temp_block = TextBlock::new(&context, &temp_font, "000°")?;

    let wd_block = TextBlock::new(
        &context,
        &wd_font,
        &format!(
            "{}",
            match now.weekday() {
                Weekday::Sun => "U",
                Weekday::Mon => "M",
                Weekday::Tue => "T",
                Weekday::Wed => "W",
                Weekday::Thu => "R",
                Weekday::Fri => "F",
                Weekday::Sat => "S",
            }
        ),
    )?;

    let [_, inner_v, _] = resolve(height as f64, [Fixed(MARGIN), Grow(1.), Fixed(MARGIN)])?;

    let [now_temp_v, _, wd_v, _, time_v] = resolve_in(
        inner_v,
        [
            Fixed(headline_temp_font.height),
            Fixed(PADDING),
            Fixed(wd_block.height()),
            Fixed(PADDING),
            Fixed(time_font.height),
        ],
    )?;

    let [_, graph_h, _, sidebar_h, _] = resolve(
        width as f64,
        [
            Fixed(MARGIN),
            Grow(1.),
            Fixed(PADDING),
            Fixed(sizing_temp_block.width()),
            Fixed(MARGIN),
        ],
    )?;

    #[allow(unused_variables)]
    let dbgdot = |x: f64, y: f64, (r, g, b): (f64, f64, f64)| {
        context.save().unwrap();
        context.set_source_rgb(r, g, b);
        context.new_path();
        context.arc(x + 0.5, y + 0.5, 2.5, 0., 2. * PI);
        context.fill().unwrap();
        context.restore().unwrap();
    };

    context.set_source_rgb(1., 1., 1.);
    context.paint()?;

    context.set_source_rgb(0., 0., 0.);

    context.apply_face(&headline_temp_font)?;
    context.show_anchored_text(
        sidebar_h.middle(),
        now_temp_v.start(),
        (0.5, 0.),
        &format!("{:.0}°", weather.data[0].feels_like),
    )?;

    context.apply_face(&wd_font)?;
    context.show_anchored_text_block(sidebar_h.middle(), wd_v.start(), (0.5, 0.), &wd_block)?;

    context.apply_face(&time_font)?;
    context.show_anchored_text(
        sidebar_h.middle(),
        time_v.start(),
        (0.5, 0.),
        &format!("{}", now.format("%H:%M")),
    )?;

    render_large_graph(&context, &graph_font, graph_h, inner_v, &weather.data)?;

    // context.apply_face(&normal_font)?;
    // context.show_anchored_text(
    //     inner_h.end(),
    //     dt_v.start(),
    //     (1.0, 0.0),
    //     &format!(
    //         "{}{}",
    //         now.format("%H:%M"),
    //         battery_percent.map_or("".to_string(), |b| format!(", {}%", b))
    //     ),
    // )?;

    // let precip_label = match weather.hourly[0] {
    //     OwmOneCallHour {
    //         snow: Some(OwmOneCallPrecip { one_hour: snow_mm }),
    //         ..
    //     } if snow_mm > 0.5 => format!("Snow: {:.1} cm", snow_mm / 10.),
    //     OwmOneCallHour {
    //         rain: Some(OwmOneCallPrecip { one_hour: rain_mm }),
    //         ..
    //     } if rain_mm > 0.5 => format!("Rain: {:.1} cm", rain_mm / 10.),
    //     _ => "".to_string(),
    // };

    // context.show_anchored_text(inner_h.end(), precip_v.end(), (1.0, 1.0), &precip_label)?;

    // render_graph(&context, &tiny_font, inner_h, graph_v, &weather.hourly)?;

    Ok(())
}

pub async fn render_to_png(
    layout: Layout,
    width: usize,
    height: usize,
    num_colors: usize,
    basic_png: bool,
    extra: &HashMap<String, String>,
) -> AHResult<Vec<u8>> {
    let weather = crate::weather::fetch().await?;
    // let weather = crate::weather::mock_data();

    let surface = cairo::ImageSurface::create(cairo::Format::Rgb24, width as i32, height as i32)?;

    match layout {
        Layout::Small => render_small_layout(&surface, weather, width, height, extra)?,
        Layout::LargeGlance => render_large_glance_layout(&surface, weather, width, height, extra)?,
        Layout::LargeLandscape => {
            render_large_landscape_layout(&surface, weather, width, height, extra)?
        }
        _ => {}
    }

    if extra.contains_key("idat") {
        encode_indexed_data(
            width,
            height,
            num_colors,
            extra
                .get("indexed_gamma")
                .and_then(|g| g.parse::<f64>().ok()),
            surface.take_data().unwrap(),
        )
    } else if extra.contains_key("truecolor") {
        encode_truecolor_png(width, height, surface.take_data().unwrap())
    } else {
        encode_indexed_png(
            width,
            height,
            num_colors,
            basic_png,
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
