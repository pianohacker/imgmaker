use std::ops::Deref;

use anyhow::anyhow;

use crate::AHResult;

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

fn resolve<const N: usize>(total_size: f64, constraints: [Constraint; N]) -> AHResult<[Region; N]> {
    use Constraint::*;

    let mut result = Vec::new();

    let mut at = 0.;

    let avail_size = total_size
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
            total_size - avail_size,
            total_size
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

fn encode_png(
    width: usize,
    height: usize,
    num_colors: usize,
    xrgb_data: impl Deref<Target = [u8]>,
) -> AHResult<Vec<u8>> {
    let mut result = Vec::new();

    let indexed_data: Vec<_> = (*xrgb_data)
        .chunks_exact(4)
        .map(|px| ((px[1] as usize * (num_colors - 1)) / 255) as u8)
        .collect();

    {
        let mut encoder = png::Encoder::new(&mut result, width as u32, height as u32);

        encoder.set_color(png::ColorType::Indexed);
        encoder.set_palette(
            (0..num_colors)
                .map(|i| {
                    let value = ((255 * i) / (num_colors - 1)) as u8;

                    [value, value, value]
                })
                .flatten()
                .collect::<Vec<u8>>(),
        );
        encoder.set_depth(png::BitDepth::Eight);

        let mut header = encoder.write_header()?;

        header.write_image_data(indexed_data.as_slice())?;
    }

    Ok(result)
}

pub async fn render_to_png(width: usize, height: usize, num_colors: usize) -> AHResult<Vec<u8>> {
    let surface = cairo::ImageSurface::create(cairo::Format::Rgb24, width as i32, height as i32)?;

    {
        let context = cairo::Context::new(&surface).unwrap();

        context.set_source_rgb(1., 1., 1.);
        context.paint()?;

        context.move_to(20., 30.);
        context.line_to(90., 90.);
        context.set_source_rgb(0., 0., 0.);
        context.stroke()?;
    }

    encode_png(width, height, num_colors, surface.take_data().unwrap())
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
}
