use std::cell::Cell as StdCell;
use std::sync::OnceLock;
use std::time::Instant;

use iced::alignment::{Horizontal, Vertical};
use iced::border::Radius;
use iced::font::Weight;
use iced::mouse;
use iced::widget::canvas::{self, Path, Stroke, Text, gradient};
use iced::{Color, Font, Pixels, Point, Rectangle, Size, Vector};

use crate::Message;
use crate::anim::RevealAnim;
use crate::game::{Board, Mark, Status};

pub const CELL: f32 = 24.0;
pub const OUTER: f32 = 14.0;
pub const HEADER_H: f32 = 54.0;
pub const GAP: f32 = 10.0;
pub const PANEL_PAD: f32 = 4.0;
pub const MENU_H: f32 = 28.0;
pub const TIP_H: f32 = 24.0;

const FACE_RADIUS: f32 = 15.0;
const FACE_HIT_RADIUS: f32 = 18.5;
const GLYPH_SHIFT_Y: f32 = 0.5;

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb8(r, g, b)
}

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba8(r, g, b, a)
}

// Header and board frame
const HEADER_TOP: Color = rgb(0x2f, 0x69, 0xac);
const HEADER_BOTTOM: Color = rgb(0x0e, 0x2f, 0x5c);
const PANEL_TOP: Color = rgb(0x2b, 0x62, 0xa1);
const PANEL_BOTTOM: Color = rgb(0x16, 0x3c, 0x6b);
const BOARD_BED: Color = rgb(0x12, 0x31, 0x58);
const COUNTER_TOP: Color = rgb(0x05, 0x17, 0x2c);
const COUNTER_BOTTOM: Color = rgb(0x0b, 0x27, 0x48);
const LED_ON: Color = rgb(0xb6, 0xec, 0xff);
const LED_GLOW: Color = rgba(0x6f, 0xd8, 0xff, 0.22);

// Tiles
const TILE_TOP: Color = rgb(0xf6, 0xfb, 0xff);
const TILE_MID: Color = rgb(0xdf, 0xed, 0xfb);
const TILE_BOTTOM: Color = rgb(0xb9, 0xd3, 0xee);
const TILE_BORDER: Color = rgb(0x76, 0x9c, 0xc4);
const TILE_PRESSED_TOP: Color = rgb(0x9f, 0xbd, 0xdc);
const TILE_PRESSED_BOTTOM: Color = rgb(0xb4, 0xcd, 0xe7);
const REVEALED_TOP: Color = rgb(0xd6, 0xe7, 0xf7);
const REVEALED_BOTTOM: Color = rgb(0xc7, 0xdc, 0xf1);
const GRID_LINE: Color = rgba(0x8f, 0xae, 0xcf, 0.85);
const GRID_HIGHLIGHT: Color = rgba(0xff, 0xff, 0xff, 0.45);
const ANIM_START_TOP: Color = rgb(0xf3, 0xfa, 0xff);
const ANIM_START_BOTTOM: Color = rgb(0xe2, 0xef, 0xfb);
const EXPLODED_TOP: Color = rgb(0xff, 0x84, 0x72);
const EXPLODED_BOTTOM: Color = rgb(0xdd, 0x24, 0x18);
const QUESTION_COLOR: Color = rgb(0x25, 0x4c, 0x80);

const NUMBER_COLORS: [Color; 9] = [
    rgb(0x00, 0x00, 0x00),
    rgb(0x1a, 0x6b, 0xd8),
    rgb(0x1d, 0x8a, 0x42),
    rgb(0xdf, 0x2a, 0x26),
    rgb(0x26, 0x35, 0x91),
    rgb(0x92, 0x1f, 0x1f),
    rgb(0x0d, 0x87, 0x90),
    rgb(0x1b, 0x22, 0x2e),
    rgb(0x68, 0x70, 0x7f),
];

/// Geometry of the game canvas for a board size. All coordinates are local to
/// the canvas widget.
#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub cols: usize,
    pub rows: usize,
    pub canvas_w: f32,
    pub canvas_h: f32,
    pub header: Rectangle,
    pub panel: Rectangle,
    pub board: Rectangle,
    pub timer_box: Rectangle,
    pub mine_box: Rectangle,
    pub face_center: Point,
}

impl Layout {
    pub fn new(cols: usize, rows: usize) -> Self {
        let board_w = cols as f32 * CELL;
        let board_h = rows as f32 * CELL;
        let content_w = board_w + 2.0 * PANEL_PAD;
        let canvas_w = content_w + 2.0 * OUTER;

        let header = Rectangle::new(Point::new(OUTER, OUTER), Size::new(content_w, HEADER_H));
        let panel_y = OUTER + HEADER_H + GAP;
        let panel = Rectangle::new(
            Point::new(OUTER, panel_y),
            Size::new(content_w, board_h + 2.0 * PANEL_PAD),
        );
        let board = Rectangle::new(
            Point::new(OUTER + PANEL_PAD, panel_y + PANEL_PAD),
            Size::new(board_w, board_h),
        );
        let canvas_h = panel_y + panel.height + OUTER;

        let face_center = Point::new(
            header.x + header.width / 2.0,
            header.y + header.height / 2.0,
        );
        let box_w = 55.0;
        let box_h = 32.0;
        let box_y = header.y + (header.height - box_h) / 2.0;
        let timer_box = Rectangle::new(Point::new(header.x + 10.0, box_y), Size::new(box_w, box_h));
        let mine_box = Rectangle::new(
            Point::new(header.x + header.width - 10.0 - box_w, box_y),
            Size::new(box_w, box_h),
        );

        Self {
            cols,
            rows,
            canvas_w,
            canvas_h,
            header,
            panel,
            board,
            timer_box,
            mine_box,
            face_center,
        }
    }

    pub fn window_size(&self) -> Size {
        Size::new(self.canvas_w, MENU_H + self.canvas_h + TIP_H)
    }

    pub fn cell_at(&self, point: Point) -> Option<usize> {
        if !self.board.contains(point) {
            return None;
        }
        let col = ((point.x - self.board.x) / CELL).floor() as isize;
        let row = ((point.y - self.board.y) / CELL).floor() as isize;
        if col < 0 || row < 0 || col as usize >= self.cols || row as usize >= self.rows {
            return None;
        }
        Some(row as usize * self.cols + col as usize)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hit {
    Outside,
    Face,
    Cell(usize),
}

fn hit_test(layout: &Layout, point: Point) -> Hit {
    let dx = point.x - layout.face_center.x;
    let dy = point.y - layout.face_center.y;
    if dx * dx + dy * dy <= FACE_HIT_RADIUS * FACE_HIT_RADIUS {
        return Hit::Face;
    }
    match layout.cell_at(point) {
        Some(index) => Hit::Cell(index),
        None => Hit::Outside,
    }
}

/// Interaction state kept by the canvas widget between frames.
pub struct Interaction {
    generation: u64,
    hover: Hit,
    left_cell: Option<usize>,
    left_can_reveal: bool,
    right_cell: Option<usize>,
    left_face: bool,
    suppress: bool,
    chord_fired: bool,
    middle_cell: Option<usize>,
    header_cache: canvas::Cache,
    header_sig: StdCell<u64>,
    board_cache: canvas::Cache,
    board_sig: StdCell<u64>,
}

impl Default for Interaction {
    fn default() -> Self {
        Self {
            generation: 0,
            hover: Hit::Outside,
            left_cell: None,
            left_can_reveal: false,
            right_cell: None,
            left_face: false,
            suppress: false,
            chord_fired: false,
            middle_cell: None,
            header_cache: canvas::Cache::new(),
            header_sig: StdCell::new(0),
            board_cache: canvas::Cache::new(),
            board_sig: StdCell::new(0),
        }
    }
}

impl Interaction {
    fn new(generation: u64) -> Self {
        Self {
            generation,
            ..Self::default()
        }
    }

    fn sync(&mut self, generation: u64) {
        if self.generation != generation {
            *self = Self::new(generation);
        }
    }

    fn clear_presses(&mut self) {
        self.left_cell = None;
        self.left_can_reveal = false;
        self.right_cell = None;
        self.left_face = false;
        self.middle_cell = None;
        self.suppress = false;
        self.chord_fired = false;
    }

    fn pressing_board(&self) -> bool {
        self.left_cell.is_some() || self.right_cell.is_some() || self.middle_cell.is_some()
    }
}

pub struct BoardCanvas<'a> {
    pub board: &'a Board,
    pub layout: Layout,
    pub seconds: u64,
    pub remaining: i32,
    pub anim: Option<&'a RevealAnim>,
    pub generation: u64,
}

impl BoardCanvas<'_> {
    fn chordable(&self, index: usize) -> bool {
        let cell = self.board.cell(index);
        self.board.status() == Status::Playing && cell.revealed && cell.adjacent > 0
    }

    fn handle_press(
        &self,
        state: &mut Interaction,
        hit: Hit,
        button: mouse::Button,
    ) -> Option<canvas::Action<Message>> {
        let active = matches!(self.board.status(), Status::Ready | Status::Playing);

        match button {
            mouse::Button::Left => match hit {
                Hit::Face => {
                    state.left_face = true;
                    Some(canvas::Action::request_redraw().and_capture())
                }
                Hit::Cell(index) if active => {
                    state.left_cell = Some(index);
                    let cell = self.board.cell(index);
                    state.left_can_reveal = !cell.revealed && cell.mark != Mark::Flag;
                    if state.right_cell == Some(index) {
                        state.suppress = true;
                        if self.chordable(index) {
                            state.chord_fired = true;
                            return Some(
                                canvas::Action::publish(Message::Chord(index)).and_capture(),
                            );
                        }
                    }
                    Some(canvas::Action::request_redraw().and_capture())
                }
                _ => None,
            },
            mouse::Button::Right if active => match hit {
                Hit::Cell(index) => {
                    state.right_cell = Some(index);
                    if state.left_cell == Some(index) {
                        state.suppress = true;
                        if self.chordable(index) {
                            state.chord_fired = true;
                            return Some(
                                canvas::Action::publish(Message::Chord(index)).and_capture(),
                            );
                        }
                    }
                    Some(canvas::Action::request_redraw().and_capture())
                }
                _ => None,
            },
            mouse::Button::Middle if active => match hit {
                Hit::Cell(index) if self.chordable(index) => {
                    state.middle_cell = Some(index);
                    Some(canvas::Action::publish(Message::Chord(index)).and_capture())
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn handle_release(
        &self,
        state: &mut Interaction,
        hit: Hit,
        button: mouse::Button,
    ) -> Option<canvas::Action<Message>> {
        match button {
            mouse::Button::Left => {
                if state.left_face {
                    state.left_face = false;
                    if hit == Hit::Face {
                        return Some(canvas::Action::publish(Message::NewGame).and_capture());
                    }
                    return Some(canvas::Action::request_redraw().and_capture());
                }

                let was_suppressed = state.suppress;
                let was_chord = state.chord_fired;
                let can_reveal = state.left_can_reveal;
                let had_left = state.left_cell.take().is_some();
                state.left_can_reveal = false;
                if state.left_cell.is_none() && state.right_cell.is_none() {
                    state.suppress = false;
                    state.chord_fired = false;
                }

                if had_left
                    && can_reveal
                    && !was_suppressed
                    && !was_chord
                    && matches!(self.board.status(), Status::Ready | Status::Playing)
                {
                    if let Hit::Cell(index) = hit {
                        return Some(canvas::Action::publish(Message::Reveal(index)).and_capture());
                    }
                }
                if had_left {
                    Some(canvas::Action::request_redraw().and_capture())
                } else {
                    None
                }
            }
            mouse::Button::Right => {
                let was_suppressed = state.suppress;
                let had_right = state.right_cell.take();
                if state.left_cell.is_none() && state.right_cell.is_none() {
                    state.suppress = false;
                    state.chord_fired = false;
                }

                if let Some(index) = had_right {
                    if !was_suppressed
                        && matches!(self.board.status(), Status::Ready | Status::Playing)
                        && hit == Hit::Cell(index)
                    {
                        return Some(
                            canvas::Action::publish(Message::ToggleMark(index)).and_capture(),
                        );
                    }
                    return Some(canvas::Action::request_redraw().and_capture());
                }
                None
            }
            mouse::Button::Middle => {
                if state.middle_cell.take().is_some() {
                    Some(canvas::Action::request_redraw().and_capture())
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn face_expression(&self, state: &Interaction) -> Face {
        match self.board.status() {
            Status::Won => Face::Cool,
            Status::Lost => Face::Dead,
            _ if state.pressing_board() => Face::Surprised,
            _ => Face::Normal,
        }
    }

    fn header_signature(&self, state: &Interaction) -> u64 {
        let mut sig = hash_u64(0, self.seconds);
        sig = hash_u64(sig, (self.remaining as i64 + 1000) as u64);
        sig = hash_u64(sig, self.face_expression(state).code());
        sig = hash_u64(sig, state.left_face as u64);
        sig
    }

    fn draw_header(&self, frame: &mut canvas::Frame, state: &Interaction) {
        let rect = self.layout.header;

        frame.fill(
            &rrect(rect.x, rect.y + 1.5, rect.width, rect.height, 7.0),
            rgba(0, 0, 0, 0.28),
        );
        let body = rrect(rect.x, rect.y, rect.width, rect.height, 7.0);
        frame.fill(
            &body,
            vgrad(
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                HEADER_TOP,
                HEADER_BOTTOM,
            ),
        );

        // Glass sheen on the top half.
        let sheen = rrect(
            rect.x + 1.5,
            rect.y + 1.5,
            rect.width - 3.0,
            rect.height * 0.46,
            5.5,
        );
        frame.fill(
            &sheen,
            vgrad(
                rect.x,
                rect.y + 1.5,
                rect.width,
                rect.height * 0.46,
                rgba(255, 255, 255, 0.20),
                rgba(255, 255, 255, 0.02),
            ),
        );

        frame.stroke(
            &body,
            Stroke::default()
                .with_color(rgba(255, 255, 255, 0.32))
                .with_width(1.0),
        );
        frame.stroke(
            &rrect(
                rect.x + 1.0,
                rect.y + 1.0,
                rect.width - 2.0,
                rect.height - 2.0,
                6.0,
            ),
            Stroke::default()
                .with_color(rgba(0, 0, 0, 0.35))
                .with_width(1.0),
        );

        self.draw_counter(frame, self.layout.timer_box, display_timer(self.seconds));
        self.draw_counter(frame, self.layout.mine_box, display_mines(self.remaining));
        draw_face(
            frame,
            self.layout.face_center,
            FACE_RADIUS,
            self.face_expression(state),
            state.left_face,
        );
    }

    fn draw_counter(&self, frame: &mut canvas::Frame, rect: Rectangle, digits: [Digit; 3]) {
        let bg = rrect(rect.x, rect.y, rect.width, rect.height, 4.5);
        frame.fill(
            &bg,
            vgrad(
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                COUNTER_TOP,
                COUNTER_BOTTOM,
            ),
        );
        frame.stroke(
            &bg,
            Stroke::default()
                .with_color(rgba(0, 0, 0, 0.65))
                .with_width(1.0),
        );
        frame.stroke(
            &rrect(
                rect.x + 1.0,
                rect.y + 1.0,
                rect.width - 2.0,
                rect.height - 2.0,
                3.5,
            ),
            Stroke::default()
                .with_color(rgba(160, 215, 255, 0.16))
                .with_width(1.0),
        );
        frame.fill(
            &rrect(rect.x + 2.5, rect.y + 1.5, rect.width - 5.0, 2.5, 1.25),
            rgba(0, 0, 0, 0.28),
        );

        let w = 10.5;
        let h = 18.5;
        let thickness = 3.0;
        let gap = 4.0;
        let total = 3.0 * w + 2.0 * gap;
        let x0 = rect.x + (rect.width - total) / 2.0;
        let y0 = rect.y + (rect.height - h) / 2.0;

        for (i, digit) in digits.iter().enumerate() {
            let x = x0 + i as f32 * (w + gap);
            match digit {
                Digit::Value(value) => draw_seven_seg(frame, x, y0, w, h, thickness, *value),
                Digit::Minus => {
                    let bar_h = thickness;
                    let bar_w = w * 0.72;
                    let bx = x + (w - bar_w) / 2.0;
                    let by = y0 + (h - bar_h) / 2.0;
                    frame.fill(&rrect(bx, by, bar_w, bar_h, bar_h / 2.0), LED_ON);
                }
            }
        }
    }

    fn draw_board_static(&self, frame: &mut canvas::Frame) {
        let panel = self.layout.panel;
        frame.fill(
            &rrect(panel.x, panel.y + 1.5, panel.width, panel.height, 7.0),
            rgba(0, 0, 0, 0.28),
        );
        let body = rrect(panel.x, panel.y, panel.width, panel.height, 7.0);
        frame.fill(
            &body,
            vgrad(
                panel.x,
                panel.y,
                panel.width,
                panel.height,
                PANEL_TOP,
                PANEL_BOTTOM,
            ),
        );
        frame.stroke(
            &body,
            Stroke::default()
                .with_color(rgba(255, 255, 255, 0.32))
                .with_width(1.0),
        );
        frame.stroke(
            &rrect(
                panel.x + 1.0,
                panel.y + 1.0,
                panel.width - 2.0,
                panel.height - 2.0,
                6.0,
            ),
            Stroke::default()
                .with_color(rgba(0, 0, 0, 0.35))
                .with_width(1.0),
        );

        let board = self.layout.board;
        frame.fill_rectangle(
            Point::new(board.x - 1.0, board.y - 1.0),
            Size::new(board.width + 2.0, board.height + 2.0),
            rgba(6, 18, 34, 0.92),
        );
        frame.fill_rectangle(
            Point::new(board.x, board.y),
            Size::new(board.width, board.height),
            BOARD_BED,
        );

        for index in 0..self.board.cells().len() {
            self.draw_cell_static(frame, index);
        }
    }

    fn draw_cell_static(&self, frame: &mut canvas::Frame, index: usize) {
        let cell = self.board.cell(index);
        let col = index % self.board.width();
        let row = index / self.board.width();
        let x = self.layout.board.x + col as f32 * CELL;
        let y = self.layout.board.y + row as f32 * CELL;
        let lost = self.board.status() == Status::Lost;

        if self.board.exploded() == Some(index) {
            frame.fill_rectangle(
                Point::new(x, y),
                Size::new(CELL, CELL),
                vgrad(x, y, CELL, CELL, EXPLODED_TOP, EXPLODED_BOTTOM),
            );
            frame.stroke_rectangle(
                Point::new(x + 0.5, y + 0.5),
                Size::new(CELL - 1.0, CELL - 1.0),
                Stroke::default()
                    .with_color(rgb(0x8f, 0x10, 0x08))
                    .with_width(1.0),
            );
            draw_mine(frame, x + CELL / 2.0, y + CELL / 2.0, 5.4);
            return;
        }

        if lost && cell.mine {
            if cell.mark == Mark::Flag {
                draw_hidden_tile(frame, x, y, false);
                draw_flag(frame, x, y);
            } else {
                draw_flat_bg(frame, x, y);
                draw_mine(frame, x + CELL / 2.0, y + CELL / 2.0, 5.4);
            }
            return;
        }

        if lost && !cell.mine && cell.mark == Mark::Flag && !cell.revealed {
            draw_flat_bg(frame, x, y);
            draw_mine(frame, x + CELL / 2.0, y + CELL / 2.0, 5.4);
            draw_red_x(frame, x + CELL / 2.0, y + CELL / 2.0);
            return;
        }

        if cell.revealed {
            draw_flat_bg(frame, x, y);
            if cell.adjacent > 0 {
                draw_number(frame, x, y, cell.adjacent, 1.0);
            }
            return;
        }

        draw_hidden_tile(frame, x, y, false);
        match cell.mark {
            Mark::Flag => draw_flag(frame, x, y),
            Mark::Question => draw_question(frame, x, y),
            Mark::None => {}
        }
    }

    fn draw_dynamic(&self, frame: &mut canvas::Frame, state: &Interaction, now: Instant) {
        if let Some(anim) = self.anim {
            let elapsed = anim.elapsed_ms(now);
            for &(index, _) in anim.entries() {
                let Some(progress) = anim.progress(index, elapsed) else {
                    continue;
                };
                let cell = self.board.cell(index);
                if !cell.revealed {
                    continue;
                }
                let col = index % self.board.width();
                let row = index / self.board.width();
                let x = self.layout.board.x + col as f32 * CELL;
                let y = self.layout.board.y + row as f32 * CELL;

                let top = lerp_color(ANIM_START_TOP, REVEALED_TOP, progress);
                let bottom = lerp_color(ANIM_START_BOTTOM, REVEALED_BOTTOM, progress);
                frame.fill_rectangle(
                    Point::new(x, y),
                    Size::new(CELL, CELL),
                    vgrad(x, y, CELL, CELL, top, bottom),
                );
                frame.fill_rectangle(
                    Point::new(x, y + CELL - 1.0),
                    Size::new(CELL, 1.0),
                    GRID_LINE.scale_alpha(progress),
                );
                frame.fill_rectangle(
                    Point::new(x + CELL - 1.0, y),
                    Size::new(1.0, CELL),
                    GRID_LINE.scale_alpha(progress),
                );
                frame.fill_rectangle(
                    Point::new(x, y),
                    Size::new(CELL - 1.0, 1.0),
                    GRID_HIGHLIGHT.scale_alpha(progress),
                );
                frame.fill_rectangle(
                    Point::new(x, y),
                    Size::new(1.0, CELL - 1.0),
                    GRID_HIGHLIGHT.scale_alpha(progress),
                );
                if cell.adjacent > 0 {
                    draw_number(frame, x, y, cell.adjacent, progress);
                }
            }
        }

        if !matches!(self.board.status(), Status::Ready | Status::Playing) {
            return;
        }
        let Hit::Cell(index) = state.hover else {
            return;
        };
        let cell = self.board.cell(index);
        if cell.revealed {
            return;
        }
        let col = index % self.board.width();
        let row = index / self.board.width();
        let x = self.layout.board.x + col as f32 * CELL;
        let y = self.layout.board.y + row as f32 * CELL;

        let pressed = !state.suppress
            && match (state.left_cell, state.right_cell) {
                (Some(_), _) if state.left_can_reveal => true,
                (_, Some(right)) => state.hover == Hit::Cell(right),
                _ => false,
            };

        let tile = rrect(x + 0.5, y + 0.5, CELL - 1.0, CELL - 1.0, 2.5);
        if pressed {
            draw_hidden_tile(frame, x, y, true);
        } else {
            frame.fill(&tile, rgba(255, 255, 255, 0.20));
            frame.stroke(
                &tile,
                Stroke::default()
                    .with_color(rgba(255, 255, 255, 0.28))
                    .with_width(1.0),
            );
        }
    }
}

impl canvas::Program<Message> for BoardCanvas<'_> {
    type State = Interaction;

    fn update(
        &self,
        state: &mut Interaction,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        state.sync(self.generation);

        let canvas::Event::Mouse(mouse_event) = event else {
            return None;
        };

        let hit = match cursor.position_in(bounds) {
            Some(point) => hit_test(&self.layout, point),
            None => Hit::Outside,
        };

        match mouse_event {
            mouse::Event::CursorMoved { .. } => {
                if state.hover != hit {
                    state.hover = hit;
                    if hit == Hit::Outside {
                        state.clear_presses();
                    }
                    return Some(canvas::Action::request_redraw());
                }
                None
            }
            mouse::Event::CursorLeft => {
                let changed =
                    state.hover != Hit::Outside || state.pressing_board() || state.left_face;
                state.hover = Hit::Outside;
                state.clear_presses();
                if changed {
                    Some(canvas::Action::request_redraw())
                } else {
                    None
                }
            }
            mouse::Event::ButtonPressed(button) => {
                state.hover = hit;
                self.handle_press(state, hit, *button)
            }
            mouse::Event::ButtonReleased(button) => {
                state.hover = hit;
                self.handle_release(state, hit, *button)
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Interaction,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let fresh = Interaction::new(self.generation);
        let state = if state.generation == self.generation {
            state
        } else {
            &fresh
        };

        let header_sig = self.header_signature(state);
        if state.header_sig.get() != header_sig {
            state.header_sig.set(header_sig);
            state.header_cache.clear();
        }
        let header = state.header_cache.draw(renderer, bounds.size(), |frame| {
            self.draw_header(frame, state)
        });

        let board_sig = self.board.revision();
        if state.board_sig.get() != board_sig {
            state.board_sig.set(board_sig);
            state.board_cache.clear();
        }
        let board = state.board_cache.draw(renderer, bounds.size(), |frame| {
            self.draw_board_static(frame)
        });

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        self.draw_dynamic(&mut frame, state, Instant::now());

        vec![header, board, frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Interaction,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        match cursor.position_in(bounds) {
            Some(point) if hit_test(&self.layout, point) == Hit::Face => {
                mouse::Interaction::Pointer
            }
            _ => mouse::Interaction::None,
        }
    }
}

// -------------------------------------------------------------------------
// Face
// -------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Face {
    Normal,
    Surprised,
    Dead,
    Cool,
}

impl Face {
    fn code(self) -> u64 {
        match self {
            Face::Normal => 0,
            Face::Surprised => 1,
            Face::Dead => 2,
            Face::Cool => 3,
        }
    }
}

fn draw_face(frame: &mut canvas::Frame, center: Point, radius: f32, face: Face, pressed: bool) {
    let c = if pressed {
        Point::new(center.x, center.y + 1.2)
    } else {
        center
    };
    let r = radius;

    // Drop shadow
    frame.fill(
        &Path::circle(Point::new(c.x, c.y + 1.6), r + 2.2),
        rgba(0, 0, 0, 0.35),
    );
    // Golden rim
    frame.fill(
        &Path::circle(c, r + 1.3),
        vgrad(
            c.x - r,
            c.y - r,
            r * 2.0,
            r * 2.0 + 2.6,
            rgb(0xff, 0xf3, 0xb4),
            rgb(0xc2, 0x82, 0x00),
        ),
    );
    // Face
    frame.fill(
        &Path::circle(c, r),
        vgrad(
            c.x - r,
            c.y - r,
            r * 2.0,
            r * 2.0,
            if pressed {
                rgb(0xff, 0xe2, 0x74)
            } else {
                rgb(0xff, 0xec, 0x8a)
            },
            rgb(0xf4, 0xb0, 0x1a),
        ),
    );
    // Inner rim shade
    frame.stroke(
        &Path::circle(c, r - 0.7),
        Stroke::default()
            .with_color(rgba(150, 90, 0, 0.42))
            .with_width(1.1),
    );
    // Gloss highlight
    frame.fill(
        &Path::circle(Point::new(c.x - r * 0.32, c.y - r * 0.42), r * 0.30),
        rgba(255, 255, 255, 0.32),
    );

    let ink = rgb(0x2b, 0x1c, 0x00);
    let cx = c.x;
    let cy = c.y;

    match face {
        Face::Normal => {
            frame.fill(
                &Path::circle(Point::new(cx - r * 0.34, cy - r * 0.16), r * 0.13),
                ink,
            );
            frame.fill(
                &Path::circle(Point::new(cx + r * 0.34, cy - r * 0.16), r * 0.13),
                ink,
            );
            draw_smile(frame, cx, cy, r, ink);
        }
        Face::Surprised => {
            frame.fill(
                &Path::circle(Point::new(cx - r * 0.33, cy - r * 0.20), r * 0.16),
                ink,
            );
            frame.fill(
                &Path::circle(Point::new(cx + r * 0.33, cy - r * 0.20), r * 0.16),
                ink,
            );
            frame.fill(
                &Path::circle(Point::new(cx - r * 0.29, cy - r * 0.25), r * 0.045),
                rgba(255, 255, 255, 0.75),
            );
            frame.fill(
                &Path::circle(Point::new(cx + r * 0.37, cy - r * 0.25), r * 0.045),
                rgba(255, 255, 255, 0.75),
            );
            frame.fill(&Path::circle(Point::new(cx, cy + r * 0.44), r * 0.20), ink);
            frame.fill(
                &Path::circle(Point::new(cx, cy + r * 0.47), r * 0.11),
                rgb(0x6b, 0x24, 0x18),
            );
        }
        Face::Dead => {
            let s = r * 0.17;
            for side in [-1.0f32, 1.0] {
                let ex = cx + side * r * 0.33;
                let ey = cy - r * 0.14;
                let line_a = Path::line(Point::new(ex - s, ey - s), Point::new(ex + s, ey + s));
                let line_b = Path::line(Point::new(ex - s, ey + s), Point::new(ex + s, ey - s));
                frame.stroke(&line_a, ink_stroke(ink, 2.0));
                frame.stroke(&line_b, ink_stroke(ink, 2.0));
            }
            let frown = Path::new(|p| {
                p.move_to(Point::new(cx - r * 0.42, cy + r * 0.66));
                p.quadratic_curve_to(
                    Point::new(cx, cy + r * 0.10),
                    Point::new(cx + r * 0.42, cy + r * 0.66),
                );
            });
            frame.stroke(&frown, ink_stroke(ink, 2.0));
        }
        Face::Cool => {
            let lens_w = r * 0.56;
            let lens_h = r * 0.42;
            let lens_y = cy - r * 0.34;
            let left = rrect(cx - r * 0.64, lens_y, lens_w, lens_h, r * 0.14);
            let right = rrect(cx + r * 0.08, lens_y, lens_w, lens_h, r * 0.14);
            let glass = rgb(0x17, 0x18, 0x1f);
            frame.fill(&left, glass);
            frame.fill(&right, glass);
            frame.stroke(
                &Path::line(
                    Point::new(cx - r * 0.08, lens_y + r * 0.18),
                    Point::new(cx + r * 0.08, lens_y + r * 0.18),
                ),
                ink_stroke(glass, r * 0.11),
            );
            frame.stroke(
                &Path::line(
                    Point::new(cx - r * 0.64, lens_y + r * 0.14),
                    Point::new(cx - r * 0.88, lens_y + r * 0.04),
                ),
                ink_stroke(glass, r * 0.09),
            );
            frame.stroke(
                &Path::line(
                    Point::new(cx + r * 0.64, lens_y + r * 0.14),
                    Point::new(cx + r * 0.88, lens_y + r * 0.04),
                ),
                ink_stroke(glass, r * 0.09),
            );
            // Lens glints
            let glint = rgba(255, 255, 255, 0.35);
            frame.stroke(
                &Path::line(
                    Point::new(cx - r * 0.51, lens_y + r * 0.11),
                    Point::new(cx - r * 0.31, lens_y + r * 0.11),
                ),
                ink_stroke(glint, 1.1),
            );
            frame.stroke(
                &Path::line(
                    Point::new(cx + r * 0.21, lens_y + r * 0.11),
                    Point::new(cx + r * 0.41, lens_y + r * 0.11),
                ),
                ink_stroke(glint, 1.1),
            );
            draw_smile(frame, cx, cy, r, ink);
        }
    }
}

fn draw_smile(frame: &mut canvas::Frame, cx: f32, cy: f32, r: f32, ink: Color) {
    let smile = Path::new(|p| {
        p.move_to(Point::new(cx - r * 0.44, cy + r * 0.18));
        p.quadratic_curve_to(
            Point::new(cx, cy + r * 0.78),
            Point::new(cx + r * 0.44, cy + r * 0.18),
        );
    });
    frame.stroke(&smile, ink_stroke(ink, 2.0));
}

fn ink_stroke<'a>(color: Color, width: f32) -> Stroke<'a> {
    Stroke::default()
        .with_color(color)
        .with_width(width)
        .with_line_cap(canvas::LineCap::Round)
        .with_line_join(canvas::LineJoin::Round)
}

// -------------------------------------------------------------------------
// Numbers, flag, question mark, mine
// -------------------------------------------------------------------------

struct Glyphs {
    digits: [Vec<Path>; 8],
    question: Vec<Path>,
}

fn bold_font() -> Font {
    Font {
        weight: Weight::Bold,
        ..Font::DEFAULT
    }
}

fn outline_glyph(content: &str, size: f32) -> Vec<Path> {
    let mut paths = Vec::new();
    let text = Text {
        content: content.to_string(),
        position: Point::ORIGIN,
        color: Color::BLACK,
        size: Pixels(size),
        font: bold_font(),
        align_x: Horizontal::Center.into(),
        align_y: Vertical::Center,
        ..Text::default()
    };
    text.draw_with(|path, _| paths.push(path));
    paths
}

fn glyphs() -> &'static Glyphs {
    static GLYPHS: OnceLock<Glyphs> = OnceLock::new();
    GLYPHS.get_or_init(|| {
        let digits = std::array::from_fn(|i| {
            let ch = (b'1' + i as u8) as char;
            outline_glyph(&ch.to_string(), 17.5)
        });
        let question = outline_glyph("?", 16.5);
        Glyphs { digits, question }
    })
}

fn draw_glyph(frame: &mut canvas::Frame, paths: &[Path], center: Point, color: Color, alpha: f32) {
    let color = color.scale_alpha(alpha);
    frame.with_save(|frame| {
        frame.translate(Vector::new(center.x, center.y));
        for path in paths {
            frame.fill(path, color);
        }
    });
}

fn draw_number(frame: &mut canvas::Frame, x: f32, y: f32, value: u8, alpha: f32) {
    if !(1..=8).contains(&value) {
        return;
    }
    let paths = &glyphs().digits[(value - 1) as usize];
    draw_glyph(
        frame,
        paths,
        Point::new(x + CELL / 2.0, y + CELL / 2.0 + GLYPH_SHIFT_Y),
        NUMBER_COLORS[value as usize],
        alpha,
    );
}

fn draw_question(frame: &mut canvas::Frame, x: f32, y: f32) {
    draw_glyph(
        frame,
        &glyphs().question,
        Point::new(x + CELL / 2.0, y + CELL / 2.0),
        QUESTION_COLOR,
        1.0,
    );
}

fn draw_flag(frame: &mut canvas::Frame, x: f32, y: f32) {
    let cx = x + CELL / 2.0;
    let pole_x = cx - 2.6;

    // Base
    frame.fill(
        &rrect(cx - 7.0, y + 18.0, 13.6, 2.9, 1.4),
        vgrad(
            cx - 7.0,
            y + 18.0,
            13.6,
            2.9,
            rgb(0x4c, 0x4e, 0x5a),
            rgb(0x1b, 0x1c, 0x24),
        ),
    );
    frame.fill(
        &rrect(cx - 5.6, y + 18.25, 10.8, 0.9, 0.45),
        rgba(255, 255, 255, 0.28),
    );

    // Pole
    frame.stroke(
        &Path::line(Point::new(pole_x, y + 5.4), Point::new(pole_x, y + 18.6)),
        ink_stroke(rgb(0x2f, 0x30, 0x38), 2.2),
    );
    frame.stroke(
        &Path::line(
            Point::new(pole_x - 0.45, y + 7.0),
            Point::new(pole_x - 0.45, y + 17.0),
        ),
        ink_stroke(rgba(255, 255, 255, 0.30), 0.8),
    );

    // Red flag
    let flag = Path::new(|p| {
        p.move_to(Point::new(pole_x + 0.8, y + 5.0));
        p.line_to(Point::new(cx + 8.7, y + 8.7));
        p.line_to(Point::new(pole_x + 0.8, y + 12.4));
        p.close();
    });
    frame.fill(
        &flag,
        vgrad(
            cx - 2.0,
            y + 5.0,
            11.0,
            7.6,
            rgb(0xff, 0x76, 0x5e),
            rgb(0xcb, 0x18, 0x0c),
        ),
    );
    frame.stroke(
        &flag,
        Stroke::default()
            .with_color(rgba(0x7c, 0x0d, 0x06, 0.55))
            .with_width(0.8),
    );
    let shine = Path::line(
        Point::new(pole_x + 1.8, y + 6.2),
        Point::new(pole_x + 5.8, y + 8.1),
    );
    frame.stroke(&shine, ink_stroke(rgba(255, 255, 255, 0.35), 1.0));
}

fn draw_mine(frame: &mut canvas::Frame, cx: f32, cy: f32, radius: f32) {
    let spike = rgb(0x1a, 0x1c, 0x24);
    let spikes = 8;
    for k in 0..spikes {
        let angle = std::f32::consts::FRAC_PI_4 * k as f32 + std::f32::consts::FRAC_PI_8;
        let dir = Vector::new(angle.cos(), angle.sin());
        let from = Point::new(cx, cy) + dir * (radius * 0.30);
        let to = Point::new(cx, cy) + dir * (radius * 1.42);
        frame.stroke(
            &Path::line(from, to),
            Stroke::default()
                .with_color(spike)
                .with_width(radius * 0.30)
                .with_line_cap(canvas::LineCap::Round),
        );
    }

    frame.fill(
        &Path::circle(Point::new(cx, cy), radius),
        vgrad(
            cx - radius,
            cy - radius,
            radius * 2.0,
            radius * 2.0,
            rgb(0x70, 0x7a, 0x8a),
            rgb(0x0e, 0x10, 0x16),
        ),
    );
    frame.stroke(
        &Path::circle(Point::new(cx, cy), radius - 0.4),
        Stroke::default()
            .with_color(rgba(0, 0, 0, 0.55))
            .with_width(0.8),
    );
    frame.fill(
        &Path::circle(
            Point::new(cx - radius * 0.33, cy - radius * 0.36),
            radius * 0.26,
        ),
        rgba(255, 255, 255, 0.82),
    );
    frame.fill(
        &Path::circle(
            Point::new(cx + radius * 0.34, cy - radius * 0.46),
            radius * 0.11,
        ),
        rgba(255, 255, 255, 0.50),
    );
}

fn draw_red_x(frame: &mut canvas::Frame, cx: f32, cy: f32) {
    let s = 5.2;
    let a = Path::line(Point::new(cx - s, cy - s), Point::new(cx + s, cy + s));
    let b = Path::line(Point::new(cx - s, cy + s), Point::new(cx + s, cy - s));

    for line in [&a, &b] {
        frame.stroke(
            line,
            Stroke::default()
                .with_color(rgba(0x76, 0x09, 0x04, 0.85))
                .with_width(3.6)
                .with_line_cap(canvas::LineCap::Round),
        );
        frame.stroke(
            line,
            Stroke::default()
                .with_color(rgb(0xff, 0x3d, 0x30))
                .with_width(2.0)
                .with_line_cap(canvas::LineCap::Round),
        );
    }
}

// -------------------------------------------------------------------------
// Tiles and backgrounds
// -------------------------------------------------------------------------

fn draw_hidden_tile(frame: &mut canvas::Frame, x: f32, y: f32, pressed: bool) {
    let tile = rrect(x + 0.5, y + 0.5, CELL - 1.0, CELL - 1.0, 2.5);

    if pressed {
        frame.fill(
            &tile,
            vgrad(x, y, CELL, CELL, TILE_PRESSED_TOP, TILE_PRESSED_BOTTOM),
        );
        frame.stroke(
            &tile,
            Stroke::default()
                .with_color(rgba(0x5c, 0x7d, 0xa2, 0.9))
                .with_width(1.0),
        );
        frame.stroke(
            &rrect(x + 1.5, y + 1.5, CELL - 3.0, CELL - 3.0, 2.0),
            Stroke::default()
                .with_color(rgba(0, 0, 0, 0.12))
                .with_width(1.0),
        );
        return;
    }

    let grad = gradient::Linear::new(Point::new(x, y), Point::new(x, y + CELL))
        .add_stop(0.0, TILE_TOP)
        .add_stop(0.5, TILE_MID)
        .add_stop(1.0, TILE_BOTTOM);
    frame.fill(&tile, grad);
    frame.stroke(
        &tile,
        Stroke::default().with_color(TILE_BORDER).with_width(1.0),
    );

    // Top / left highlights and a faint bottom shade give the raised bevel.
    let top = Path::line(
        Point::new(x + 2.6, y + 1.6),
        Point::new(x + CELL - 2.6, y + 1.6),
    );
    frame.stroke(
        &top,
        Stroke::default()
            .with_color(rgba(255, 255, 255, 0.85))
            .with_width(1.0)
            .with_line_cap(canvas::LineCap::Round),
    );
    let left = Path::line(
        Point::new(x + 1.6, y + 2.6),
        Point::new(x + 1.6, y + CELL - 3.2),
    );
    frame.stroke(
        &left,
        Stroke::default()
            .with_color(rgba(255, 255, 255, 0.45))
            .with_width(1.0)
            .with_line_cap(canvas::LineCap::Round),
    );
    let bottom = Path::line(
        Point::new(x + 2.6, y + CELL - 1.8),
        Point::new(x + CELL - 2.6, y + CELL - 1.8),
    );
    frame.stroke(
        &bottom,
        Stroke::default()
            .with_color(rgba(0x4a, 0x6d, 0x96, 0.35))
            .with_width(1.0)
            .with_line_cap(canvas::LineCap::Round),
    );
}

fn draw_flat_bg(frame: &mut canvas::Frame, x: f32, y: f32) {
    frame.fill_rectangle(
        Point::new(x, y),
        Size::new(CELL, CELL),
        vgrad(x, y, CELL, CELL, REVEALED_TOP, REVEALED_BOTTOM),
    );
    frame.fill_rectangle(
        Point::new(x, y + CELL - 1.0),
        Size::new(CELL, 1.0),
        GRID_LINE,
    );
    frame.fill_rectangle(
        Point::new(x + CELL - 1.0, y),
        Size::new(1.0, CELL),
        GRID_LINE,
    );
    frame.fill_rectangle(Point::new(x, y), Size::new(CELL - 1.0, 1.0), GRID_HIGHLIGHT);
    frame.fill_rectangle(Point::new(x, y), Size::new(1.0, CELL - 1.0), GRID_HIGHLIGHT);
}

// -------------------------------------------------------------------------
// Seven-segment display
// -------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Digit {
    Value(u8),
    Minus,
}

fn display_timer(seconds: u64) -> [Digit; 3] {
    let value = seconds.min(999) as u8;
    [
        Digit::Value(value / 100),
        Digit::Value((value / 10) % 10),
        Digit::Value(value % 10),
    ]
}

fn display_mines(remaining: i32) -> [Digit; 3] {
    if remaining < 0 {
        let abs = remaining.unsigned_abs().min(99) as u8;
        [Digit::Minus, Digit::Value(abs / 10), Digit::Value(abs % 10)]
    } else {
        let value = remaining.min(999) as u8;
        [
            Digit::Value(value / 100),
            Digit::Value((value / 10) % 10),
            Digit::Value(value % 10),
        ]
    }
}

fn draw_seven_seg(
    frame: &mut canvas::Frame,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    thickness: f32,
    digit: u8,
) {
    const SEGMENTS: [[u8; 7]; 10] = [
        [1, 1, 1, 1, 1, 1, 0], // 0
        [0, 1, 1, 0, 0, 0, 0], // 1
        [1, 1, 0, 1, 1, 0, 1], // 2
        [1, 1, 1, 1, 0, 0, 1], // 3
        [0, 1, 1, 0, 0, 1, 1], // 4
        [1, 0, 1, 1, 0, 1, 1], // 5
        [1, 0, 1, 1, 1, 1, 1], // 6
        [1, 1, 1, 0, 0, 0, 0], // 7
        [1, 1, 1, 1, 1, 1, 1], // 8
        [1, 1, 1, 1, 0, 1, 1], // 9
    ];

    let segments = SEGMENTS[(digit % 10) as usize];
    let half = h / 2.0;
    let t = thickness;
    let horizontal_w = w - 2.0 * t;
    let vertical_h = half - 1.35 * t;

    // (x, y, w, h) for a, b, c, d, e, f, g
    let positions: [(f32, f32, f32, f32); 7] = [
        (x + t, y, horizontal_w, t),                     // a: top
        (x + w - t, y + 0.8 * t, t, vertical_h),         // b: top right
        (x + w - t, y + half + 0.55 * t, t, vertical_h), // c: bottom right
        (x + t, y + h - t, horizontal_w, t),             // d: bottom
        (x, y + half + 0.55 * t, t, vertical_h),         // e: bottom left
        (x, y + 0.8 * t, t, vertical_h),                 // f: top left
        (x + t, y + half - t / 2.0, horizontal_w, t),    // g: middle
    ];

    for (segment, &(sx, sy, sw, sh)) in segments.iter().zip(positions.iter()) {
        if *segment == 0 {
            continue;
        }
        let radius = sh.min(sw) / 2.0;
        frame.fill(
            &rrect(sx - 0.7, sy - 0.7, sw + 1.4, sh + 1.4, radius + 0.7),
            LED_GLOW,
        );
        frame.fill(&rrect(sx, sy, sw, sh, radius), LED_ON);
    }
}

// -------------------------------------------------------------------------
// Small helpers
// -------------------------------------------------------------------------

fn rrect(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Path {
    Path::rounded_rectangle(Point::new(x, y), Size::new(w, h), Radius::new(radius))
}

fn vgrad(x: f32, y: f32, w: f32, h: f32, top: Color, bottom: Color) -> gradient::Linear {
    gradient::Linear::new(Point::new(x + w / 2.0, y), Point::new(x + w / 2.0, y + h))
        .add_stop(0.0, top)
        .add_stop(1.0, bottom)
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::from_rgba(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

fn hash_u64(acc: u64, value: u64) -> u64 {
    (acc ^ value)
        .wrapping_mul(0x100_0000_01b3)
        .rotate_left(13)
        .wrapping_add(0x9e37_79b9_7f4a_7c15)
}
