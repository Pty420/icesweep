use iced::border::Radius;
use iced::font::Weight;
use iced::gradient::{Gradient, Linear};
use iced::widget::{button, checkbox, container, text_input};
use iced::{Background, Border, Color, Font, Radians, Shadow, Theme, Vector, window};

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba8(r, g, b, a)
}

const BG_TOP: Color = rgb(0x4d, 0x8f, 0xdc);
const BG_MID: Color = rgb(0x2f, 0x6c, 0xb6);
const BG_BOTTOM: Color = rgb(0x19, 0x45, 0x80);

pub const INK: Color = rgb(0x18, 0x33, 0x52);
pub const MUTED: Color = rgb(0x5c, 0x72, 0x8a);
pub const SOFT_TEXT: Color = rgba(0xe8, 0xf3, 0xff, 0.88);
pub const MENU_DETAIL: Color = rgb(0x6f, 0x85, 0x9d);
const CHECK_BLUE: Color = rgb(0x1f, 0x6f, 0xc9);

const CARD_TOP: Color = rgb(0xfb, 0xfd, 0xff);
const CARD_BOTTOM: Color = rgb(0xe8, 0xef, 0xf8);
const CARD_BORDER: Color = rgb(0x6d, 0x8c, 0xb2);
const CARD_DIVIDER: Color = rgb(0xd3, 0xdd, 0xe9);

const BTN_TOP: Color = rgb(0xf7, 0xfa, 0xfd);
const BTN_BOTTOM: Color = rgb(0xdc, 0xe6, 0xf2);
const BTN_BORDER: Color = rgb(0x8a, 0xa6, 0xc6);

pub fn bold_font() -> Font {
    Font {
        weight: Weight::Bold,
        ..Font::DEFAULT
    }
}

fn vertical_gradient(top: Color, bottom: Color) -> Background {
    Background::Gradient(Gradient::Linear(
        Linear::new(Radians(std::f32::consts::PI))
            .add_stop(0.0, top)
            .add_stop(1.0, bottom),
    ))
}

pub fn background(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Gradient(Gradient::Linear(
            Linear::new(Radians(std::f32::consts::PI))
                .add_stop(0.0, BG_TOP)
                .add_stop(0.55, BG_MID)
                .add_stop(1.0, BG_BOTTOM),
        ))),
        ..Default::default()
    }
}

pub fn backdrop(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(rgba(0, 10, 26, 0.46))),
        ..Default::default()
    }
}

pub fn menu_card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(vertical_gradient(
            rgb(0xfc, 0xfd, 0xff),
            rgb(0xee, 0xf4, 0xfb),
        )),
        border: Border {
            color: CARD_BORDER,
            width: 1.0,
            radius: Radius::new(5.0),
        },
        shadow: Shadow {
            color: rgba(0, 0, 0, 0.38),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 12.0,
        },
        ..Default::default()
    }
}

pub fn menu_separator(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(CARD_DIVIDER)),
        ..Default::default()
    }
}

pub fn rule(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(CARD_DIVIDER)),
        ..Default::default()
    }
}

pub fn menu_title_style(status: button::Status, active: bool) -> button::Style {
    let background = match status {
        button::Status::Pressed => Some(rgba(255, 255, 255, 0.30)),
        button::Status::Hovered => Some(rgba(255, 255, 255, 0.18)),
        _ if active => Some(rgba(255, 255, 255, 0.22)),
        _ => None,
    };

    button::Style {
        background: background.map(Background::Color),
        text_color: rgb(0xf4, 0xf9, 0xff),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::new(4.0),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn menu_item_style(_theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Active => (None, INK),
        button::Status::Hovered => (Some(Background::Color(rgb(0xcf, 0xe3, 0xfa))), INK),
        button::Status::Pressed => (Some(Background::Color(rgb(0xb8, 0xd6, 0xf7))), INK),
        button::Status::Disabled => (None, MUTED),
    };

    button::Style {
        background,
        text_color,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::new(3.0),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn menu_check_color() -> Color {
    CHECK_BLUE
}

pub fn dialog_card(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(vertical_gradient(CARD_TOP, CARD_BOTTOM)),
        border: Border {
            color: CARD_BORDER,
            width: 1.0,
            radius: Radius::new(7.0),
        },
        shadow: Shadow {
            color: rgba(0, 0, 0, 0.42),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 24.0,
        },
        ..Default::default()
    }
}

pub fn dialog_button_style(primary: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (top, bottom, border, text_color) = if primary {
            match status {
                button::Status::Active => (
                    rgb(0xec, 0xf5, 0xff),
                    rgb(0xcb, 0xe1, 0xfb),
                    rgb(0x2f, 0x6f, 0xcc),
                    rgb(0x10, 0x36, 0x63),
                ),
                button::Status::Hovered => (
                    rgb(0xf5, 0xfa, 0xff),
                    rgb(0xd9, 0xea, 0xfd),
                    rgb(0x2f, 0x7a, 0xdc),
                    rgb(0x0d, 0x31, 0x5c),
                ),
                button::Status::Pressed => (
                    rgb(0xb9, 0xd3, 0xf4),
                    rgb(0xa8, 0xc9, 0xf0),
                    rgb(0x24, 0x5d, 0xb0),
                    rgb(0x0c, 0x2b, 0x51),
                ),
                button::Status::Disabled => (
                    rgb(0xeb, 0xef, 0xf5),
                    rgb(0xe2, 0xe7, 0xef),
                    rgb(0xb5, 0xc0, 0xce),
                    rgb(0x91, 0x9b, 0xa8),
                ),
            }
        } else {
            match status {
                button::Status::Active => (BTN_TOP, BTN_BOTTOM, BTN_BORDER, INK),
                button::Status::Hovered => (
                    rgb(0xff, 0xff, 0xff),
                    rgb(0xe8, 0xf0, 0xfa),
                    rgb(0x5a, 0x88, 0xc0),
                    INK,
                ),
                button::Status::Pressed => (
                    rgb(0xcf, 0xdc, 0xec),
                    rgb(0xbd, 0xcf, 0xe5),
                    rgb(0x4d, 0x79, 0xaf),
                    INK,
                ),
                button::Status::Disabled => (
                    rgb(0xee, 0xf1, 0xf6),
                    rgb(0xe7, 0xeb, 0xf1),
                    rgb(0xb5, 0xc0, 0xce),
                    rgb(0x91, 0x9b, 0xa8),
                ),
            }
        };

        button::Style {
            background: Some(vertical_gradient(top, bottom)),
            text_color,
            border: Border {
                color: border,
                width: if primary { 1.5 } else { 1.0 },
                radius: Radius::new(4.0),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn checkbox_style(_theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let (is_checked, hovered) = match status {
        checkbox::Status::Active { is_checked } => (is_checked, false),
        checkbox::Status::Hovered { is_checked } => (is_checked, true),
        checkbox::Status::Disabled { is_checked } => (is_checked, false),
    };

    let background = if is_checked {
        if hovered {
            rgb(0x3f, 0x8a, 0xe4)
        } else {
            rgb(0x2c, 0x74, 0xd0)
        }
    } else if hovered {
        rgb(0xf2, 0xf8, 0xff)
    } else {
        rgb(0xff, 0xff, 0xff)
    };

    let border_color = if is_checked {
        rgb(0x1c, 0x59, 0xab)
    } else if hovered {
        rgb(0x37, 0x75, 0xc4)
    } else {
        rgb(0x6f, 0x8e, 0xb5)
    };

    checkbox::Style {
        background: Background::Color(background),
        icon_color: rgb(0xff, 0xff, 0xff),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: Radius::new(3.0),
        },
        text_color: Some(INK),
    }
}

pub fn input_box(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(rgb(0xff, 0xff, 0xff))),
        border: Border {
            color: rgb(0x86, 0xa3, 0xc4),
            width: 1.0,
            radius: Radius::new(3.0),
        },
        shadow: Shadow {
            color: rgba(0, 0, 0, 0.12),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 2.0,
        },
        ..Default::default()
    }
}

pub fn text_input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused { .. } => rgb(0x2f, 0x6f, 0xcc),
        text_input::Status::Hovered => rgb(0x5a, 0x88, 0xc0),
        _ => Color::TRANSPARENT,
    };

    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border {
            color: border_color,
            width: if border_color == Color::TRANSPARENT {
                0.0
            } else {
                1.0
            },
            radius: Radius::new(3.0),
        },
        icon: INK,
        placeholder: MUTED,
        value: INK,
        selection: rgb(0xa8, 0xcb, 0xf5),
    }
}

/// Builds a small smiley-face window icon (no image assets needed).
pub fn app_icon() -> Option<window::Icon> {
    const SIZE: u32 = 32;
    const SAMPLES: u32 = 4;

    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    let total_samples = (SAMPLES * SAMPLES) as f32;

    for py in 0..SIZE {
        for px in 0..SIZE {
            let mut sum = [0.0f32; 3];
            let mut covered = 0.0f32;
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let x =
                        (px as f32 + (sx as f32 + 0.5) / SAMPLES as f32) / SIZE as f32 * 2.0 - 1.0;
                    let y =
                        (py as f32 + (sy as f32 + 0.5) / SAMPLES as f32) / SIZE as f32 * 2.0 - 1.0;
                    if let Some(color) = sample_icon(x, y) {
                        sum[0] += color[0] as f32;
                        sum[1] += color[1] as f32;
                        sum[2] += color[2] as f32;
                        covered += 1.0;
                    }
                }
            }
            if covered > 0.0 {
                pixels.push((sum[0] / covered).round() as u8);
                pixels.push((sum[1] / covered).round() as u8);
                pixels.push((sum[2] / covered).round() as u8);
                pixels.push(((covered / total_samples) * 255.0).round() as u8);
            } else {
                pixels.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }

    window::icon::from_rgba(pixels, SIZE, SIZE).ok()
}

fn sample_icon(x: f32, y: f32) -> Option<[u8; 3]> {
    let distance = (x * x + y * y).sqrt();
    if distance > 0.95 {
        return None;
    }

    // Smile
    let arc = (x * x + (y - 0.06).powi(2)).sqrt();
    if y > 0.20 && (arc - 0.42).abs() < 0.075 {
        return Some([0x2b, 0x1c, 0x00]);
    }

    // Eyes
    let eye_left = ((x + 0.33).powi(2) + (y + 0.16).powi(2)).sqrt();
    let eye_right = ((x - 0.33).powi(2) + (y + 0.16).powi(2)).sqrt();
    if eye_left < 0.115 || eye_right < 0.115 {
        return Some([0x2b, 0x1c, 0x00]);
    }

    let mut r;
    let mut g;
    let mut b;

    if distance > 0.87 {
        // Golden rim
        let t = ((y + 0.95) / 1.9).clamp(0.0, 1.0);
        r = lerp(0xff, 0xc2, t);
        g = lerp(0xe3, 0x82, t);
        b = lerp(0x72, 0x00, t);
    } else {
        // Yellow face with a vertical gradient
        let t = ((y + 0.87) / 1.74).clamp(0.0, 1.0);
        r = lerp(0xff, 0xf2, t);
        g = lerp(0xee, 0xac, t);
        b = lerp(0x8c, 0x18, t);

        // Soft top-left gloss
        let gloss = ((x + 0.30).powi(2) + (y + 0.36).powi(2)).sqrt();
        if gloss < 0.28 {
            r = lerp(r, 0xff, 0.35);
            g = lerp(g, 0xff, 0.35);
            b = lerp(b, 0xff, 0.35);
        }
    }

    Some([r, g, b])
}

fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}
