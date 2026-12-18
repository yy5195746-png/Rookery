use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use shakmaty::{Chess, Color, Move, Position, Role, Square};

const LIGHT: Color32 = Color32::from_rgb(0xEE, 0xEE, 0xD2);
const DARK: Color32 = Color32::from_rgb(0x76, 0x96, 0x56);
const BG: Color32 = Color32::from_rgb(0x26, 0x24, 0x21);

fn value(r: Role) -> i32 {
    match r {
        Role::Pawn => 100,
        Role::Knight => 320,
        Role::Bishop => 330,
        Role::Rook => 500,
        Role::Queen => 900,
        Role::King => 0,
    }
}

// Material score from the point of view of the side to move.
fn eval(pos: &Chess) -> i32 {
    let mut s = 0;
    for sq in Square::ALL {
        if let Some(p) = pos.board().piece_at(sq) {
            s += if p.color == Color::White { value(p.role) } else { -value(p.role) };
        }
    }
    if pos.turn() == Color::White { s } else { -s }
}

fn search(pos: &Chess, depth: u32, mut alpha: i32, beta: i32) -> i32 {
    let moves = pos.legal_moves();
    if moves.is_empty() {
        return if pos.is_check() { -100_000 - depth as i32 } else { 0 };
    }
    if depth == 0 {
        return eval(pos);
    }
    for m in moves {
        let next = pos.clone().play(&m).unwrap();
        let score = -search(&next, depth - 1, -beta, -alpha);
        if score >= beta {
            return beta;
        }
        if score > alpha {
            alpha = score;
        }
    }
    alpha
}

fn best_move(pos: &Chess, depth: u32) -> Option<Move> {
    let mut best = None;
    let mut alpha = -1_000_000;
    for m in pos.legal_moves() {
        let next = pos.clone().play(&m).unwrap();
        let score = -search(&next, depth - 1, -1_000_000, -alpha);
        if best.is_none() || score > alpha {
            alpha = score;
            best = Some(m);
        }
    }
    best
}

pub struct App {
    history: Vec<Chess>,
    selected: Option<Square>,
    depth: u32,
}

impl Default for App {
    fn default() -> Self {
        Self { history: vec![Chess::default()], selected: None, depth: 3 }
    }
}

impl App {
    fn pos(&self) -> &Chess {
        self.history.last().unwrap()
    }

    fn click(&mut self, sq: Square) {
        let pos = self.pos().clone();
        if pos.turn() != Color::White || pos.is_game_over() {
            return;
        }
        if let Some(from) = self.selected {
            let mv = pos.legal_moves().into_iter().find(|m| {
                m.from() == Some(from) && m.to() == sq && m.promotion().map_or(true, |r| r == Role::Queen)
            });
            if let Some(m) = mv {
                let after = pos.play(&m).unwrap();
                self.history.push(after.clone());
                self.selected = None;
                if let Some(reply) = best_move(&after, self.depth) {
                    self.history.push(after.play(&reply).unwrap());
                }
                return;
            }
        }
        let own = pos.board().piece_at(sq).map_or(false, |p| p.color == Color::White);
        self.selected = if own { Some(sq) } else { None };
    }

    fn status(&self) -> &'static str {
        let p = self.pos();
        if p.is_checkmate() {
            if p.turn() == Color::White { "Checkmate. Black wins." } else { "Checkmate. You win." }
        } else if p.is_game_over() {
            "Draw."
        } else if p.is_check() {
            "Check!"
        } else if p.turn() == Color::White {
            "Your move"
        } else {
            "Thinking..."
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG).inner_margin(8.0))
            .show(ctx, |ui| {
                ui.colored_label(Color32::WHITE, egui::RichText::new("Rookery").size(24.0).strong());
                ui.colored_label(Color32::LIGHT_GRAY, self.status());
                ui.add_space(6.0);

                let size = ui.available_width().min(ui.available_height() - 90.0).max(160.0);
                let (resp, painter) = ui.allocate_painter(Vec2::splat(size), Sense::click());
                let cell = size / 8.0;
                let origin = resp.rect.min;
                let targets: Vec<Square> = match self.selected {
                    Some(f) => self.pos().legal_moves().iter().filter(|m| m.from() == Some(f)).map(|m| m.to()).collect(),
                    None => vec![],
                };
                for sq in Square::ALL {
                    let idx = u32::from(sq);
                    let (file, rank) = ((idx % 8) as f32, (idx / 8) as f32);
                    let rect = Rect::from_min_size(
                        Pos2::new(origin.x + file * cell, origin.y + (7.0 - rank) * cell),
                        Vec2::splat(cell),
                    );
                    let dark = (idx % 8 + idx / 8) % 2 == 0;
                    painter.rect_filled(rect, 0.0, if dark { DARK } else { LIGHT });
                    if Some(sq) == self.selected {
                        painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(255, 220, 0, 110));
                    }
                    if targets.contains(&sq) {
                        painter.circle_filled(rect.center(), cell * 0.16, Color32::from_black_alpha(70));
                    }
                    if let Some(p) = self.pos().board().piece_at(sq) {
                        let white = p.color == Color::White;
                        let ch = p.role.upper_char().to_string();
                        painter.circle_filled(rect.center(), cell * 0.38, if white { Color32::WHITE } else { Color32::from_rgb(40, 40, 40) });
                        painter.circle_stroke(rect.center(), cell * 0.38, Stroke::new(1.5, if white { Color32::DARK_GRAY } else { Color32::GRAY }));
                        painter.text(rect.center(), Align2::CENTER_CENTER, ch, FontId::proportional(cell * 0.5), if white { Color32::BLACK } else { Color32::WHITE });
                    }
                }
                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let f = ((pos.x - origin.x) / cell).floor() as i32;
                        let r = 7 - ((pos.y - origin.y) / cell).floor() as i32;
                        if (0..8).contains(&f) && (0..8).contains(&r) {
                            self.click(Square::new((r * 8 + f) as u32));
                        }
                    }
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("New game").clicked() {
                        *self = App { depth: self.depth, ..App::default() };
                    }
                    if ui.button("Undo").clicked() && self.history.len() > 2 {
                        self.history.truncate(self.history.len() - 2);
                        self.selected = None;
                    }
                    ui.label("Bot level");
                    ui.add(egui::Slider::new(&mut self.depth, 1..=4));
                });
            });
    }
}

pub fn run_desktop() -> eframe::Result<()> {
    eframe::run_native("Rookery", eframe::NativeOptions::default(), Box::new(|_| Ok(Box::new(App::default()))))
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let options = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    let _ = eframe::run_native("Rookery", options, Box::new(|_| Ok(Box::new(App::default()))));
}
