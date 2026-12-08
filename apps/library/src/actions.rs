use eframe::egui;
use emuluna_library_model::Game;
use std::path::PathBuf;

pub(crate) fn menu_row(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
) -> egui::Response {
    ui.add_enabled_ui(enabled, |ui| {
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.), egui::Sense::click());
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
        let visuals = ui.visuals();
        let selected = response.hovered() || response.has_focus();
        let color = if selected {
            ui.painter()
                .rect_filled(rect, 4., visuals.selection.bg_fill);
            visuals.selection.stroke.color
        } else {
            visuals.text_color()
        };
        let font = egui::TextStyle::Button.resolve(ui.style());
        ui.painter().text(
            rect.left_center() + egui::vec2(11., 0.),
            egui::Align2::LEFT_CENTER,
            label,
            font.clone(),
            color,
        );
        if shortcut == "✓" {
            let center = rect.right_center() - egui::vec2(18., 0.);
            ui.painter().line(
                vec![
                    center + egui::vec2(-5., 0.),
                    center + egui::vec2(-1.5, 3.5),
                    center + egui::vec2(5., -4.),
                ],
                egui::Stroke::new(1.6, color),
            );
        } else if !shortcut.is_empty() {
            ui.painter().text(
                rect.right_center() - egui::vec2(11., 0.),
                egui::Align2::RIGHT_CENTER,
                shortcut,
                font,
                color,
            );
        }
        response
    })
    .inner
}

fn game_submenu(ui: &mut egui::Ui, label: &str, contents: impl FnOnce(&mut egui::Ui)) {
    // Keep the opener in the parent menu UI so egui detects the pointer on sibling rows.
    let original_padding = ui.spacing().button_padding.x;
    let original_height = ui.spacing().interact_size.y;
    ui.spacing_mut().button_padding.x = 11.;
    ui.spacing_mut().interact_size.y = 32.;
    ui.menu_button(label, contents);
    ui.spacing_mut().button_padding.x = original_padding;
    ui.spacing_mut().interact_size.y = original_height;
}

pub(crate) fn toolbar_group_frame(
    ui: &egui::Ui,
    theme: &emuluna_theme::Theme,
    radius: f32,
    margin: egui::Margin,
) -> egui::Frame {
    egui::Frame::new()
        .fill(theme.color("toolbar-group-background", egui::Color32::TRANSPARENT))
        .stroke(egui::Stroke::new(
            1_f32,
            theme.color(
                "toolbar-border",
                theme.color("mid", ui.visuals().widgets.noninteractive.bg_stroke.color),
            ),
        ))
        .corner_radius(radius)
        .inner_margin(margin)
}

pub(crate) fn sidebar_selection(ui: &egui::Ui, theme: &emuluna_theme::Theme) -> egui::Color32 {
    let accent = theme.color("highlight", ui.visuals().selection.bg_fill);
    let rgb = egui::Rgba::from(accent);
    let luminance = 0.2126 * rgb.r() + 0.7152 * rgb.g() + 0.0722 * rgb.b();
    // Keep white labels at 4.5:1 contrast or better.
    let scale = 0.18 / luminance.max(0.18);
    egui::Rgba::from_rgba_unmultiplied(rgb.r() * scale, rgb.g() * scale, rgb.b() * scale, 1.).into()
}

pub(crate) fn toolbar_selection_stroke(theme: &emuluna_theme::Theme) -> egui::Stroke {
    egui::Stroke::new(
        1_f32,
        theme.color("toolbar-selection-border", egui::Color32::TRANSPARENT),
    )
}

pub(crate) fn paint_toolbar_hover(
    ui: &egui::Ui,
    theme: &emuluna_theme::Theme,
    response: &egui::Response,
    open: bool,
) {
    if open || response.hovered() || response.has_focus() {
        ui.painter().rect_filled(
            response.rect,
            theme.toolbar_radius("button-radius", 7.),
            ui.visuals().widgets.hovered.weak_bg_fill,
        );
    }
}

fn search_input(query: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(query)
        .frame(false)
        .return_key(None)
        .hint_text("Search")
        .horizontal_align(egui::Align::Min)
        .vertical_align(egui::Align::Center)
        .min_size(egui::vec2(0., 30.))
        .margin(egui::Margin::symmetric(2, 2))
}

pub(crate) fn toolbar_search(
    ui: &mut egui::Ui,
    theme: &emuluna_theme::Theme,
    query: &mut String,
    id: egui::Id,
    width: f32,
) -> bool {
    let ctx = ui.ctx().clone();
    let focus = ctx.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::F));
    let escape = ctx.memory(|memory| memory.has_focus(id) || memory.had_focus_last_frame(id))
        && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    let mut changed = escape && !query.is_empty();
    if escape {
        query.clear();
    }
    ui.allocate_ui_with_layout(
        egui::vec2(width, 32.),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            toolbar_group_frame(
                ui,
                theme,
                theme.toolbar_radius("search-radius", 8.),
                egui::Margin::symmetric(7, 0),
            )
            .fill(theme.color(
                "toolbar-search-background",
                theme.color("button", ui.visuals().widgets.inactive.bg_fill),
            ))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 4.;
                let (icon, _) = ui.allocate_exact_size(egui::vec2(16., 30.), egui::Sense::hover());
                let center = icon.center();
                let stroke = egui::Stroke::new(1.35_f32, ui.visuals().weak_text_color());
                ui.painter()
                    .circle_stroke(center - egui::vec2(1., 1.), 4., stroke);
                ui.painter().line_segment(
                    [center + egui::vec2(2., 2.), center + egui::vec2(6., 6.)],
                    stroke,
                );
                let field = ui.add_sized([width - 56., 30.], search_input(query).id(id));
                changed |= field.changed();
                if focus {
                    field.request_focus();
                    if let Some(mut state) = egui::TextEdit::load_state(&ctx, id) {
                        use egui::text::{CCursor, CCursorRange};
                        state.cursor.set_char_range(Some(CCursorRange::two(
                            CCursor::new(0),
                            CCursor::new(query.chars().count()),
                        )));
                        egui::TextEdit::store_state(&ctx, id, state);
                    }
                }
                if escape {
                    field.surrender_focus();
                }
                let (clear, response) = ui.allocate_exact_size(
                    egui::vec2(16., 30.),
                    if query.is_empty() {
                        egui::Sense::hover()
                    } else {
                        egui::Sense::click()
                    },
                );
                if !query.is_empty() {
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Clear search")
                    });
                    let center = clear.center();
                    let color = if response.hovered() || response.has_focus() {
                        ui.visuals().text_color()
                    } else {
                        ui.visuals().weak_text_color()
                    };
                    let stroke = egui::Stroke::new(1.35_f32, color);
                    for y in [-4., 4.] {
                        ui.painter().line_segment(
                            [center + egui::vec2(-4., y), center + egui::vec2(4., -y)],
                            stroke,
                        );
                    }
                    if response.clicked() {
                        query.clear();
                        changed = true;
                        field.request_focus();
                    }
                }
            });
        },
    );
    changed
}

pub(crate) fn library_view_switch(
    ui: &mut egui::Ui,
    theme: &emuluna_theme::Theme,
    list_view: &mut bool,
) {
    toolbar_group_frame(
        ui,
        theme,
        theme.toolbar_radius("group-radius", 10.),
        egui::Margin::same(2),
    )
    .show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 1.;
        for (icon, label, list) in [
            (ToolbarIcon::Grid, "Grid view", false),
            (ToolbarIcon::List, "List view", true),
        ] {
            let response = ui.add_sized([30., 30.], egui::Button::new("").frame(false));
            let selected = *list_view == list;
            if selected || response.hovered() || response.has_focus() {
                let fill = if selected {
                    theme.color(
                        "navigation-selected-background",
                        ui.visuals().selection.bg_fill,
                    )
                } else {
                    ui.visuals().widgets.hovered.weak_bg_fill
                };
                ui.painter().rect(
                    response.rect,
                    theme.toolbar_radius("button-radius", 7.),
                    fill,
                    if selected {
                        toolbar_selection_stroke(theme)
                    } else {
                        egui::Stroke::NONE
                    },
                    egui::StrokeKind::Inside,
                );
            }
            ui.scope(|ui| {
                ui.visuals_mut().selection.stroke.color =
                    theme.color("navigation-selected-text", ui.visuals().text_color());
                paint_toolbar_icon(ui, icon, response.rect, selected);
            });
            if response.on_hover_text(label).clicked() {
                *list_view = list;
            }
        }
    });
}

pub enum Action {
    Play(Game),
    StartFromBoot(Game),
    SelectVersion(String, String),
    Details(String),
    Favorite(String, bool),
    Rating(String, u8),
    Reveal(PathBuf),
    FindCover(Game),
    Remove(Vec<String>),
    NewCollection(Vec<String>),
}
fn version_options(
    ui: &mut egui::Ui,
    group: &crate::versions::Group,
    games: &[Game],
    available: &[bool],
    playback: &Game,
) -> Option<Action> {
    ui.set_width(176.);
    ui.spacing_mut().item_spacing.y = 0.;
    for version in &group.versions {
        let candidate = &games[version.game];
        let marker = if candidate.id == playback.id {
            "✓"
        } else {
            ""
        };
        let filename = candidate
            .rom
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        if menu_row(ui, &version.label, marker, available[version.game])
            .on_hover_text(filename)
            .clicked()
        {
            return Some(Action::SelectVersion(
                group.preference.clone(),
                candidate.id.clone(),
            ));
        }
    }
    None
}

pub fn version_badge(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    group: &crate::versions::Group,
    games: &[Game],
    available: &[bool],
    playback: &Game,
) -> Option<Action> {
    let count = group.versions.len();
    let label = if rect.width() >= 78. {
        format!("{count} versions")
    } else {
        count.to_string()
    };
    let popup = ui.id().with(("version-badge", &group.preference));
    let response = ui.interact(rect, popup.with("button"), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{count} versions"))
    });
    let open = ui.memory(|memory| memory.is_popup_open(popup));
    let visuals = ui.visuals();
    let (fill, text) = if response.hovered() || open {
        (visuals.selection.bg_fill, visuals.selection.stroke.color)
    } else {
        (visuals.window_fill, visuals.text_color())
    };
    ui.painter().rect(
        rect,
        6.,
        fill,
        visuals.window_stroke,
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.left_center() + egui::vec2(7., 0.),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(11.),
        text,
    );
    let arrow = rect.right_center() - egui::vec2(8., 0.);
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            arrow + egui::vec2(-3., -1.),
            arrow + egui::vec2(3., -1.),
            arrow + egui::vec2(0., 2.),
        ],
        text,
        egui::Stroke::NONE,
    ));
    let response = response.on_hover_text("Choose a ROM version");
    if response.clicked() {
        ui.memory_mut(|memory| memory.toggle_popup(popup));
    }
    let selection = egui::popup::popup_below_widget(
        ui,
        popup,
        &response,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| version_options(ui, group, games, available, playback),
    )
    .flatten();
    if selection.is_some() {
        ui.memory_mut(|memory| memory.close_popup());
    }
    selection
}

pub fn menu(
    ui: &mut egui::Ui,
    game: &Game,
    playback: &Game,
    versions: Option<&crate::versions::Group>,
    games: &[Game],
    available: &[bool],
    busy: bool,
    resume: bool,
    selected: Vec<String>,
    action: &mut Option<Action>,
) {
    ui.set_width(248.);
    ui.spacing_mut().item_spacing.y = 0.;
    if selected.len() > 1 {
        ui.weak(format!("{} games selected", selected.len()));
        selection_actions(ui, busy, selected, action);
        return;
    }
    if menu_row(ui, if resume { "Resume" } else { "Play" }, "", !busy).clicked() {
        *action = Some(Action::Play(playback.clone()));
        ui.close_menu();
    }
    if resume && menu_row(ui, "Start from beginning…", "", !busy).clicked() {
        *action = Some(Action::StartFromBoot(playback.clone()));
        ui.close_menu();
    }
    if let Some(group) = versions {
        game_submenu(ui, "Versions", |ui| {
            if let Some(selection) = version_options(ui, group, games, available, playback) {
                *action = Some(selection);
                ui.close_menu();
            }
        });
    }
    let favorite_label = if game.favorite {
        "Remove from favorites"
    } else {
        "Add to favorites"
    };
    if menu_row(ui, favorite_label, "", true).clicked() {
        *action = Some(Action::Favorite(game.id.clone(), !game.favorite));
        ui.close_menu();
    }
    game_submenu(ui, "Rating", |ui| {
        ui.set_width(124.);
        ui.spacing_mut().item_spacing.y = 0.;
        for rating in 0..=5 {
            let label = if rating == 0 {
                "Unrated".into()
            } else {
                "★".repeat(rating as usize)
            };
            let check = if rating == game.rating { "✓" } else { "" };
            if menu_row(ui, &label, check, true).clicked() {
                *action = Some(Action::Rating(game.id.clone(), rating));
                ui.close_menu();
            }
        }
    });
    create_collection_row(ui, &selected, action);
    ui.separator();
    if menu_row(ui, "Find cover art…", "", true).clicked() {
        *action = Some(Action::FindCover(game.clone()));
        ui.close_menu();
    }
    if menu_row(ui, "Open ROM folder", "", game.rom.parent().is_some()).clicked() {
        if let Some(parent) = game.rom.parent() {
            *action = Some(Action::Reveal(parent.to_owned()));
        }
        ui.close_menu();
    }
    ui.separator();
    if menu_row(ui, "Remove from library…", "", !busy).clicked() {
        *action = Some(Action::Remove(selected));
        ui.close_menu();
    }
    if menu_row(ui, "Game information…", "", true).clicked() {
        *action = Some(Action::Details(game.id.clone()));
        ui.close_menu();
    }
}

fn selection_actions(
    ui: &mut egui::Ui,
    busy: bool,
    selected: Vec<String>,
    action: &mut Option<Action>,
) {
    create_collection_row(ui, &selected, action);
    ui.separator();
    if menu_row(ui, "Remove from library…", "", !busy).clicked() {
        *action = Some(Action::Remove(selected));
        ui.close_menu();
    }
}
fn create_collection_row(ui: &mut egui::Ui, selected: &[String], action: &mut Option<Action>) {
    if menu_row(ui, "Create collection from selection…", "", true).clicked() {
        *action = Some(Action::NewCollection(selected.to_vec()));
        ui.close_menu();
    }
}
pub fn open_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Only HTTPS links can be opened here".into());
    }
    let mut child = std::process::Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map_err(|e| format!("Could not open the browser: {e}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
pub fn open_path(path: PathBuf) -> Result<(), String> {
    let mut child = std::process::Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map_err(|e| format!("Could not open the file manager: {e}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[derive(Clone, Copy)]
pub enum ToolbarIcon {
    Grid,
    List,
    Clear,
}
pub fn paint_toolbar_icon(ui: &egui::Ui, icon: ToolbarIcon, rect: egui::Rect, selected: bool) {
    let center = rect.center();
    let p = |x: f32, y: f32| center + egui::vec2(x, y);
    let color = if selected {
        ui.visuals().selection.stroke.color
    } else {
        ui.visuals().text_color()
    };
    let stroke = egui::Stroke::new(1.6_f32, color);
    match icon {
        ToolbarIcon::Grid => {
            for x in [-6., 0., 6.] {
                for y in [-6., 0., 6.] {
                    ui.painter().rect_stroke(
                        egui::Rect::from_center_size(p(x, y), egui::vec2(3.5, 3.5)),
                        0.5,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
        ToolbarIcon::List => {
            for y in [-6., 0., 6.] {
                ui.painter().circle_filled(p(-8., y), 1.3, color);
                ui.painter().line_segment([p(-3., y), p(8., y)], stroke);
            }
        }
        ToolbarIcon::Clear => {
            ui.painter().line_segment([p(-5., -5.), p(5., 5.)], stroke);
            ui.painter().line_segment([p(-5., 5.), p(5., -5.)], stroke);
        }
    }
}

pub(crate) fn paint_card_highlight(
    ui: &egui::Ui,
    rect: egui::Rect,
    radius: u8,
    theme: &emuluna_theme::Theme,
) {
    ui.painter().rect_stroke(
        rect.expand(4.),
        radius.saturating_add(4),
        egui::Stroke::new(
            2_f32,
            theme.color("highlight", ui.visuals().selection.bg_fill),
        ),
        egui::StrokeKind::Outside,
    );
}

pub fn hover_game_controls(
    ui: &mut egui::Ui,
    game: &Game,
    rect: egui::Rect,
    visible: bool,
    busy: bool,
    resume: bool,
) -> Option<Action> {
    let label = if resume { "▶ Resume" } else { "▶ Play" };
    hover_controls(ui, &game.id, rect, visible, busy, label).then(|| Action::Play(game.clone()))
}

fn hover_opacity(ui: &egui::Ui, id: &str, visible: bool) -> f32 {
    ui.ctx()
        .animate_bool_with_time(ui.id().with(("hover-play-opacity", id)), visible, 0.16)
}

pub(crate) fn hover_controls(
    ui: &mut egui::Ui,
    id: &str,
    rect: egui::Rect,
    visible: bool,
    busy: bool,
    label: &str,
) -> bool {
    let opacity = hover_opacity(ui, id, visible);
    if opacity <= 0. {
        return false;
    }
    let mut overlay = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("hover-play", id))
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    overlay.multiply_opacity(opacity);
    let toolbar = emuluna_theme::gameplay::bar_frame(1.);
    let button = egui::Button::new(
        egui::RichText::new(label)
            .strong()
            .color(emuluna_theme::gameplay::OVERLAY_TEXT),
    )
    .fill(toolbar.fill)
    .stroke(toolbar.stroke)
    .min_size(rect.size())
    .corner_radius(8.)
    .sense(if visible {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    });
    overlay.add_enabled(!busy, button).clicked()
}

#[derive(Clone, Copy)]
pub enum CollectionIcon {
    All,
    Recent,
    Favorite,
    Added,
    Folder,
    SmartFolder,
}
pub fn collection_row(
    ui: &mut egui::Ui,
    label: &str,
    count: usize,
    icon: CollectionIcon,
    selected: bool,
    theme: &emuluna_theme::Theme,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.), egui::Sense::click());
    if selected || response.hovered() {
        ui.painter().rect_filled(
            rect,
            5.,
            if selected {
                sidebar_selection(ui, theme)
            } else {
                ui.visuals().widgets.hovered.weak_bg_fill
            },
        );
    }
    let color = if selected {
        egui::Color32::WHITE
    } else {
        ui.visuals().text_color()
    };
    let center = egui::pos2(rect.left() + 17., rect.center().y);
    let p = |x, y| center + egui::vec2(x, y);
    let stroke = egui::Stroke::new(1.5_f32, color);
    match icon {
        CollectionIcon::All => {
            for y in [-6., 0., 6.] {
                ui.painter().circle_filled(p(-7., y), 1.5, color);
                ui.painter().line_segment([p(-2., y), p(8., y)], stroke);
            }
        }
        CollectionIcon::Recent => {
            ui.painter().circle_stroke(center, 8., stroke);
            ui.painter().line_segment([p(0., -5.), p(0., 0.)], stroke);
            ui.painter().line_segment([p(0., 0.), p(4., 3.)], stroke);
        }
        CollectionIcon::Favorite => {
            let points = vec![
                p(0., 7.),
                p(-7., 0.),
                p(-8., -4.),
                p(-5., -7.),
                p(-2., -7.),
                p(0., -4.),
                p(2., -7.),
                p(5., -7.),
                p(8., -4.),
                p(7., 0.),
                p(0., 7.),
            ];
            ui.painter().add(egui::Shape::line(points, stroke));
        }
        CollectionIcon::Added => {
            ui.painter().rect_stroke(
                egui::Rect::from_center_size(center, egui::vec2(16., 15.)),
                2.,
                stroke,
                egui::StrokeKind::Inside,
            );
            for x in [-4., 4.] {
                ui.painter().line_segment([p(x, -10.), p(x, -4.)], stroke);
            }
            ui.painter().line_segment([p(-7., -2.), p(7., -2.)], stroke);
            ui.painter().line_segment([p(0., 0.), p(0., 5.)], stroke);
            ui.painter().line_segment([p(-3., 2.5), p(3., 2.5)], stroke);
        }
        CollectionIcon::Folder | CollectionIcon::SmartFolder => {
            let smart = matches!(icon, CollectionIcon::SmartFolder);
            let dark = ui.visuals().dark_mode;
            let (key, fallback) = match (smart, dark) {
                (true, true) => (
                    "smart-collection-icon",
                    egui::Color32::from_rgb(116, 219, 203),
                ),
                (true, false) => (
                    "smart-collection-icon",
                    egui::Color32::from_rgb(0, 111, 101),
                ),
                (false, true) => ("collection-icon", egui::Color32::from_rgb(241, 191, 105)),
                (false, false) => ("collection-icon", egui::Color32::from_rgb(138, 89, 19)),
            };
            let stroke = egui::Stroke::new(1.5_f32, theme.color(key, fallback));
            ui.painter().add(egui::Shape::closed_line(
                vec![
                    p(-8., 7.),
                    p(-8., -7.),
                    p(-2., -7.),
                    p(0., -4.),
                    p(8., -4.),
                    p(8., 7.),
                ],
                stroke,
            ));
            if smart {
                ui.painter().add(egui::Shape::line(
                    vec![p(-4., 0.), p(4., 0.), p(1., 3.), p(1., 5.)],
                    stroke,
                ));
            }
        }
    }
    ui.painter().text(
        egui::pos2(rect.left() + 34., rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        emuluna_theme::fonts::bold(14.),
        color,
    );
    ui.painter().text(
        egui::pos2(rect.right() - 6., rect.center().y),
        egui::Align2::RIGHT_CENTER,
        {
            let digits = count.to_string();
            digits
                .chars()
                .enumerate()
                .fold(String::new(), |mut text, (index, digit)| {
                    if index > 0 && (digits.len() - index).is_multiple_of(3) {
                        text.push(',');
                    }
                    text.push(digit);
                    text
                })
        },
        egui::FontId::proportional(13.),
        if selected {
            egui::Color32::WHITE
        } else {
            theme.color("placeholder-text", egui::Color32::GRAY)
        },
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resume_uses_a_single_click_target() {
        for (x, expected) in [(180., true), (265., false)] {
            let ctx = egui::Context::default();
            let mut clicked = false;
            for frame in 0..5 {
                let mut events = vec![egui::Event::PointerMoved(egui::pos2(x, 200.))];
                if frame == 2 || frame == 3 {
                    events.push(egui::Event::PointerButton {
                        pos: egui::pos2(x, 200.),
                        button: egui::PointerButton::Primary,
                        pressed: frame == 2,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(960., 720.),
                    )),
                    events,
                    ..Default::default()
                };
                let _ = ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        if hover_controls(
                            ui,
                            "game",
                            egui::Rect::from_center_size(
                                egui::pos2(200., 200.),
                                egui::vec2(112., 36.),
                            ),
                            true,
                            false,
                            "▶ Resume",
                        ) {
                            clicked = true;
                        }
                    });
                });
            }
            assert_eq!(clicked, expected);
        }
    }
    #[test]
    fn play_button_stays_visible_when_pointer_is_over_the_button() {
        let ctx = egui::Context::default();
        let mut visibility = Vec::new();
        for frame in 0..24 {
            let pointer = if frame < 20 {
                egui::pos2(200., 200.)
            } else {
                egui::pos2(650., 500.)
            };
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 720.),
                )),
                events: vec![egui::Event::PointerMoved(pointer)],
                ..Default::default()
            };
            let mut visible = false;
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let rect = egui::Rect::from_center_size(
                        egui::pos2(200., 200.),
                        egui::vec2(200., 180.),
                    );
                    let cover = ui.interact(rect, ui.id().with("cover"), egui::Sense::click());
                    visible = ui.rect_contains_pointer(cover.rect);
                    if visible {
                        hover_controls(
                            ui,
                            "cover",
                            egui::Rect::from_center_size(rect.center(), egui::vec2(100., 34.)),
                            visible,
                            false,
                            "▶ Resume",
                        );
                    }
                });
            });
            visibility.push(visible);
        }
        assert!(
            visibility[4..20].iter().all(|v| *v),
            "Hover visibility oscillated: {visibility:?}"
        );
        assert!(
            visibility[22..].iter().all(|v| !*v),
            "The button must hide after leaving the card"
        );
    }
    #[test]
    fn hover_opacity_animates_in_and_out() {
        let ctx = egui::Context::default();
        let mut opacity = Vec::new();
        for frame in 0..32 {
            let _ = ctx.run(
                egui::RawInput {
                    time: Some(f64::from(frame) / 60.),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        opacity.push(hover_opacity(ui, "cover", (4..19).contains(&frame)));
                    });
                },
            );
        }
        assert_eq!(opacity[0], 0.);
        assert!(opacity[7] > 0. && opacity[7] < 1.);
        assert_eq!(opacity[18], 1.);
        assert!(opacity[22] > 0. && opacity[22] < 1.);
        assert_eq!(opacity[31], 0.);
    }

    #[test]
    fn hover_controls_do_not_change_virtual_row_height_or_cursor() {
        for offset in [0., 120., 480., 1800.] {
            let ctx = egui::Context::default();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(960., 720.),
                )),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .vertical_scroll_offset(offset)
                        .show_rows(ui, 250., 100, |ui, rows| {
                            let mut previous: Option<f32> = None;
                            for row in rows {
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(800., 250.),
                                    egui::Sense::hover(),
                                );
                                let cursor = ui.cursor();
                                hover_controls(
                                    ui,
                                    &row.to_string(),
                                    egui::Rect::from_center_size(
                                        rect.center(),
                                        egui::vec2(100., 34.),
                                    ),
                                    true,
                                    false,
                                    "▶ Resume",
                                );
                                assert_eq!(
                                    ui.cursor(),
                                    cursor,
                                    "A hover button must not allocate space in the scrolling row"
                                );
                                if let Some(top) = previous {
                                    assert!(
                                        (rect.top() - top - 250. - ui.spacing().item_spacing.y)
                                            .abs()
                                            < 0.01
                                    );
                                }
                                previous = Some(rect.top());
                            }
                        });
                });
            });
        }
    }
}
