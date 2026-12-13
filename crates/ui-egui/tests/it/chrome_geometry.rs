//! The real app's painted geometry at native and compact window sizes. Layout tabs stay anchored
//! to the status bar independently of palette visibility and docking, and remain interactive.

use cadcraft_engine::Session;
use cadcraft_geom::Vec2;
use cadcraft_ui_egui::{CadApp, Services};
use egui::{Rect, Shape, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn harness(width: f32, height: f32, scale: f32, message: bool) -> Harness<'static, CadApp> {
    let mut app = CadApp::new(Session::default(), Services::default());
    app.run("new", serde_json::json!({})).unwrap();
    app.ui.start_tab = false;
    app.ui.in_window_menu = false;
    app.integrated_titlebar = true;
    if message {
        app.set_status("Drawing saved successfully with a long status message");
    }
    let mut h = Harness::builder()
        .with_context_setup(cadcraft_ui_egui::framework::install_headless)
        .with_size(vec2(width, height))
        .with_pixels_per_point(scale)
        .build_ui_state(
            |ui, app: &mut CadApp| {
                app.logic(&ui.ctx().clone());
                app.canvas.cursor = Some(Vec2::new(1234.5, -9876.25));
                app.ui(ui);
            },
            app,
        );
    h.run_steps(5);
    h
}

fn visible_text(shape: &Shape, clip: Rect, result: &mut Vec<(String, Rect)>) {
    match shape {
        Shape::Text(text) => {
            let rect = text.visual_bounding_rect().intersect(clip);
            if rect.is_positive() {
                result.push((text.galley.text().to_string(), rect));
            }
        }
        Shape::Vec(shapes) => {
            for shape in shapes {
                visible_text(shape, clip, result);
            }
        }
        _ => {}
    }
}

#[test]
fn classic_workspace_hides_viewcube_until_requested() {
    let mut h = classic_harness();
    let shows_wcs_badge = |h: &Harness<'_, CadApp>| {
        let mut texts = Vec::new();
        for shape in &h.output().shapes {
            visible_text(&shape.shape, shape.clip_rect, &mut texts);
        }
        texts.iter().any(|(text, _)| text == "WCS")
    };

    assert!(!shows_wcs_badge(&h));
    h.state_mut().run("ui.toggle.viewcube", serde_json::json!({"on": true})).unwrap();
    h.run_steps(3);
    assert!(shows_wcs_badge(&h));
}

fn classic_harness() -> Harness<'static, CadApp> {
    let mut h = harness(1200.0, 760.0, 1.0, false);
    h.state_mut().use_classic_workspace();
    h.state_mut().ui.in_window_menu = true;
    h.run_steps(5);
    h
}

fn choose(h: &mut Harness<'_, CadApp>, selector: &str, value: &str) {
    h.get_by_label(selector).click();
    h.run_steps(3);
    h.get_by_label(value).click();
    h.run_steps(3);
}

#[test]
fn classic_workspace_places_drafting_controls_around_the_canvas() {
    let mut h = classic_harness();
    let title = h.state().session.state().unwrap().title.clone();
    let drawing_tab = h.get_by_role_and_label(egui::accesskit::Role::Tab, &title).rect();
    let styles = h.get_by_label("Text Style: Standard").rect();
    let layers = h.get_by_label("Layers: 0").rect();
    let command = h.get_by_label("Command line").rect();
    let model_tab = h.get_by_role_and_label(egui::accesskit::Role::Tab, "Model").rect();
    let canvas = h.state().canvas.rect.unwrap();
    assert!(drawing_tab.bottom() <= styles.top() && styles.bottom() <= layers.top());
    assert!(layers.bottom() <= canvas.top() && canvas.bottom() <= command.top() && command.bottom() <= model_tab.top());
    assert!(canvas.width() > 1100.0, "compact edge toolbars leave most horizontal space to the drawing");
    assert!(!h.state().ui.show_toolsets && !h.state().ui.show_palettes && !h.state().ui.show_viewcube);
    let parametric = h.get_by_label("Parametric");
    assert!(h.get_by_label("Modify").rect().right() <= parametric.rect().left());
    assert!(parametric.rect().right() <= h.get_by_label("Window").rect().left());
    parametric.click();
    h.run_steps(3);
    h.get_by_label("Geometric Constraints");
    h.key_press(egui::Key::Escape);
    h.run_steps(3);

    h.get_by_label("Command line").click();
    h.run_steps(2);
    h.event(egui::Event::Text("LINE".into()));
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(h.state().session.running.as_ref().map(|command| command.id.as_str()), Some("line"));
    h.get_by_label("Command history").click();
    h.run_steps(3);
    assert!(h.state().cmd.expanded);
}

#[test]
fn classic_workspace_top_controls_edit_current_layers_and_properties() {
    use serde_json::json;
    let mut h = classic_harness();
    h.state_mut().run("layer.new", json!({"name":"Draft QA"})).unwrap();
    h.state_mut().run("layer.new", json!({"name":"Construction QA"})).unwrap();
    h.state_mut().run("layerstate.save", json!({"name":"QA visible"})).unwrap();
    h.run_steps(3);
    choose(&mut h, "Layers: 0", "Draft QA");
    assert_eq!(h.state().session.current_common().layer, "Draft QA");

    h.get_by_label("Layers: Draft QA").click();
    h.run_steps(3);
    for action in ["On/Off: Construction QA", "Freeze/Thaw: Construction QA", "Lock/Unlock: Construction QA"] {
        h.get_by_label(action).click();
        h.run_steps(3);
    }
    let layer = h.state().session.doc().unwrap().layer("Construction QA").unwrap();
    assert!(!layer.on && layer.frozen && layer.locked);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    choose(&mut h, "Layer States", "QA visible");
    let restored = h.state().session.doc().unwrap().layer("Construction QA").unwrap();
    assert!(restored.on && !restored.frozen && !restored.locked);

    choose(&mut h, "Color: ByLayer", "Red");
    choose(&mut h, "Linetype: ByLayer", "Continuous");
    choose(&mut h, "Lineweight: ByLayer", "0.25 mm");
    let common = h.state().session.current_common();
    assert_eq!(common.color, cadcraft_color::Color::Index(1));
    assert!(common.linetype.eq_ignore_ascii_case("continuous"));
    assert_eq!(common.lineweight, cadcraft_doc::Lineweight::Mm100(25));

    h.state_mut().run("line", json!({"points":[[0,0],[10,0]]})).unwrap();
    h.state_mut().run("selectall", json!({})).unwrap();
    h.run_steps(3);
    choose(&mut h, "Color: Red", "Blue");
    let selection = h.state().session.selection();
    assert_eq!(h.state().session.doc().unwrap().entity(selection[0]).unwrap().common.color, cadcraft_color::Color::Index(5));
    assert_eq!(h.state().session.current_common().color, cadcraft_color::Color::Index(1));
}

#[test]
fn classic_workspace_styles_select_existing_styles() {
    use serde_json::json;
    let mut h = classic_harness();
    for (command, name) in [("style", "QA Text"), ("dimstyle", "QA Dimension"), ("tablestyle", "QA Table"), ("mleaderstyle", "QA Leader")] {
        h.state_mut().run(command, json!({"name": name, "current": false})).unwrap();
    }
    h.run_steps(3);
    for (label, name) in [
        ("Text Style: Standard", "QA Text"),
        ("Dimension Style: Standard", "QA Dimension"),
        ("Table Style: Standard", "QA Table"),
        ("Multileader Style: Standard", "QA Leader"),
    ] {
        choose(&mut h, label, name);
    }
    let doc = h.state().session.doc().unwrap();
    assert_eq!(doc.header.str("TEXTSTYLE", ""), "QA Text");
    assert_eq!(doc.header.str("DIMSTYLE", ""), "QA Dimension");
    assert_eq!(doc.header.str("CTABLESTYLE", ""), "QA Table");
    assert_eq!(doc.header.str("CMLEADERSTYLE", ""), "QA Leader");
}

fn check_status_labels_case(width: f32, height: f32, scale: f32, message: bool, overlaps: &mut Vec<String>) {
    let mut h = harness(width, height, scale, message);
    if let Ok(directory) = std::env::var("CRAFT_UI_VISUAL_DIR") {
        std::fs::create_dir_all(&directory).unwrap();
        h.render().unwrap().save(format!("{directory}/cad-{width}-{scale}-{message}.png")).unwrap();
    }
    let mut texts = Vec::new();
    for shape in &h.output().shapes {
        visible_text(&shape.shape, shape.clip_rect, &mut texts);
    }
    texts.retain(|(_, rect)| rect.center().y > height - 26.0);
    // The current tab is always drawn; the others move to the layout list when the bar is narrow.
    assert!(texts.iter().any(|(text, _)| text == "Model"));
    if width >= 1200.0 {
        assert!(texts.iter().any(|(text, _)| text == "Layout2"));
    }
    for (i, (first, first_rect)) in texts.iter().enumerate() {
        for (second, second_rect) in texts.iter().skip(i + 1) {
            if first_rect.intersects(*second_rect) {
                overlaps.push(format!("{width}px @{scale}: {first:?} {first_rect:?} overlaps {second:?} {second_rect:?}"));
            }
        }
    }
}

#[test]
fn status_labels_never_overlap_at_standard_and_compact_sizes() {
    let mut overlaps = Vec::new();
    for (width, height) in [(1200.0, 760.0), (900.0, 560.0)] {
        for scale in [1.0, 2.0] {
            for message in [false, true] {
                check_status_labels_case(width, height, scale, message, &mut overlaps);
            }
        }
    }
    assert!(overlaps.is_empty(), "{}", overlaps.join("\n"));
}

#[test]
fn layout_tabs_stay_anchored_when_toolsets_toggle_resize_or_move() {
    for scale in [1.0, 2.0] {
        let mut h = harness(1200.0, 760.0, scale, false);
        let tab_rects =
            |h: &Harness<'_, CadApp>| ["Model", "Layout1", "Layout2"].map(|name| h.get_by_role_and_label(egui::accesskit::Role::Tab, name).rect());
        let original = tab_rects(&h);
        for (command, params) in [
            ("ui.toggle.toolsets", serde_json::json!({})),
            ("ui.toggle.toolsets", serde_json::json!({})),
            ("ui.dock", serde_json::json!({"operation":"resizeSplit", "path":[], "size":{"FixedFirst":360.0}})),
            ("ui.dock", serde_json::json!({"operation":"float", "panel":"toolSets", "rect":[400,120,260,480]})),
            ("ui.dock", serde_json::json!({"operation":"move", "panel":"toolSets", "target":"canvas", "zone":"right"})),
            ("ui.toggle.toolsets", serde_json::json!({})),
            ("ui.toggle.toolsets", serde_json::json!({})),
            ("ui.dock.reset", serde_json::json!({})),
        ] {
            h.state_mut().run(command, params.clone()).unwrap();
            h.run_steps(5);
            assert_eq!(tab_rects(&h), original, "{command} {params} at scale {scale} must not move the tabs");
        }
        // A fixed but oversized blank reservation would stop the jump without fixing the layout.
        let gap = original[0].left() - h.get_by_label("Layout list").rect().right();
        assert!((0.0..=16.0).contains(&gap), "tabs must follow the layout actions, not reserve palette space: {gap}");
    }
}

#[test]
fn layout_tabs_and_add_button_work_with_toolsets_shown_or_hidden() {
    for visible in [true, false] {
        let mut h = harness(1400.0, 760.0, 1.0, false);
        h.state_mut().run("ui.toggle.toolsets", serde_json::json!({"on":visible})).unwrap();
        h.run_steps(5);
        h.get_by_role_and_label(egui::accesskit::Role::Tab, "Layout1").click();
        h.run_steps(3);
        assert_eq!(h.state().session.state().unwrap().space, cadcraft_engine::doc::Space::Paper("Layout1".into()));
        h.get_by_role_and_label(egui::accesskit::Role::Tab, "Model").click();
        h.run_steps(3);
        assert_eq!(h.state().session.state().unwrap().space, cadcraft_engine::doc::Space::Model);
        // There are two add buttons; exercise the one between Model and the paper-layout tabs.
        let model = h.get_by_role_and_label(egui::accesskit::Role::Tab, "Model").rect();
        h.get_all_by_label("New layout").find(|node| node.rect().left() > model.right()).unwrap().click();
        h.run_steps(3);
        assert_eq!(h.state().session.state().unwrap().space, cadcraft_engine::doc::Space::Paper("Layout3".into()));
        assert_eq!(h.state().session.doc().unwrap().layouts.len(), 3);
        h.get_by_role_and_label(egui::accesskit::Role::Tab, "Layout2").click();
        h.run_steps(3);
        assert_eq!(h.state().session.state().unwrap().space, cadcraft_engine::doc::Space::Paper("Layout2".into()));
    }
}

#[test]
fn compact_toolbar_overflow_keeps_help_reachable() {
    let mut h = harness(680.0, 560.0, 1.0, false);
    h.get_by_label("More toolbar commands").click();
    h.run_steps(3);
    h.get_by_label("Help").click();
    h.run_steps(3);
    assert_eq!(h.state().ui.dialog.as_deref(), Some("about"));
}

#[test]
fn toolbar_plot_preview_opens_dialog() {
    let mut h = harness(1200.0, 760.0, 1.0, false);
    h.get_by_label("Plot Preview").click();
    h.run_steps(3);
    assert_eq!(h.state().ui.dialog.as_deref(), Some("preview"));
}
