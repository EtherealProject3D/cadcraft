//! Compact desktop toolbars for the Classic workspace.

use cadcraft_color::{Color, Rgb};
use cadcraft_doc::Lineweight;
use egui::{Color32, Rect, Sense, Stroke, pos2, vec2};
use serde_json::{Value, json};

use crate::CadApp;
use crate::icons::Icon;
use crate::theme::Tokens;

const ROW: f32 = 22.0;
const SIDE: f32 = 23.0;
const BUTTON: f32 = 18.0;
const GLYPH: f32 = 15.0;

enum Preview<'a> {
    None,
    Color(Rgb),
    Linetype(Option<&'a cadcraft_doc::Linetype>),
    Weight(Lineweight),
}

type Tool = (Icon, &'static str, &'static str);
const DRAW: &[Tool] = &[
    (Icon::Line, "line", "Line"),
    (Icon::Polyline, "pline", "Polyline"),
    (Icon::Spline, "spline", "Spline"),
    (Icon::Polygon, "polygon", "Polygon"),
    (Icon::Rectangle, "rectang", "Rectangle"),
    (Icon::Arc, "arc", "Arc"),
    (Icon::Circle, "circle", "Circle"),
    (Icon::RevCloud, "revcloud", "Revision Cloud"),
    (Icon::Ellipse, "ellipse", "Ellipse"),
    (Icon::Donut, "donut", "Donut"),
    (Icon::Insert, "insert", "Insert Block"),
    (Icon::BlockCreate, "block", "Create Block"),
    (Icon::Point, "point.multiple", "Multiple Point"),
    (Icon::Hatch, "hatch", "Hatch"),
    (Icon::Gradient, "gradient", "Gradient"),
    (Icon::Region, "region", "Region"),
    (Icon::Table, "table", "Table"),
    (Icon::MText, "mtext", "Multiline Text"),
    (Icon::DimLinear, "dimlinear", "Linear Dimension"),
    (Icon::MLeader, "mleader", "Multileader"),
];
const MODIFY: &[Tool] = &[
    (Icon::Erase, "erase", "Erase"),
    (Icon::Copy, "copy", "Copy"),
    (Icon::Mirror, "mirror", "Mirror"),
    (Icon::Offset, "offset", "Offset"),
    (Icon::ArrayRect, "arrayrect", "Rectangular Array"),
    (Icon::Move, "move", "Move"),
    (Icon::Rotate, "rotate", "Rotate"),
    (Icon::Scale, "scale", "Scale"),
    (Icon::Stretch, "stretch", "Stretch"),
    (Icon::Trim, "trim", "Trim"),
    (Icon::Extend, "extend", "Extend"),
    (Icon::Break, "break", "Break"),
    (Icon::Join, "join", "Join"),
    (Icon::Chamfer, "chamfer", "Chamfer"),
    (Icon::Fillet, "fillet", "Fillet"),
    (Icon::MatchProp, "matchprop", "Match Properties"),
    (Icon::Explode, "explode", "Explode"),
    (Icon::Lineweight, "properties", "Properties"),
];

fn tool(ui: &mut egui::Ui, icon: Icon, label: &str) -> egui::Response {
    let (_, response) = ui.allocate_exact_size(vec2(BUTTON, BUTTON), Sense::click());
    crate::chrome::toolbar_button(ui, response, icon, label, GLYPH)
}

pub(crate) fn edge_tools(app: &mut CadApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    for (west, tools) in [(true, DRAW), (false, MODIFY)] {
        let id = if west { "classic_draw" } else { "classic_modify" };
        let panel = if west { egui::Panel::left(id) } else { egui::Panel::right(id) };
        panel.exact_size(SIDE).frame(egui::Frame::NONE.fill(t.toolbar).inner_margin(2.0)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                for &(icon, command, label) in tools {
                    if tool(ui, icon, label).clicked() {
                        app.start(command);
                    }
                }
            });
        });
    }
}

pub(crate) fn horizontal(app: &mut CadApp, ui: &mut egui::Ui, has_doc: bool) {
    let t = Tokens::get();
    row(ui, "classic_styles", |ui| {
        let bounds = ui.max_rect();
        let style_width = if !has_doc {
            0.0
        } else if bounds.width() < 680.0 {
            86.0
        } else {
            (bounds.width() * 0.52).min(590.0)
        };
        let split = bounds.right() - style_width;
        let commands = Rect::from_min_max(bounds.min, pos2(split, bounds.bottom()));
        crate::chrome::command_toolbar(app, ui, commands, true);
        if has_doc {
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_max(pos2(split, bounds.top()), bounds.max))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if style_width < 100.0 {
                        ui.menu_button(crate::tl!("Styles"), |ui| styles(app, ui, 135.0, true));
                    } else {
                        styles(app, ui, (style_width - 100.0) / 4.0, false);
                    }
                },
            );
        }
    });
    if has_doc {
        row(ui, "classic_layer_properties", |ui| {
            let available = ui.available_width();
            ui.spacing_mut().item_spacing.x = 4.0;
            if available >= 780.0 {
                workspace_menu(app, ui);
            }
            if tool(ui, Icon::LayerProps, "Layer Properties Manager").clicked() {
                app.start("ui.dialog.layers");
            }
            layer_choices(app, ui, (available * 0.29).clamp(115.0, 290.0));
            layer_states(app, ui);
            if tool(ui, Icon::LayerPrev, "Previous Layer").clicked() {
                app.start("layerp");
            }
            if ui.available_width() >= 230.0 {
                let width = ((ui.available_width() - 14.0) / 3.0).clamp(70.0, 150.0);
                properties(app, ui, width, false);
            } else {
                ui.menu_button(crate::tl!("Properties"), |ui| properties(app, ui, 155.0, true));
            }
            ui.painter().hline(ui.max_rect().x_range(), ui.max_rect().bottom() - 0.5, Stroke::new(1.0, t.border));
        });
    }
}

fn row(ui: &mut egui::Ui, id: &str, draw: impl FnOnce(&mut egui::Ui)) {
    let t = Tokens::get();
    egui::Panel::top(id).exact_size(ROW).frame(egui::Frame::NONE.fill(t.toolbar)).show(ui, |ui| {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), draw);
        let rect = ui.max_rect();
        crate::theme::separator(ui.painter(), rect, rect.bottom() - 0.5, t.border);
    });
}

fn workspace_menu(app: &mut CadApp, ui: &mut egui::Ui) {
    ui.menu_button(crate::tl!("CADCraft Classic"), |ui| {
        if ui.button(crate::tl!("Reset Panel Layout")).clicked() {
            let _ = app.run("ui.dock.reset", json!({}));
            ui.close();
        }
        for (label, command, visible) in
            [("Tool Sets", "ui.toggle.toolsets", app.ui.show_toolsets), ("Properties and Layers", "ui.toggle.palettes", app.ui.show_palettes)]
        {
            if ui.selectable_label(visible, crate::i18n::t(label)).clicked() {
                let _ = app.run(command, json!({"on": !visible}));
                ui.close();
            }
        }
    });
}

fn selector(ui: &mut egui::Ui, name: &str, value: &str, width: f32, preview: Preview<'_>, content: impl FnOnce(&mut egui::Ui)) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, BUTTON), Sense::click());
    let t = Tokens::get();
    let ink = Color32::from_gray(0x22);
    let fill = if response.hovered() { Color32::from_gray(0xee) } else { Color32::from_gray(0xd6) };
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 0.0, fill);
    p.rect_stroke(rect, 0.0, Stroke::new(1.0, if response.has_focus() { t.focus } else { t.border }), egui::StrokeKind::Inside);
    let mut left = rect.left() + 4.0;
    let sample = Rect::from_center_size(pos2(left + 12.0, rect.center().y), vec2(24.0, 9.0));
    match preview {
        Preview::None => {}
        Preview::Color(Rgb(r, g, b)) => {
            let chip = Rect::from_min_size(sample.min, vec2(9.0, 9.0));
            p.rect_filled(chip, 0.0, Color32::from_rgb(r, g, b));
            p.rect_stroke(chip, 0.0, Stroke::new(1.0, ink), egui::StrokeKind::Inside);
            left += 13.0;
        }
        Preview::Linetype(line) => {
            crate::layers::lt_sample(&p, sample, line, ink);
            left += 29.0;
        }
        Preview::Weight(weight) => {
            crate::layers::lw_sample(&p, sample, weight, ink);
            left += 29.0;
        }
    }
    let label_clip = Rect::from_min_max(pos2(left, rect.top()), pos2((rect.right() - 13.0).max(left), rect.bottom()));
    p.with_clip_rect(label_clip).text(pos2(left, rect.center().y), egui::Align2::LEFT_CENTER, value, crate::theme::small(), ink);
    let center = pos2(rect.right() - 7.0, rect.center().y);
    p.line_segment([center + vec2(-3.0, -1.0), center + vec2(0.0, 2.0)], Stroke::new(1.0, ink));
    p.line_segment([center + vec2(0.0, 2.0), center + vec2(3.0, -1.0)], Stroke::new(1.0, ink));
    let name = crate::i18n::t(name);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, response.enabled(), format!("{name}: {value}")));
    crate::control::record_widget(ui, &response, name, "combo box", None);
    egui::Popup::from_toggle_button_response(&response).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(content);
    response.on_hover_text(name);
}

fn layer_choices(app: &mut CadApp, ui: &mut egui::Ui, width: f32) {
    let Ok(doc) = app.session.doc() else { return };
    let selected = app.session.selection();
    let current = doc.header.str("CLAYER", "0");
    let picked = common_value(selected.iter().filter_map(|h| doc.entity(*h)).map(|entity| entity.common.layer.clone()));
    let shown = if selected.is_empty() { Some(current.clone()) } else { picked };
    let mut layers: Vec<_> = doc.layers.iter().map(|l| (l.name.clone(), l.on, l.frozen, l.locked, l.color)).collect();
    layers.sort_by_key(|layer| crate::layers::natural_lower(&layer.0));
    let color = shown.as_ref().and_then(|name| doc.layer(name)).map(|layer| layer.color.resolve(Color::WHITE, Color::WHITE));
    let title = shown.as_deref().unwrap_or_else(|| crate::tl!("*VARIES*"));
    let mut action = None;
    if let Some(layer) = shown.as_ref().and_then(|name| doc.layer(name))
        && let Some((field, value)) =
            ui.push_id("current_layer_state", |ui| layer_state_tools(ui, &layer.name, &current, layer.on, layer.frozen, layer.locked)).inner
    {
        action = Some(("layer.set", json!({"name": layer.name, field: value})));
    }
    selector(ui, "Layers", title, width, color.map_or(Preview::None, Preview::Color), |ui| {
        ui.set_min_width(255.0);
        egui::ScrollArea::vertical().max_height(290.0).show(ui, |ui| {
            for (name, on, frozen, locked, color) in layers {
                ui.horizontal(|ui| {
                    if let Some((field, value)) = layer_state_tools(ui, &name, &current, on, frozen, locked) {
                        action = Some(("layer.set", json!({"name": name, field: value})));
                    }
                    let rgb = color.resolve(Color::WHITE, Color::WHITE);
                    let (tile, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                    ui.painter().rect_filled(tile, 0.0, Color32::from_rgb(rgb.0, rgb.1, rgb.2));
                    if ui.selectable_label(shown.as_deref() == Some(&name), &name).clicked() {
                        action = Some(if selected.is_empty() {
                            ("layer.current", json!({"name": name}))
                        } else {
                            ("properties.set", json!({"layer": name}))
                        });
                        ui.close();
                    }
                });
            }
        });
        ui.separator();
        if let Some(name) = name_entry(ui, "New Layer") {
            action = Some(("layer.new", json!({"name": name})));
        }
    });
    if let Some((command, params)) = action {
        let _ = app.run(command, params);
    }
}

fn layer_state_tools(ui: &mut egui::Ui, name: &str, current: &str, on: bool, frozen: bool, locked: bool) -> Option<(&'static str, bool)> {
    let mut action = None;
    for (icon, label, field, value) in [
        (if on { Icon::Bulb } else { Icon::BulbOff }, "On/Off", "on", !on),
        (if frozen { Icon::Snowflake } else { Icon::Sun }, "Freeze/Thaw", "frozen", !frozen),
        (if locked { Icon::Lock } else { Icon::Unlock }, "Lock/Unlock", "locked", !locked),
    ] {
        ui.push_id((name, field), |ui| {
            let description = crate::tf!("{action}: {layer}", action = crate::i18n::t(label), layer = name);
            let enabled = !(field == "frozen" && value && name.eq_ignore_ascii_case(current));
            if ui.add_enabled_ui(enabled, |ui| tool(ui, icon, &description)).inner.clicked() {
                action = Some((field, value));
            }
        });
    }
    action
}

fn name_entry(ui: &mut egui::Ui, label: &str) -> Option<String> {
    let id = ui.scope_id().with(label);
    let mut name = ui.data(|data| data.get_temp::<String>(id)).unwrap_or_default();
    let mut submitted = None;
    ui.horizontal(|ui| {
        let edit = ui.add(egui::TextEdit::singleline(&mut name).hint_text(crate::i18n::t(label)).desired_width(135.0));
        let enter = edit.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        if (ui.add_enabled(!name.trim().is_empty(), egui::Button::new(crate::i18n::t(label))).clicked() || enter) && !name.trim().is_empty() {
            submitted = Some(name.trim().to_owned());
            name.clear();
        }
    });
    ui.data_mut(|data| data.insert_temp(id, name));
    submitted
}

fn layer_states(app: &mut CadApp, ui: &mut egui::Ui) {
    let Ok(doc) = app.session.doc() else { return };
    let states: Vec<_> = doc.layer_states.iter().map(|state| state.name.clone()).collect();
    let mut action = None;
    ui.menu_button(crate::tl!("Layer States"), |ui| {
        for name in states {
            if ui.button(&name).clicked() {
                action = Some(("layerstate.restore", name));
                ui.close();
            }
        }
        if let Some(name) = name_entry(ui, "Save Layer State") {
            action = Some(("layerstate.save", name));
        }
    });
    if let Some((command, name)) = action {
        let _ = app.run(command, json!({"name": name}));
    }
}

fn common_value<T: PartialEq>(mut values: impl Iterator<Item = T>) -> Option<T> {
    let first = values.next()?;
    values.all(|value| value == first).then_some(first)
}

fn properties(app: &mut CadApp, ui: &mut egui::Ui, width: f32, vertical: bool) {
    let Ok(doc) = app.session.doc() else { return };
    let current = app.session.current_common();
    let selected = app.session.selection();
    let entities = || selected.iter().filter_map(|handle| doc.entity(*handle));
    let (color, linetype, weight) = if selected.is_empty() {
        let rgb = doc.header.get("CECOLOR_RGB").and_then(|value| value.as_i64()).and_then(|value| u32::try_from(value).ok());
        let color = rgb.map_or(current.color, |rgb| Color::True(Rgb::from_u32(rgb)));
        (Some(color), Some(current.linetype), Some(current.lineweight))
    } else {
        (
            common_value(entities().map(|entity| entity.common.color)),
            common_value(entities().map(|entity| entity.common.linetype.clone())),
            common_value(entities().map(|entity| entity.common.lineweight)),
        )
    };
    let mut types = vec!["ByLayer".to_owned(), "ByBlock".to_owned()];
    types.extend(doc.linetypes.iter().filter(|l| !types_reserved(&l.name)).map(|l| l.name.clone()));
    let actual = color.unwrap_or(Color::ByLayer);
    let resolved = color.map(|color| color.resolve(doc.layer(&current.layer).map_or(Color::WHITE, |l| l.color), Color::WHITE));
    let varies = || crate::tl!("*VARIES*").to_owned();
    let label = color.map(Color::name).unwrap_or_else(varies);
    let mut action: Option<(&str, &str, Value)> = None;
    let fields = |ui: &mut egui::Ui| {
        selector(ui, "Color", crate::i18n::t(&label), width, resolved.map_or(Preview::None, Preview::Color), |ui| {
            for option in [Color::ByLayer, Color::ByBlock].into_iter().chain((1..=7).map(Color::Index)) {
                let name = option.name();
                if ui.selectable_label(Some(option) == color, crate::i18n::t(&name)).clicked() {
                    action = Some(("color", "color", json!(name)));
                    ui.close();
                }
            }
            let id = ui.scope_id().with("classic_color");
            let more = ui.collapsing(crate::tl!("More Colors"), |ui| crate::layers::color_palette(ui, id, actual, true));
            if let Some(color) = more.body_returned.flatten() {
                action = Some(("color", "color", json!(color.name())));
                ui.close();
            }
        });
        let preview = linetype.as_deref().map_or(Preview::None, |name| Preview::Linetype(doc.linetype(name)));
        let current_type = linetype.unwrap_or_else(varies);
        selector(ui, "Linetype", crate::i18n::t(&current_type), width, preview, |ui| {
            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                for name in types {
                    if ui.selectable_label(name == current_type, crate::i18n::t(&name)).clicked() {
                        action = Some(("linetype", if selected.is_empty() { "current" } else { "linetype" }, json!(name)));
                        ui.close();
                    }
                }
            });
        });
        let current_weight = weight.map(Lineweight::name).unwrap_or_else(varies);
        selector(ui, "Lineweight", crate::i18n::t(&current_weight), width, weight.map_or(Preview::None, Preview::Weight), |ui| {
            let weights = [Lineweight::ByLayer, Lineweight::ByBlock, Lineweight::Default]
                .into_iter()
                .chain(Lineweight::STANDARD.into_iter().map(Lineweight::Mm100));
            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                for option in weights {
                    let label = option.name();
                    if ui.selectable_label(weight == Some(option), crate::i18n::t(&label)).clicked() {
                        let value = if let Lineweight::Mm100(value) = option { json!(f64::from(value) / 100.0) } else { json!(label) };
                        action = Some(("lweight", "lineweight", value));
                        ui.close();
                    }
                }
            });
        });
    };
    if vertical {
        ui.vertical(fields);
    } else {
        ui.horizontal(fields);
    }
    if let Some((command, key, value)) = action {
        let _ = app.run(if selected.is_empty() { command } else { "properties.set" }, json!({key: value}));
    }
}

fn types_reserved(name: &str) -> bool {
    name.eq_ignore_ascii_case("ByLayer") || name.eq_ignore_ascii_case("ByBlock")
}

struct Styles {
    manager: &'static str,
    setter: &'static str,
    title: &'static str,
    glyph: Icon,
    selected: String,
    names: Vec<String>,
}

fn styles(app: &mut CadApp, ui: &mut egui::Ui, width: f32, vertical: bool) {
    let Ok(doc) = app.session.doc() else { return };
    let current = |key| doc.header.str(key, "Standard");
    let groups = [
        Styles {
            manager: "style",
            setter: "style.current",
            title: "Text Style",
            glyph: Icon::TextStyle,
            selected: current("TEXTSTYLE"),
            names: doc.text_styles.iter().map(|s| s.name.clone()).collect(),
        },
        Styles {
            manager: "dimstyle",
            setter: "dimstyle.current",
            title: "Dimension Style",
            glyph: Icon::DimStyle,
            selected: current("DIMSTYLE"),
            names: doc.dim_styles.iter().map(|s| s.name.clone()).collect(),
        },
        Styles {
            manager: "tablestyle",
            setter: "tablestyle",
            title: "Table Style",
            glyph: Icon::Table,
            selected: current("CTABLESTYLE"),
            names: doc.table_styles.iter().map(|s| s.name.clone()).collect(),
        },
        Styles {
            manager: "mleaderstyle",
            setter: "mleaderstyle",
            title: "Multileader Style",
            glyph: Icon::MLeader,
            selected: current("CMLEADERSTYLE"),
            names: doc.mleader_styles.iter().map(|s| s.name.clone()).collect(),
        },
    ];
    for group in groups {
        let show = |ui: &mut egui::Ui| {
            if tool(ui, group.glyph, group.title).clicked() {
                app.start(group.manager);
            }
            selector(ui, group.title, &group.selected, width, Preview::None, |ui| {
                egui::ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
                    for name in group.names {
                        if ui.selectable_label(name == group.selected, &name).clicked() {
                            let params = if group.setter == group.manager { json!({"name": name, "current": true}) } else { json!({"name": name}) };
                            let _ = app.run(group.setter, params);
                            ui.close();
                        }
                    }
                });
            });
        };
        if vertical {
            ui.horizontal(show);
        } else {
            show(ui);
        }
    }
}
