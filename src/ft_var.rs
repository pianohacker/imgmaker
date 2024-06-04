use std::{ffi::CStr, mem::MaybeUninit};

use encoding_rs::UTF_16BE;

#[allow(dead_code)]
#[derive(Debug, Clone)]
struct FtVarAxis {
    name: String,

    minimum: u32,
    def: u32,
    maximum: u32,

    tag: u64,
    strid: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
struct FtNamedStyle {
    coords: Vec<u32>,
    strid: String,
    psid: Option<String>,
}

#[allow(dead_code)]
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

pub fn ft_set_named_instance(
    face: &mut freetype::Face,
    named_style: String,
) -> freetype::FtResult<()> {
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
