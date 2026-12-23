mod anim;
mod board;
mod game;
mod rng;
mod stats;
mod store;
mod ui;

use std::time::{Duration, Instant};

use iced::widget::{
    Stack, button, canvas, checkbox, column, container, mouse_area, opaque, row, space, text,
};
use iced::{Element as IcedElement, Length, Padding, Subscription, Task, Theme, alignment, window};

use anim::RevealAnim;
use board::{BoardCanvas, Layout, MENU_H, TIP_H};
use game::{
    Board, Config, Difficulty, MAX_HEIGHT, MAX_WIDTH, MIN_HEIGHT, MIN_MINES, MIN_WIDTH,
    RevealOutcome, RevealStep, Status, max_mines, sanitize_custom,
};
use rng::Rng;
use stats::Stats;
use store::{Options, Persisted};

type Element<'a> = IcedElement<'a, Message>;

const TIPS: [&str; 5] = [
    "左键翻开方块，第一下总是安全的",
    "右键插旗，再次右键可切换标记",
    "数字表示周围 8 格中的地雷数",
    "同时按左右键或按中键可和弦翻开",
    "翻开所有非地雷方块即可获胜",
];

fn main() -> iced::Result {
    let size = Layout::new(game::BEGINNER.width, game::BEGINNER.height).window_size();

    iced::application(App::new, App::update, App::view)
        .title("扫雷")
        .theme(|_: &App| Theme::Light)
        .window(window::Settings {
            size,
            resizable: false,
            icon: ui::app_icon(),
            ..window::Settings::default()
        })
        .centered()
        .subscription(App::subscription)
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuKind {
    Game,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dialog {
    Statistics,
    Options,
    Custom,
    Help,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CustomField {
    Width,
    Height,
    Mines,
}

#[derive(Debug, Clone)]
enum Message {
    Reveal(usize),
    ToggleMark(usize),
    Chord(usize),
    NewGame,
    KeyNewGame,
    KeyEscape,
    TimerTick,
    AnimTick,
    WindowId(Option<window::Id>),
    MenuClick(MenuKind),
    CloseMenu,
    SetDifficulty(Difficulty),
    OpenDialog(Dialog),
    CloseDialog,
    ToggleQuestionMarks(bool),
    ToggleAnimations(bool),
    ToggleTips(bool),
    AdjustCustom(CustomField, i32),
    ConfirmCustom,
    ResetStats,
    Exit,
}

enum MenuRow {
    Item {
        label: String,
        detail: Option<String>,
        checked: bool,
        message: Message,
    },
    Header(&'static str),
    Separator,
}

#[derive(Debug, Clone, Copy, Default)]
struct Timer {
    started_at: Option<Instant>,
    ended_at: Option<Instant>,
}

impl Timer {
    fn start(&mut self) {
        if self.started_at.is_none() {
            self.started_at = Some(Instant::now());
        }
    }

    fn stop(&mut self) {
        if self.started_at.is_some() && self.ended_at.is_none() {
            self.ended_at = Some(Instant::now());
        }
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn is_running(&self) -> bool {
        self.started_at.is_some() && self.ended_at.is_none()
    }

    /// Displayed seconds: 0 before the first reveal, otherwise starting at 1.
    fn seconds(&self) -> u64 {
        let Some(start) = self.started_at else {
            return 0;
        };
        let end = self.ended_at.unwrap_or_else(Instant::now);
        (end.saturating_duration_since(start).as_secs() + 1).min(999)
    }
}

struct App {
    board: Board,
    difficulty: Difficulty,
    custom: Config,
    custom_draft: Config,
    options: Options,
    stats: Stats,
    rng: Rng,
    timer: Timer,
    anim: Option<RevealAnim>,
    last_new_record: bool,
    generation: u64,
    tip_index: usize,
    menu: Option<MenuKind>,
    dialog: Option<Dialog>,
    window_id: Option<window::Id>,
}

impl App {
    fn new() -> (Self, Task<Message>) {
        let persisted = Persisted::load();

        let app = Self {
            board: Board::new(game::BEGINNER),
            difficulty: Difficulty::Beginner,
            custom: persisted.custom,
            custom_draft: persisted.custom,
            options: persisted.options,
            stats: persisted.stats,
            rng: Rng::from_entropy(),
            timer: Timer::default(),
            anim: None,
            last_new_record: false,
            generation: 0,
            tip_index: 0,
            menu: None,
            dialog: None,
            window_id: None,
        };

        (app, window::latest().map(Message::WindowId))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Reveal(index) => {
                if self.dialog.is_none() && self.menu.is_none() {
                    self.do_reveal(index);
                }
                Task::none()
            }
            Message::ToggleMark(index) => {
                if self.dialog.is_none() && self.menu.is_none() {
                    self.board.toggle_mark(index, self.options.question_marks);
                }
                Task::none()
            }
            Message::Chord(index) => {
                if self.dialog.is_none() && self.menu.is_none() {
                    self.do_chord(index);
                }
                Task::none()
            }
            Message::NewGame => {
                self.start_new_game();
                Task::none()
            }
            Message::KeyNewGame => {
                if self.dialog.is_none() {
                    self.start_new_game();
                }
                Task::none()
            }
            Message::KeyEscape => {
                if self.dialog.is_some() {
                    self.dialog = None;
                } else {
                    self.menu = None;
                }
                Task::none()
            }
            Message::TimerTick => Task::none(),
            Message::AnimTick => {
                if self
                    .anim
                    .as_ref()
                    .is_some_and(|anim| anim.is_finished(Instant::now()))
                {
                    self.anim = None;
                }
                Task::none()
            }
            Message::WindowId(id) => {
                if let Some(id) = id {
                    self.window_id = Some(id);
                }
                self.resize_window()
            }
            Message::MenuClick(kind) => {
                if self.dialog.is_none() {
                    self.menu = if self.menu == Some(kind) {
                        None
                    } else {
                        Some(kind)
                    };
                }
                Task::none()
            }
            Message::CloseMenu => {
                self.menu = None;
                Task::none()
            }
            Message::SetDifficulty(difficulty) => {
                self.difficulty = difficulty;
                self.start_new_game();
                self.dialog = None;
                self.resize_window()
            }
            Message::OpenDialog(dialog) => {
                self.menu = None;
                if dialog == Dialog::Custom {
                    self.custom_draft = sanitize_custom(self.custom);
                }
                self.dialog = Some(dialog);
                Task::none()
            }
            Message::CloseDialog => {
                self.dialog = None;
                Task::none()
            }
            Message::ToggleQuestionMarks(value) => {
                self.options.question_marks = value;
                self.persist();
                Task::none()
            }
            Message::ToggleAnimations(value) => {
                self.options.animations = value;
                if !value {
                    self.anim = None;
                }
                self.persist();
                Task::none()
            }
            Message::ToggleTips(value) => {
                self.options.tips = value;
                self.persist();
                Task::none()
            }
            Message::AdjustCustom(field, delta) => {
                let mut draft = sanitize_custom(self.custom_draft);
                match field {
                    CustomField::Width => {
                        draft.width = step(draft.width, delta, MIN_WIDTH, MAX_WIDTH);
                    }
                    CustomField::Height => {
                        draft.height = step(draft.height, delta, MIN_HEIGHT, MAX_HEIGHT);
                    }
                    CustomField::Mines => {
                        draft.mines = step(
                            draft.mines,
                            delta,
                            MIN_MINES,
                            max_mines(draft.width, draft.height),
                        );
                    }
                }
                self.custom_draft = sanitize_custom(draft);
                Task::none()
            }
            Message::ConfirmCustom => {
                self.custom = sanitize_custom(self.custom_draft);
                self.custom_draft = self.custom;
                self.difficulty = Difficulty::Custom;
                self.dialog = None;
                self.start_new_game();
                self.persist();
                self.resize_window()
            }
            Message::ResetStats => {
                self.stats.reset();
                self.persist();
                Task::none()
            }
            Message::Exit => iced::exit(),
        }
    }

    fn start_new_game(&mut self) {
        let config = self.difficulty.config(self.custom);
        self.board = Board::new(config);
        self.timer.reset();
        self.anim = None;
        self.last_new_record = false;
        self.generation = self.generation.wrapping_add(1);
        self.tip_index = self.tip_index.wrapping_add(1);
        self.menu = None;
    }

    fn do_reveal(&mut self, index: usize) {
        let was_ready = self.board.status() == Status::Ready;
        let outcome = self.board.reveal(index, &mut self.rng);
        if outcome == RevealOutcome::Ignored {
            return;
        }
        if was_ready {
            self.timer.start();
        }
        self.apply_outcome(outcome);
    }

    fn do_chord(&mut self, index: usize) {
        let outcome = self.board.chord(index);
        if outcome == RevealOutcome::Ignored {
            return;
        }
        self.apply_outcome(outcome);
    }

    fn apply_outcome(&mut self, outcome: RevealOutcome) {
        match outcome {
            RevealOutcome::Ignored => {}
            RevealOutcome::Revealed(steps) => self.start_anim(steps),
            RevealOutcome::Won(steps) => {
                self.timer.stop();
                self.start_anim(steps);

                let seconds = self.timer.seconds();
                let mut new_record = false;
                if let Some(preset) = self.difficulty.preset_index() {
                    new_record = self.stats.get_mut(preset).record_win(seconds);
                }
                self.last_new_record = new_record;
                self.persist();
            }
            RevealOutcome::Lost { .. } => {
                self.timer.stop();
                self.anim = None;
                self.last_new_record = false;
                if let Some(preset) = self.difficulty.preset_index() {
                    self.stats.get_mut(preset).record_loss();
                }
                self.persist();
            }
        }
    }

    fn start_anim(&mut self, steps: Vec<RevealStep>) {
        if self.options.animations && !steps.is_empty() {
            self.anim = Some(RevealAnim::new(Instant::now(), &steps));
        } else {
            self.anim = None;
        }
    }

    fn persist(&self) {
        Persisted {
            stats: self.stats,
            options: self.options,
            custom: self.custom,
        }
        .save();
    }

    fn resize_window(&self) -> Task<Message> {
        let Some(id) = self.window_id else {
            return Task::none();
        };
        let layout = Layout::new(self.board.width(), self.board.height());
        window::resize(id, layout.window_size())
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![iced::event::listen_with(|event, status, _window| {
            if status == iced::event::Status::Captured {
                return None;
            }
            let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, .. }) = event else {
                return None;
            };
            match key.as_ref() {
                iced::keyboard::Key::Named(iced::keyboard::key::Named::F2) => {
                    Some(Message::KeyNewGame)
                }
                iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape) => {
                    Some(Message::KeyEscape)
                }
                _ => None,
            }
        })];

        if self
            .anim
            .as_ref()
            .is_some_and(|anim| !anim.is_finished(Instant::now()))
        {
            subscriptions
                .push(iced::time::every(Duration::from_millis(16)).map(|_| Message::AnimTick));
        }

        if self.board.status() == Status::Playing && self.timer.is_running() {
            subscriptions
                .push(iced::time::every(Duration::from_millis(200)).map(|_| Message::TimerTick));
        }

        Subscription::batch(subscriptions)
    }

    fn difficulty_summary(&self) -> String {
        let config = self.difficulty.config(self.custom);
        format!(
            "{} · {}×{} · {} 雷",
            self.difficulty.label(),
            config.width,
            config.height,
            config.mines
        )
    }

    fn status_text(&self) -> String {
        match self.board.status() {
            Status::Ready => {
                if self.options.tips {
                    TIPS[self.tip_index % TIPS.len()].to_string()
                } else {
                    self.difficulty_summary()
                }
            }
            Status::Playing => self.difficulty_summary(),
            Status::Won => {
                let seconds = self.timer.seconds();
                if self.last_new_record {
                    format!("新纪录！用时 {seconds} 秒")
                } else {
                    format!("胜利！用时 {seconds} 秒")
                }
            }
            Status::Lost => "很遗憾，踩到地雷了".to_string(),
        }
    }

    // ---------------------------------------------------------------------
    // View
    // ---------------------------------------------------------------------

    fn view(&self) -> Element<'_> {
        let layout = Layout::new(self.board.width(), self.board.height());

        let game = canvas(BoardCanvas {
            board: &self.board,
            layout,
            seconds: self.timer.seconds(),
            remaining: self.board.remaining_mines(),
            anim: self.anim.as_ref(),
            generation: self.generation,
        })
        .width(Length::Fixed(layout.canvas_w))
        .height(Length::Fixed(layout.canvas_h));

        let base = column![
            self.menu_bar(),
            container(game)
                .width(Length::Fill)
                .height(Length::Fixed(layout.canvas_h))
                .align_x(alignment::Horizontal::Center),
            self.status_bar(),
        ]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill);

        let mut layers: Stack<'_, Message> = Stack::new();
        layers = layers.push(
            container(base)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(ui::background),
        );

        if let Some(menu) = self.menu {
            layers = layers.push(self.menu_backdrop());
            layers = layers.push(self.menu_dropdown(menu));
        }

        if let Some(dialog) = self.dialog {
            layers = layers.push(opaque(
                container(space())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(ui::backdrop),
            ));
            let dialog_max_width = layout.canvas_w - 16.0;
            layers = layers.push(
                container(self.dialog_view(dialog, dialog_max_width))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center(Length::Fill),
            );
        }

        layers.width(Length::Fill).height(Length::Fill).into()
    }

    fn menu_bar(&self) -> Element<'_> {
        row![
            self.menu_title("游戏", MenuKind::Game),
            self.menu_title("帮助", MenuKind::Help),
        ]
        .spacing(2)
        .padding(Padding::default().left(6.0))
        .width(Length::Fill)
        .height(Length::Fixed(MENU_H))
        .align_y(alignment::Vertical::Center)
        .into()
    }

    fn menu_title<'a>(&self, label: &'a str, kind: MenuKind) -> Element<'a> {
        let active = self.menu == Some(kind);
        button(text(label).size(13.5))
            .style(move |_theme, status| ui::menu_title_style(status, active))
            .padding(
                Padding::default()
                    .top(3.0)
                    .bottom(3.0)
                    .left(10.0)
                    .right(10.0),
            )
            .on_press(Message::MenuClick(kind))
            .into()
    }

    fn menu_backdrop(&self) -> Element<'_> {
        let catcher = mouse_area(space().width(Length::Fill).height(Length::Fill))
            .on_press(Message::CloseMenu);
        let layer = container(catcher)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding::default().top(MENU_H));
        opaque(layer).into()
    }

    fn menu_dropdown(&self, kind: MenuKind) -> Element<'_> {
        let rows = match kind {
            MenuKind::Game => self.game_menu_rows(),
            MenuKind::Help => self.help_menu_rows(),
        };

        let mut list = column![]
            .spacing(1)
            .padding(Padding::default().top(4.0).bottom(4.0))
            .width(Length::Fill);
        for item in rows {
            list = list.push(self.menu_row(item));
        }

        let card = container(list)
            .width(Length::Fixed(246.0))
            .style(ui::menu_card)
            .clip(true);

        let left = match kind {
            MenuKind::Game => 6.0,
            MenuKind::Help => 58.0,
        };

        container(opaque(card))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Left)
            .align_y(alignment::Vertical::Top)
            .padding(Padding::default().top(MENU_H + 2.0).left(left))
            .into()
    }

    fn game_menu_rows(&self) -> Vec<MenuRow> {
        let custom = sanitize_custom(self.custom);

        vec![
            MenuRow::Item {
                label: "新游戏".into(),
                detail: Some("F2".into()),
                checked: false,
                message: Message::NewGame,
            },
            MenuRow::Separator,
            MenuRow::Header("更改难度"),
            MenuRow::Item {
                label: "初级".into(),
                detail: Some("9×9 · 10 雷".into()),
                checked: self.difficulty == Difficulty::Beginner,
                message: Message::SetDifficulty(Difficulty::Beginner),
            },
            MenuRow::Item {
                label: "中级".into(),
                detail: Some("16×16 · 40 雷".into()),
                checked: self.difficulty == Difficulty::Intermediate,
                message: Message::SetDifficulty(Difficulty::Intermediate),
            },
            MenuRow::Item {
                label: "高级".into(),
                detail: Some("30×16 · 99 雷".into()),
                checked: self.difficulty == Difficulty::Expert,
                message: Message::SetDifficulty(Difficulty::Expert),
            },
            MenuRow::Item {
                label: "自定义…".into(),
                detail: Some(format!(
                    "{}×{} · {} 雷",
                    custom.width, custom.height, custom.mines
                )),
                checked: self.difficulty == Difficulty::Custom,
                message: Message::OpenDialog(Dialog::Custom),
            },
            MenuRow::Separator,
            MenuRow::Item {
                label: "统计…".into(),
                detail: None,
                checked: false,
                message: Message::OpenDialog(Dialog::Statistics),
            },
            MenuRow::Item {
                label: "选项…".into(),
                detail: None,
                checked: false,
                message: Message::OpenDialog(Dialog::Options),
            },
            MenuRow::Separator,
            MenuRow::Item {
                label: "退出".into(),
                detail: None,
                checked: false,
                message: Message::Exit,
            },
        ]
    }

    fn help_menu_rows(&self) -> Vec<MenuRow> {
        vec![
            MenuRow::Item {
                label: "玩法说明…".into(),
                detail: None,
                checked: false,
                message: Message::OpenDialog(Dialog::Help),
            },
            MenuRow::Separator,
            MenuRow::Item {
                label: "关于扫雷…".into(),
                detail: None,
                checked: false,
                message: Message::OpenDialog(Dialog::About),
            },
        ]
    }

    fn menu_row(&self, row: MenuRow) -> Element<'_> {
        match row {
            MenuRow::Separator => container(
                container(space())
                    .width(Length::Fill)
                    .height(Length::Fixed(1.0))
                    .style(ui::menu_separator),
            )
            .padding(Padding::default().top(3.0).bottom(3.0).left(8.0).right(8.0))
            .into(),
            MenuRow::Header(label) => container(text(label).size(11.0).color(ui::MUTED))
                .padding(
                    Padding::default()
                        .top(5.0)
                        .bottom(2.0)
                        .left(14.0)
                        .right(10.0),
                )
                .into(),
            MenuRow::Item {
                label,
                detail,
                checked,
                message,
            } => {
                let mut content = row![
                    container(
                        text(if checked { "✓" } else { "" })
                            .size(13.0)
                            .color(ui::menu_check_color())
                    )
                    .width(Length::Fixed(18.0))
                    .align_x(alignment::Horizontal::Center),
                    text(label).size(13.5),
                ]
                .align_y(alignment::Vertical::Center);

                if let Some(detail) = detail {
                    content = content.push(space().width(Length::Fill));
                    content = content.push(text(detail).size(11.5).color(ui::MENU_DETAIL));
                }

                button(content)
                    .style(ui::menu_item_style)
                    .width(Length::Fill)
                    .padding(
                        Padding::default()
                            .top(5.0)
                            .bottom(5.0)
                            .left(6.0)
                            .right(12.0),
                    )
                    .on_press(message)
                    .into()
            }
        }
    }

    fn status_bar(&self) -> Element<'_> {
        container(text(self.status_text()).size(12.0).color(ui::SOFT_TEXT))
            .width(Length::Fill)
            .height(Length::Fixed(TIP_H))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .into()
    }

    fn dialog_view(&self, dialog: Dialog, max_width: f32) -> Element<'_> {
        match dialog {
            Dialog::Statistics => self.dialog_statistics(max_width),
            Dialog::Options => self.dialog_options(max_width),
            Dialog::Custom => self.dialog_custom(max_width),
            Dialog::Help => self.dialog_help(max_width),
            Dialog::About => self.dialog_about(max_width),
        }
    }

    fn dialog_options(&self, max_width: f32) -> Element<'_> {
        let options = column![
            checkbox(self.options.question_marks)
                .label("使用问号标记 (?)")
                .on_toggle(Message::ToggleQuestionMarks)
                .size(16.0)
                .text_size(13.0)
                .style(ui::checkbox_style),
            checkbox(self.options.animations)
                .label("显示动画（关闭可提高性能）")
                .on_toggle(Message::ToggleAnimations)
                .size(16.0)
                .text_size(13.0)
                .style(ui::checkbox_style),
            checkbox(self.options.tips)
                .label("显示提示")
                .on_toggle(Message::ToggleTips)
                .size(16.0)
                .text_size(13.0)
                .style(ui::checkbox_style),
        ]
        .spacing(12)
        .width(Length::Fill);

        let content = column![
            options,
            row![
                space().width(Length::Fill),
                dialog_button("确定", Message::CloseDialog, true)
            ],
        ]
        .spacing(16)
        .width(Length::Fill);

        dialog_card("选项", content.into(), 340.0_f32.min(max_width))
    }

    fn dialog_statistics(&self, max_width: f32) -> Element<'_> {
        let card_width = 430.0_f32.min(max_width);
        let inner = card_width - 32.0;
        let col_width = ((inner - 72.0) / 3.0).clamp(38.0, 100.0);
        let label_width = (inner - 3.0 * col_width).max(56.0);

        let records = &self.stats.records;
        let rows: [(&'static str, [String; 3]); 6] = [
            (
                "游戏局数",
                std::array::from_fn(|i| records[i].played.to_string()),
            ),
            (
                "获胜局数",
                std::array::from_fn(|i| records[i].won.to_string()),
            ),
            (
                "获胜百分比",
                std::array::from_fn(|i| format!("{}%", records[i].win_percentage())),
            ),
            (
                "最佳时间",
                std::array::from_fn(|i| match records[i].best_time {
                    Some(time) => format!("{time} 秒"),
                    None => "—".to_string(),
                }),
            ),
            (
                "当前连胜",
                std::array::from_fn(|i| records[i].current_streak.to_string()),
            ),
            (
                "最高连胜",
                std::array::from_fn(|i| records[i].best_streak.to_string()),
            ),
        ];

        let mut table = column![stat_row(
            "",
            ["初级".to_string(), "中级".to_string(), "高级".to_string()],
            true,
            label_width,
            col_width
        )]
        .spacing(6)
        .width(Length::Fill);

        table = table.push(
            container(space())
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(ui::rule),
        );

        for (label, values) in rows {
            table = table.push(stat_row(label, values, false, label_width, col_width));
        }

        let content = column![
            table,
            row![
                dialog_button("重置统计", Message::ResetStats, false),
                space().width(Length::Fill),
                dialog_button("确定", Message::CloseDialog, true)
            ]
            .spacing(8),
        ]
        .spacing(14)
        .width(Length::Fill);

        dialog_card("统计", content.into(), card_width)
    }

    fn dialog_custom(&self, max_width: f32) -> Element<'_> {
        let draft = self.custom_draft;
        let mines_max = max_mines(draft.width, draft.height);

        let fields = column![
            stepper_row(
                "高度",
                &format!("{MIN_HEIGHT} – {MAX_HEIGHT}"),
                draft.height,
                CustomField::Height
            ),
            stepper_row(
                "宽度",
                &format!("{MIN_WIDTH} – {MAX_WIDTH}"),
                draft.width,
                CustomField::Width
            ),
            stepper_row(
                "雷数",
                &format!("{MIN_MINES} – {mines_max}"),
                draft.mines,
                CustomField::Mines
            ),
        ]
        .spacing(10)
        .width(Length::Fill);

        let content = column![
            fields,
            row![
                space().width(Length::Fill),
                dialog_button("取消", Message::CloseDialog, false),
                dialog_button("确定", Message::ConfirmCustom, true)
            ]
            .spacing(8),
        ]
        .spacing(16)
        .width(Length::Fill);

        dialog_card("自定义难度", content.into(), 340.0_f32.min(max_width))
    }

    fn dialog_help(&self, max_width: f32) -> Element<'_> {
        const ITEMS: [&str; 6] = [
            "左键翻开方块，第一下总是安全的。",
            "右键插旗，再右键可切换问号或取消标记。",
            "数字表示其周围 8 格中地雷的数量。",
            "在数字上同时按左右键或按中键，可翻开周围方块。",
            "翻开所有非地雷方块即获胜，踩雷则失败。",
            "F2 开始新游戏，Esc 关闭菜单或对话框。",
        ];

        let mut list = column![].spacing(6).width(Length::Fill);
        for item in ITEMS {
            list = list.push(
                row![
                    text("•")
                        .size(12.5)
                        .color(ui::MUTED)
                        .width(Length::Fixed(10.0)),
                    text(item).size(12.5).color(ui::INK).width(Length::Fill),
                ]
                .align_y(alignment::Vertical::Top)
                .width(Length::Fill),
            );
        }

        let content = column![
            list,
            row![
                space().width(Length::Fill),
                dialog_button("确定", Message::CloseDialog, true)
            ],
        ]
        .spacing(12)
        .width(Length::Fill);

        dialog_card("玩法说明", content.into(), 470.0_f32.min(max_width))
    }

    fn dialog_about(&self, max_width: f32) -> Element<'_> {
        let content = column![
            text("扫雷 · icesweep")
                .size(20.0)
                .color(ui::INK)
                .font(ui::bold_font()),
            text("使用 Rust 与 iced 构建的 Windows 7 风格扫雷游戏。")
                .size(13.0)
                .color(ui::INK)
                .width(Length::Fill),
            text("包含初级、中级、高级与自定义难度，问号标记，和弦翻开，计时器与雷数计数，统计与选项，并会自动保存你的成绩。")
                .size(12.0)
                .color(ui::MUTED)
                .width(Length::Fill),
            row![
                space().width(Length::Fill),
                dialog_button("确定", Message::CloseDialog, true)
            ],
        ]
        .spacing(10)
        .width(Length::Fill);

        dialog_card("关于扫雷", content.into(), 430.0_f32.min(max_width))
    }
}

fn step(value: usize, delta: i32, min: usize, max: usize) -> usize {
    (value as i64 + delta as i64).clamp(min as i64, max as i64) as usize
}

fn dialog_button<'a>(label: &'a str, message: Message, primary: bool) -> Element<'a> {
    button(text(label).size(13.0))
        .padding(
            Padding::default()
                .top(6.0)
                .bottom(6.0)
                .left(14.0)
                .right(14.0),
        )
        .style(ui::dialog_button_style(primary))
        .on_press(message)
        .into()
}

fn dialog_card<'a>(title: &'a str, body: Element<'a>, width: f32) -> Element<'a> {
    container(
        column![
            text(title).size(16.0).color(ui::INK).font(ui::bold_font()),
            container(space())
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(ui::rule),
            body,
        ]
        .spacing(10)
        .width(Length::Fill),
    )
    .width(Length::Fixed(width))
    .padding(
        Padding::default()
            .top(14.0)
            .bottom(14.0)
            .left(16.0)
            .right(16.0),
    )
    .style(ui::dialog_card)
    .into()
}

fn stat_row<'a>(
    label: &'a str,
    values: [String; 3],
    header: bool,
    label_width: f32,
    col_width: f32,
) -> Element<'a> {
    let color = if header { ui::MUTED } else { ui::INK };

    let mut row =
        row![container(text(label).size(12.5).color(color)).width(Length::Fixed(label_width))]
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill);

    for value in values {
        row = row.push(
            container(text(value).size(12.5).color(color))
                .width(Length::Fixed(col_width))
                .align_x(alignment::Horizontal::Center),
        );
    }

    row.into()
}

fn stepper_row<'a>(label: &'a str, hint: &str, value: usize, field: CustomField) -> Element<'a> {
    let label_column = column![
        text(label).size(13.0).color(ui::INK),
        text(hint.to_string()).size(10.5).color(ui::MUTED),
    ]
    .spacing(1);

    let control = row![
        stepper_button("-", Message::AdjustCustom(field, -1)),
        container(text(value.to_string()).size(14.5).color(ui::INK))
            .width(Length::Fixed(48.0))
            .height(Length::Fixed(26.0))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .style(ui::input_box),
        stepper_button("+", Message::AdjustCustom(field, 1)),
    ]
    .spacing(5)
    .align_y(alignment::Vertical::Center);

    row![label_column, space().width(Length::Fill), control]
        .align_y(alignment::Vertical::Center)
        .width(Length::Fill)
        .into()
}

fn stepper_button<'a>(label: &'a str, message: Message) -> Element<'a> {
    button(
        container(text(label).size(15.0))
            .width(Length::Fill)
            .height(Length::Fill)
            .center(Length::Fill),
    )
    .padding(Padding::default())
    .width(Length::Fixed(28.0))
    .height(Length::Fixed(26.0))
    .style(ui::dialog_button_style(false))
    .on_press(message)
    .into()
}
