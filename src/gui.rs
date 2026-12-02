use crate::editor::Editor;
use imgui::{Condition, StyleColor as C, WindowFlags as W};

const CUBE: &str = "\u{eb29}";
const CODE: &str = "\u{eae9}";
const CAMERA: &str = "\u{ead9}";
const MOVE: &str = "\u{eb22}";
const PLAY: &str = "\u{eb2c}";
const PAUSE: &str = "\u{ead1}";
const STOP: &str = "\u{ead7}";
const SEARCH: &str = "\u{ea6d}";
// The bundled editor font has the cube glyph but not this icon-font's Actor
// codepoint. Reuse the verified glyph so hierarchy rows never degrade to `?`.
const ACTOR: &str = CUBE;

/// Shared by the viewport dropdown and the user's default navigation settings.
pub(crate) fn camera_speed_controls(ui: &imgui::Ui, view: &mut crate::viewport::View) -> bool {
    let before = (
        view.fly_speed,
        view.camera_speed_scalar,
        view.distance_scaled_speed,
    );
    ui.text("Camera Speed");
    ui.set_next_item_width(260.);
    let mut level = view.camera_speed_level();
    if ui
        .slider_config("##camera-speed-level", 1., 8.)
        .display_format("%.1f")
        .build(&mut level)
    {
        view.set_camera_speed_level(level);
    }
    #[cfg(test)]
    record_script_control(ui, "Camera Speed");
    if ui.is_item_hovered() {
        ui.tooltip_text("Slow to fast: 1 to 8. Ctrl+click to enter a value.\nRMB + mouse wheel changes the same speed while flying.");
    }
    ui.text("Camera Speed Scalar");
    ui.set_next_item_width(260.);
    if Drag::new("##camera-speed-scalar")
        .speed(0.1)
        .range(1., 128.)
        .display_format("%.2f")
        .build(ui, &mut view.camera_speed_scalar)
    {
        view.camera_speed_scalar = view.camera_speed_scalar.clamp(1., 128.);
    }
    #[cfg(test)]
    record_script_control(ui, "Camera Speed Scalar");
    if ui.is_item_hovered() {
        ui.tooltip_text(
            "Multiplies camera movement speed. Drag to adjust or click to type. Range: 1 to 128.",
        );
    }
    ui.checkbox(
        "Distance Based Camera Speed",
        &mut view.distance_scaled_speed,
    );
    #[cfg(test)]
    record_script_control(ui, "Distance Based Camera Speed");
    if ui.is_item_hovered() {
        ui.tooltip_text("Scale navigation speed by the distance to the orbit pivot.\nMove more slowly near the pivot and faster when farther away.");
    }
    ui.separator();
    ui.text_disabled(format!(
        "{:.2} units/s | Shift: 4x",
        view.navigation_speed()
    ));
    if ui.button("Reset Speed") {
        view.fly_speed = 5.;
        view.camera_speed_scalar = 1.;
        view.distance_scaled_speed = false;
    }
    #[cfg(test)]
    record_script_control(ui, "Reset Speed");
    before
        != (
            view.fly_speed,
            view.camera_speed_scalar,
            view.distance_scaled_speed,
        )
}

pub fn configure_input(io: &mut imgui::Io) {
    // Scene/HUD handles are drawn over images rather than ImGui buttons.
    // Their drags must never also move or undock the containing panel.
    io.config_windows_move_from_title_bar_only = true;
    io.config_drag_click_to_input_text = true;
}

/// Keep ImGui's numeric editing behavior, adding a consistent drag cursor.
pub struct Drag<T, L, F = &'static str>(imgui::Drag<T, L, F>);
impl<T: imgui::internal::DataTypeKind, L: AsRef<str>> Drag<T, L> {
    pub fn new(label: L) -> Self {
        Self(imgui::Drag::new(label))
    }
}
impl<T: imgui::internal::DataTypeKind, L: AsRef<str>, F: AsRef<str>> Drag<T, L, F> {
    pub fn speed(self, speed: f32) -> Self {
        Self(self.0.speed(speed))
    }
    pub fn range(self, min: T, max: T) -> Self {
        Self(self.0.range(min, max))
    }
    pub fn display_format<F2: AsRef<str>>(self, format: F2) -> Drag<T, L, F2> {
        Drag(self.0.display_format(format))
    }
    pub fn build(self, ui: &imgui::Ui, value: &mut T) -> bool {
        let changed = self.0.build(ui, value);
        numeric_cursor(ui);
        changed
    }
    pub fn build_array(self, ui: &imgui::Ui, values: &mut [T]) -> bool {
        let changed = self.0.build_array(ui, values);
        numeric_cursor(ui);
        changed
    }
}
fn numeric_cursor(ui: &imgui::Ui) {
    if ui.is_item_active()
        && ui.is_mouse_dragging(imgui::MouseButton::Left)
        && !unsafe { imgui::sys::igTempInputIsActive(imgui::sys::igGetActiveID()) }
    {
        ui.set_mouse_cursor(Some(imgui::MouseCursor::ResizeEW));
    }
}
pub(crate) fn text_input_active(ui: &imgui::Ui) -> bool {
    // Read-only text still consumes selection, copy and delete keys, although
    // ImGui correctly does not ask the OS to show a text-entry keyboard.
    ui.io().want_text_input
        || unsafe {
            let id = imgui::sys::igGetActiveID();
            id != 0 && !imgui::sys::igGetInputTextState(id).is_null()
        }
}

pub(crate) fn script_button(ui: &imgui::Ui, label: &str) -> bool {
    let pressed = ui.button(label);
    #[cfg(test)]
    record_script_control(ui, label);
    pressed
}
#[cfg(test)]
pub(crate) fn record_script_control(ui: &imgui::Ui, label: &str) {
    SCRIPT_BUTTONS.with(|buttons| {
        let a = ui.item_rect_min();
        let b = ui.item_rect_max();
        buttons
            .borrow_mut()
            .insert(label.into(), [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    });
}
/// Where the control recorded as `label` was drawn last frame (scripted UI tests).
#[cfg(test)]
pub(crate) fn script_control(label: &str) -> Option<[f32; 2]> {
    SCRIPT_BUTTONS.with(|buttons| buttons.borrow().get(label).copied())
}
#[cfg(test)]
pub(crate) fn script_control_labels() -> Vec<String> {
    SCRIPT_BUTTONS.with(|buttons| buttons.borrow().keys().cloned().collect())
}
#[cfg(test)]
pub(crate) fn clear_script_controls() {
    SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
}
#[cfg(test)]
thread_local! {static SCRIPT_BUTTONS:std::cell::RefCell<std::collections::BTreeMap<String,[f32;2]>>=const{std::cell::RefCell::new(std::collections::BTreeMap::new())};}
fn build_menu(ui: &imgui::Ui, e: &mut Editor) {
    let menu = ui.begin_menu("Build");
    #[cfg(test)]
    record_script_control(ui, "Build menu");
    if let Some(_menu) = menu {
        let enabled = crate::lighting_editor::can_start_bake(e);
        if ui
            .menu_item_config("Build Project")
            .enabled(enabled)
            .build()
        {
            e.action("build");
        }
        if ui
            .menu_item_config("Build Lighting")
            .enabled(enabled)
            .build()
        {
            crate::lighting_editor::start_bake(e);
        }
        #[cfg(test)]
        record_script_control(ui, "Build Lighting");
        if ui
            .menu_item_config("Bake Navigation")
            .enabled(enabled)
            .build()
        {
            crate::navigation::editor_bake(e);
        }
        if ui
            .menu_item_config("Camera Path...")
            .enabled(!e.playing)
            .build()
        {
            e.camera_path.open = true;
        }
        if ui
            .menu_item_config("Bake Visibility...")
            .enabled(!e.playing)
            .build()
        {
            e.visibility_bake.open = true;
        }
        if ui
            .menu_item_config("Add Navigation Bake Volume")
            .enabled(enabled)
            .build()
        {
            crate::navigation::create_volume(e);
        }
        ui.separator();
        if ui
            .menu_item_config("Package PSX Disc...")
            .enabled(enabled)
            .build()
        {
            e.action("export-disc");
        }
        if ui
            .menu_item_config("Export PS-EXE...")
            .enabled(enabled)
            .build()
        {
            e.action("export-ps-exe");
        }
        #[cfg(test)]
        record_script_control(ui, "Export PS-EXE...");
        if ui
            .menu_item_config("Export PsyQo Project...")
            .enabled(enabled)
            .build()
        {
            e.action("export");
        }
        ui.separator();
        if ui.menu_item("Lighting Settings...") {
            e.lighting_window = true;
        }
    }
}
fn script_creation_dialog(ui: &imgui::Ui, editor: &mut Editor) {
    if editor.script_creation {
        ui.open_popup("Create C++ script");
        editor.script_creation = false;
    }
    ui.modal_popup_config("Create C++ script").always_auto_resize(true).build(|| {
        let model = editor.object_model();
        let allowed: std::collections::BTreeSet<_> = editor.class_registry.eligible_parents()
            .filter(|parent| editor.script_creation_context.allows_parent(&editor.scene, model.as_deref(), parent))
            .map(|parent| parent.id.clone()).collect();
        ui.text_wrapped("Children inherit properties and lifecycle behavior. Override only events you intend to change.");
        ui.input_text("Asset name", &mut editor.script_name).hint("Enemy").build();
        ui.input_text("Folder", &mut editor.script_folder).hint("Enemies/Bosses (under assets/scripts)").build();
        ui.input_text("Search parents", &mut editor.script_search).build();
        let query=editor.script_search.to_lowercase();
        ui.child_window("parent-tree").size([520.,180.]).border(true).build(|| {
            for parent in ["epok::Actor3D","epok::Actor2D","epok::UIActor","epok::ActorComponent"] {
                if !editor.class_registry.named(parent).is_some_and(|class| allowed.contains(&class.id)) {continue;}
                if let Some(_node)=ui.tree_node_config(parent).default_open(true).push() {
                    if ui.selectable_config(format!("Use {parent}")).selected(editor.script_parent==parent).build() {editor.script_parent=parent.into();}
                    #[cfg(test)]
                    record_script_control(ui, parent);
                    parent_class_tree(ui,&editor.class_registry,parent,&query,&mut editor.script_parent,&allowed);
                }
            }
        });
        ui.text(format!("Parent: {}",editor.script_parent));
        ui.child_window("inherited-members").size([520.,140.]).border(true).build(|| {
            let name=&editor.script_parent;
            let mut chain=editor.class_registry.ancestry(name); chain.reverse();
            if chain.is_empty() {ui.text_disabled("Reload the reflected class catalog.");}
            for class in chain {
                ui.text_disabled(format!("{}{}",class.cpp_name,if class.abstract_class {" (abstract)"} else {""}));
                for p in &class.properties {ui.bullet_text(format!("{}: {} = {}",p.name,p.value_type.label(),p.default));}
                for f in &class.functions {
                    let params=f.parameters.iter().map(|p|format!("{}{} {}", if p.direction==crate::reflection_schema::Direction::ConstReference {"const "}else{""},p.value_type.label(),if p.direction==crate::reflection_schema::Direction::Value {p.name.clone()}else{format!("&{}",p.name)})).collect::<Vec<_>>().join(", ");
                    ui.bullet_text(format!("{}({}) -> {}{}",f.name,params,f.returns.label(),if f.abstract_method {" [pure virtual]"} else {""}));
                }
            }
        });
        if let Some(error)=&editor.script_error {ui.text_colored([1.,0.5,0.4,1.],error);}
        if script_button(ui,"Cancel") { ui.close_current_popup(); }
        ui.same_line();
        let parent_allowed = editor.class_registry.named(&editor.script_parent).is_some_and(|parent| allowed.contains(&parent.id));
        let create = {let _disabled=ui.begin_disabled(!parent_allowed); script_button(ui,"Create")};
        ui.same_line();
        let mut attach=false;
        let attachment_index = editor.script_creation_context.actor_index(&editor.scene, editor.selected);
        let attachment_error = attachment_index.ok_or_else(|| "Select an Actor to enable Create and Attach.".to_owned())
            .and_then(|index| {
                let parent=editor.class_registry.named(&editor.script_parent).ok_or("Select an ActorComponent parent.")?;
                crate::actor_scripts::validate_parent(&editor.scene,index,&parent.id,&editor.class_registry)
            }).err();
        ui.disabled(!parent_allowed || attachment_error.is_some() || editor.playing, || {attach=script_button(ui,"Create and Attach");});
        if let Some(error)=&attachment_error {ui.text_wrapped(error);}
        if create || attach {
            match crate::scripts::create_in(&editor.root, editor.script_name.trim(), editor.script_folder.trim(), &editor.script_parent, attach) {
                Ok(()) => {
                    let name = editor.script_name.trim().to_owned();
                    editor.refresh_scripts();
                    if attach {
                        editor.select_actor(attachment_index.map(|index| editor.scene.actors[index].id));
                        editor.attach(&name);
                    }
                    #[cfg(not(test))]
                    editor.open_code(&crate::scripts::source(&editor.root, &name), None);
                    ui.close_current_popup();
                }
                Err(error) => {editor.log(&error); editor.script_error=Some(error);}
            }
        }
    });
}
/// Lua authoring, presented exactly like the Blueprint creation dialog: one flat
/// list of eligible parents from the shared registry, then `lua_asset::create_in`.
fn lua_creation_dialog(ui: &imgui::Ui, editor: &mut Editor) {
    if editor.lua_creation {
        ui.open_popup("Create Lua class");
        editor.lua_creation = false;
    }
    ui.modal_popup_config("Create Lua class").always_auto_resize(true).build(|| {
        let model = editor.object_model();
        ui.text_wrapped("A Lua class is a real subclass of its parent: it inherits properties and overrides only the events it declares.");
        ui.input_text("Asset name", &mut editor.lua_name).hint("Guard").build();
        ui.input_text("Folder", &mut editor.lua_folder).hint("Enemies/Bosses (under assets/scripts)").build();
        ui.input_text("Search parent classes", &mut editor.lua_search).build();
        let query = editor.lua_search.to_lowercase();
        let mut parent = std::mem::take(&mut editor.lua_parent);
        ui.child_window("lua-parent-tree").size([540.,210.]).border(true).build(|| {
            for class in editor.class_registry.lua_parents() {
                if !editor.lua_creation_context.allows_parent(&editor.scene, model.as_deref(), class) {continue;}
                if !query.is_empty() && !class.cpp_name.to_lowercase().contains(&query) {continue;}
                let depth = editor.class_registry.ancestry(&class.cpp_name).len().saturating_sub(1);
                if ui.selectable_config(format!("{}{}{}", "  ".repeat(depth), class.cpp_name, if class.abstract_class {" (abstract)"} else {""})).selected(parent==class.cpp_name).build() {parent=class.cpp_name.clone();}
                #[cfg(test)]
                record_script_control(ui, &class.cpp_name);
            }
        });
        editor.lua_parent = parent;
        ui.text(format!("Parent: {}",editor.lua_parent));
        ui.child_window("lua-inherited").size([540.,120.]).border(true).build(|| {
            for property in editor.class_registry.properties(&editor.lua_parent) {ui.bullet_text(format!("{}: {} = {}",property.name,property.value_type.label(),property.default));}
            for class in editor.class_registry.ancestry(&editor.lua_parent) {for function in &class.functions {if function.event {ui.bullet_text(format!("Event {}({})", function.name,function.parameters.iter().map(|p|p.value_type.label()).collect::<Vec<_>>().join(", ")));}}}
        });
        if let Some(error)=&editor.lua_error {ui.text_colored([1.,0.5,0.4,1.],error);}
        if script_button(ui,"Cancel") {ui.close_current_popup();}
        ui.same_line();
        let parent_allowed = editor.class_registry.lua_parents().any(|class| class.cpp_name==editor.lua_parent
            && editor.lua_creation_context.allows_parent(&editor.scene, model.as_deref(), class));
        let create = {let _disabled=ui.begin_disabled(!parent_allowed); script_button(ui,"Create")};
        ui.same_line();
        let mut attach=false;
        let attachment_index = editor.lua_creation_context.actor_index(&editor.scene, editor.selected);
        let attachment_error = attachment_index.ok_or_else(|| "Select an Actor to enable Create and Attach.".to_owned())
            .and_then(|index| {
                let parent=editor.class_registry.named(&editor.lua_parent).ok_or("Select an ActorComponent parent.")?;
                crate::actor_scripts::validate_parent(&editor.scene,index,&parent.id,&editor.class_registry)
            }).err();
        ui.disabled(!parent_allowed || attachment_error.is_some() || editor.playing, || {attach=script_button(ui,"Create and Attach");});
        if let Some(error)=&attachment_error {ui.text_wrapped(error);}
        if create || attach {
            let parent = editor.lua_parent.clone();
            match crate::lua_asset::create_in(&editor.root, editor.lua_name.trim(), editor.lua_folder.trim(), &parent) {
                Ok(path) => {
                    let name = editor.lua_name.trim().to_owned();
                    editor.refresh_scripts();
                    editor.assets.refresh();
                    if attach {
                        editor.select_actor(attachment_index.map(|index| editor.scene.actors[index].id));
                        editor.attach(&name);
                    }
                    #[cfg(not(test))]
                    editor.open_code(&path, None);
                    #[cfg(test)]
                    let _ = path;
                    ui.close_current_popup();
                }
                Err(error) => {editor.log(&error); editor.lua_error=Some(error);}
            }
        }
    });
}
fn parent_class_tree(
    ui: &imgui::Ui,
    registry: &crate::blueprint::Registry,
    parent: &str,
    query: &str,
    selected: &mut String,
    allowed: &std::collections::BTreeSet<String>,
) {
    for class in registry
        .eligible_parents()
        .filter(|c| c.id != crate::object_model::OBJECT_ID)
        .filter(|c| allowed.contains(&c.id))
    {
        let direct = class
            .parent
            .as_ref()
            .and_then(|id| registry.classes.get(id))
            .map(|p| p.cpp_name.as_str())
            .unwrap_or("epok::Object");
        if direct != parent {
            continue;
        }
        let visible = query.is_empty()
            || registry.eligible_parents().any(|candidate| {
                candidate.cpp_name.to_lowercase().contains(query)
                    && allowed.contains(&candidate.id)
                    && registry
                        .ancestry(&candidate.cpp_name)
                        .iter()
                        .any(|ancestor| ancestor.id == class.id)
            });
        if !visible {
            continue;
        }
        ui.tree_node_config(&class.id)
            .label::<&str, _>(&class.cpp_name)
            .default_open(true)
            .build(|| {
                if ui
                    .selectable_config(format!(
                        "Use {}{}",
                        class.cpp_name,
                        if class.abstract_class {
                            " (abstract)"
                        } else {
                            ""
                        }
                    ))
                    .selected(*selected == class.cpp_name)
                    .build()
                {
                    *selected = class.cpp_name.clone();
                }
                #[cfg(test)]
                record_script_control(ui, &class.cpp_name);
                parent_class_tree(ui, registry, &class.cpp_name, query, selected, allowed);
            });
    }
}

/// Both Inspector presentations use the same reflected, compatible components.
fn add_component_menu(ui: &imgui::Ui, editor: &mut Editor, actor: uuid::Uuid) -> bool {
    let mut added = false;
    ui.popup("add-component", || {
        let classes = editor.addable_component_classes(actor);
        let model = editor.object_model();
        let category = |group, name: &str| {
            if model
                .as_ref()
                .and_then(|m| m.class(name))
                .and_then(crate::game_helper_catalog::group)
                .is_some()
            {
                "Game Helpers"
            } else {
                group
            }
        };
        for group in ["Game Helpers", "Shared", "Domain"] {
            if !classes
                .iter()
                .any(|(g, class, _)| category(*g, class) == group)
            {
                continue;
            }
            ui.text_disabled(group);
            for (_, class, label) in classes
                .iter()
                .filter(|(g, class, _)| category(*g, class) == group)
            {
                if ui.menu_item(label) {
                    if editor.catalog.iter().any(|script| script.name == *class) {
                        editor.select_actor(Some(actor));
                        editor.attach(class);
                    } else {
                        editor.add_actor_component(actor, class);
                    }
                    added = true;
                }
                #[cfg(test)]
                record_script_control(ui, class);
                if ui.is_item_hovered() {
                    ui.tooltip_text(class);
                }
            }
        }
        ui.separator();
        if ui.menu_item("Create C++ ActorComponent...") {
            editor.action("new-script");
            editor.script_creation_context =
                crate::actor_scripts::CreationContext::Component(actor);
        }
        #[cfg(test)]
        record_script_control(ui, "Create C++ ActorComponent...");
        if ui.menu_item("Create Blueprint ActorComponent...") {
            crate::blueprint_workflow::begin_component(editor, actor);
        }
        #[cfg(test)]
        record_script_control(ui, "Create Blueprint ActorComponent...");
        if ui.menu_item("Create Lua ActorComponent...") {
            editor.action("new-lua");
            editor.lua_creation_context = crate::actor_scripts::CreationContext::Component(actor);
        }
        #[cfg(test)]
        record_script_control(ui, "Create Lua ActorComponent...");
    });
    added
}
pub(crate) const fn gray(v: u8) -> [f32; 4] {
    let f = v as f32 / 255.;
    [f, f, f, 1.]
}
pub fn theme(style: &mut imgui::Style) {
    style.use_dark_colors();
    style.window_rounding = 0.;
    style.child_rounding = 0.;
    style.frame_rounding = 3.;
    style.grab_rounding = 1.;
    style.tab_rounding = 3.;
    style.popup_rounding = 2.;
    style.window_border_size = 1.;
    style.child_border_size = 1.;
    style.frame_border_size = 1.;
    style.window_padding = [10., 8.];
    style.frame_padding = [7., 4.];
    style.item_spacing = [7., 6.];
    style.item_inner_spacing = [5., 4.];
    style.cell_padding = [8., 6.];
    style.indent_spacing = 16.;
    style.scrollbar_size = 12.;
    style.scrollbar_rounding = 4.;
    for (kind, v) in [
        (C::WindowBg, 28),
        (C::ChildBg, 28),
        (C::PopupBg, 32),
        (C::Border, 48),
        (C::MenuBarBg, 18),
        (C::TitleBg, 18),
        (C::TitleBgActive, 22),
        (C::TitleBgCollapsed, 18),
        (C::FrameBg, 15),
        (C::FrameBgHovered, 48),
        (C::FrameBgActive, 52),
        (C::Button, 49),
        (C::ButtonHovered, 65),
        (C::ButtonActive, 57),
        (C::Tab, 20),
        (C::TabActive, 43),
        (C::TabUnfocused, 20),
        (C::TabUnfocusedActive, 36),
        (C::TabHovered, 57),
        (C::Separator, 48),
        (C::ResizeGrip, 48),
        (C::ScrollbarBg, 22),
        (C::ScrollbarGrab, 70),
        (C::Text, 222),
        (C::TextDisabled, 146),
        (C::TableRowBg, 30),
        (C::TableRowBgAlt, 33),
    ] {
        style.colors[kind as usize] = gray(v);
    }
    style.colors[C::Header as usize] = [0.075, 0.28, 0.48, 1.];
    style.colors[C::HeaderHovered as usize] = gray(57);
    style.colors[C::HeaderActive as usize] = [0.08, 0.32, 0.58, 1.];
    style.colors[C::CheckMark as usize] = [0.2, 0.6, 1., 1.];
    style.colors[C::SliderGrab as usize] = [0.2, 0.6, 1., 1.];
    style.colors[C::SliderGrabActive as usize] = [0.35, 0.7, 1., 1.];
    style.colors[C::DockingEmptyBg as usize] = gray(18);
    style.colors[C::ModalWindowDimBg as usize] = [0., 0., 0., 0.55];
}

/// Place labels before values; stack them when a dock panel becomes narrow.
/// Camera background: a flat sky colour, or a sky/horizon/ground gradient
/// split at the true horizon, with a swatch of how it reads top to bottom.
fn sky_background(ui: &imgui::Ui, entity: &mut crate::scene::Actor) {
    let mut mode = usize::from(entity.camera_sky_gradient.is_some());
    let labels = ["Flat sky color", "Sky gradient"];
    ui.set_next_item_width(-1.);
    if let Some(_combo) = ui.begin_combo(field(ui, "Background"), labels[mode]) {
        for (i, label) in labels.iter().enumerate() {
            if ui.selectable_config(label).selected(i == mode).build() {
                mode = i;
            }
        }
    }
    if ui.is_item_hovered() {
        ui.tooltip_text(
            "What the camera shows where there is no geometry.\n\
             Flat sky color: one colour everywhere.\n\
             Sky gradient: sky overhead, a horizon colour, and a ground colour below \
             the horizon, so holes in the level look like ground, not sky.",
        );
    }
    match (mode, entity.camera_sky_gradient) {
        (0, Some(_)) => entity.camera_sky_gradient = None,
        (1, None) => {
            entity.camera_sky_gradient =
                Some(crate::scene::SkyGradient::for_sky(entity.camera_sky_color))
        }
        _ => {}
    }
    let Some(mut gradient) = entity.camera_sky_gradient else {
        ui.color_edit3(field(ui, "Sky Color"), &mut entity.camera_sky_color);
        return;
    };
    let mut sky = entity.camera_sky_color;
    ui.color_edit3(field(ui, "Sky"), &mut sky);
    if ui.is_item_hovered() {
        ui.tooltip_text("Colour overhead, reached about 45 degrees above the horizon.");
    }
    ui.color_edit3(field(ui, "Horizon"), &mut gradient.horizon);
    if ui.is_item_hovered() {
        ui.tooltip_text("Colour along the horizon line.");
    }
    ui.color_edit3(field(ui, "Ground"), &mut gradient.ground);
    if ui.is_item_hovered() {
        ui.tooltip_text("Colour below the horizon, reached about 15 degrees down. Shown through gaps and pits in the level.");
    }
    // Swatch: sky at the top, horizon in the middle, ground at the bottom.
    let _ = field(ui, "Preview");
    let width = ui.content_region_avail()[0].max(40.);
    let height = ui.frame_height() * 2.;
    let origin = ui.cursor_screen_pos();
    ui.dummy([width, height]);
    let rgba = |c: [f32; 3]| imgui::ImColor32::from_rgba_f32s(c[0], c[1], c[2], 1.);
    let middle = origin[1] + height * 0.55;
    let draw = ui.get_window_draw_list();
    draw.add_rect_filled_multicolor(
        origin,
        [origin[0] + width, middle],
        rgba(sky),
        rgba(sky),
        rgba(gradient.horizon),
        rgba(gradient.horizon),
    );
    draw.add_rect_filled_multicolor(
        [origin[0], middle],
        [origin[0] + width, origin[1] + height],
        rgba(gradient.horizon),
        rgba(gradient.horizon),
        rgba(gradient.ground),
        rgba(gradient.ground),
    );
    draw.add_line(
        [origin[0], middle],
        [origin[0] + width, middle],
        [1., 1., 1., 0.25],
    )
    .build();
    entity.camera_sky_color = sky;
    entity.camera_sky_gradient = Some(gradient);
}

pub(crate) fn field(ui: &imgui::Ui, label: &str) -> String {
    let visible = label.split("##").next().unwrap_or(label);
    let start = ui.cursor_pos()[0];
    let width = ui.content_region_avail()[0];
    ui.align_text_to_frame_padding();
    // The property editor keeps its two columns at any panel width, shortening a
    // long label rather than pushing its value onto a second line.
    if crate::inspector_theme::active() && width >= 170. {
        let column = crate::inspector_theme::label_column(width);
        clipped(ui, visible, column - 8.);
        ui.same_line_with_pos(start + column);
        ui.set_next_item_width(-1.);
        return format!("##{label}");
    }
    ui.text_wrapped(visible);
    let label_width = (width * 0.38).clamp(100., 170.);
    if width >= 340. && ui.calc_text_size(visible)[0] < label_width - 8. {
        ui.same_line_with_pos(start + label_width);
    }
    ui.set_next_item_width(-1.);
    format!("##{label}")
}

/// A property row whose value is a toggle: the label keeps the row's left column
/// and the box lines up with the other values.
pub(crate) fn toggle(ui: &imgui::Ui, label: &str, value: &mut bool) -> bool {
    if !crate::inspector_theme::active() {
        return ui.checkbox(label, value);
    }
    let id = field(ui, label);
    ui.checkbox(id, value)
}

/// Continue a toolbar row only when the next control fits inside this panel.
pub(crate) fn inline(ui: &imgui::Ui, label: &str) {
    inline_width(ui, ui.calc_text_size(label)[0] + ui.frame_height() + 8.);
}
pub(crate) fn inline_width(ui: &imgui::Ui, width: f32) {
    let right = ui.cursor_screen_pos()[0] + ui.content_region_avail()[0];
    if ui.item_rect_max()[0] + 7. + width <= right {
        ui.same_line();
    }
}

pub(crate) fn muted(ui: &imgui::Ui, text: impl AsRef<str>) {
    let _color = ui.push_style_color(C::Text, gray(146));
    ui.text_wrapped(text);
}

pub(crate) fn clipped(ui: &imgui::Ui, text: &str, width: f32) {
    let mut visible = text.to_string();
    if ui.calc_text_size(text)[0] > width {
        while !visible.is_empty() && ui.calc_text_size(format!("{visible}...").as_str())[0] > width
        {
            visible.pop();
        }
        visible.push_str("...");
    }
    ui.text(&visible);
    if visible != text && ui.is_item_hovered() {
        ui.tooltip_text(text);
    }
}
pub(crate) fn icon(ui: &imgui::Ui, glyph: &str, id: &str, tip: &str, active: bool) -> bool {
    let panel = crate::inspector_theme::active();
    let _color = ui.push_style_color(
        C::Button,
        if active {
            [0.19, 0.37, 0.52, 1.]
        } else {
            gray(49)
        },
    );
    // In the property editor the state toggles are part of a row, so they take
    // its height instead of their own.
    let size = if panel {
        [26., ui.frame_height()]
    } else {
        [28., 21.]
    };
    let result = ui.button_with_size(format!("{glyph}##{id}"), size);
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tooltip_text(tip);
    }
    result
}
// Toolbar glyphs (Font Awesome; listed in platform::EDITOR_FA_GLYPHS).
const HAMMER: &str = "\u{f6e3}";
const DISC: &str = "\u{f51f}";
const COLUMNS: &str = "\u{f0db}";
const CHEVRON: &str = "\u{f078}";
const MAGNIFIER: &str = "\u{f002}";
const TOOLBAR_BUTTON_HEIGHT: f32 = 28.;
const TOOLBAR_GAP: f32 = 6.;
const TOOLBAR_SEPARATOR: f32 = 17.;

fn toolbar_button_width(ui: &imgui::Ui, glyph: &str, label: &str, dropdown: bool) -> f32 {
    let mut width = 12. + ui.calc_text_size(glyph)[0] + 7. + ui.calc_text_size(label)[0] + 12.;
    if dropdown {
        width += ui.calc_text_size(CHEVRON)[0] + 8.;
    }
    width
}

/// A labelled toolbar action: tinted icon, text, optional dropdown chevron, and
/// the same rounded frame, hover and pressed states for every button.
fn toolbar_button(
    ui: &imgui::Ui,
    id: &str,
    glyph: &str,
    tint: [f32; 4],
    label: &str,
    dropdown: bool,
    tip: &str,
) -> bool {
    let width = toolbar_button_width(ui, glyph, label, dropdown);
    let p = ui.cursor_screen_pos();
    let pressed = ui.invisible_button(id, [width, TOOLBAR_BUTTON_HEIGHT]);
    #[cfg(test)]
    record_script_control(ui, label);
    let (hovered, held) = (ui.is_item_hovered(), ui.is_item_active());
    let (fill, border) = if held {
        (gray(34), [0.2, 0.52, 0.85, 1.])
    } else if hovered {
        (gray(60), gray(88))
    } else {
        (gray(43), gray(58))
    };
    let draw = ui.get_window_draw_list();
    let b = [p[0] + width, p[1] + TOOLBAR_BUTTON_HEIGHT];
    draw.add_rect(p, b, fill).filled(true).rounding(4.).build();
    draw.add_rect(p, b, border).rounding(4.).build();
    let y = p[1] + (TOOLBAR_BUTTON_HEIGHT - ui.text_line_height()) * 0.5;
    let mut x = p[0] + 12.;
    draw.add_text([x, y], tint, glyph);
    x += ui.calc_text_size(glyph)[0] + 7.;
    draw.add_text([x, y], gray(if hovered { 245 } else { 225 }), label);
    if dropdown {
        x += ui.calc_text_size(label)[0] + 8.;
        draw.add_text([x, y + 1.], gray(160), CHEVRON);
    }
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::DELAY_SHORT) {
        ui.tooltip_text(tip);
    }
    pressed
}

/// The toolbar's entry to global search: drawn as a search field with its
/// shortcut, so it reads as a place to type rather than another action.
fn toolbar_search(ui: &imgui::Ui, width: f32) -> bool {
    let p = ui.cursor_screen_pos();
    let pressed = ui.invisible_button("##toolbar-search", [width, TOOLBAR_BUTTON_HEIGHT]);
    #[cfg(test)]
    record_script_control(ui, "Search");
    let hovered = ui.is_item_hovered();
    let draw = ui.get_window_draw_list();
    let b = [p[0] + width, p[1] + TOOLBAR_BUTTON_HEIGHT];
    draw.add_rect(p, b, gray(if hovered { 24 } else { 19 }))
        .filled(true)
        .rounding(14.)
        .build();
    draw.add_rect(p, b, if hovered { gray(92) } else { gray(58) })
        .rounding(14.)
        .build();
    let y = p[1] + (TOOLBAR_BUTTON_HEIGHT - ui.text_line_height()) * 0.5;
    draw.add_text([p[0] + 12., y], gray(150), MAGNIFIER);
    draw.add_text(
        [p[0] + 34., y],
        gray(if hovered { 175 } else { 135 }),
        "Search...",
    );
    let shortcut = "Ctrl+P";
    let key_width = ui.calc_text_size(shortcut)[0] + 10.;
    let key_x = b[0] - 8. - key_width;
    if key_x > p[0] + 34. + ui.calc_text_size("Search...")[0] + 8. {
        draw.add_rect([key_x, p[1] + 6.], [key_x + key_width, b[1] - 6.], gray(40))
            .filled(true)
            .rounding(3.)
            .build();
        draw.add_text([key_x + 5., y], gray(150), shortcut);
    }
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::DELAY_SHORT) {
        ui.tooltip_text("Search scripts, Blueprints, scenes, assets, actors and settings (Ctrl+P)");
    }
    pressed
}

fn toolbar_separator(ui: &imgui::Ui) {
    ui.same_line_with_spacing(0., 0.);
    let p = ui.cursor_screen_pos();
    let x = p[0] + TOOLBAR_SEPARATOR * 0.5;
    ui.get_window_draw_list()
        .add_line(
            [x, p[1] + 5.],
            [x, p[1] + TOOLBAR_BUTTON_HEIGHT - 5.],
            gray(62),
        )
        .build();
    ui.dummy([TOOLBAR_SEPARATOR, TOOLBAR_BUTTON_HEIGHT]);
    ui.same_line_with_spacing(0., 0.);
}

/// Right-hand toolbar group: build actions | search | layout.
fn toolbar_actions(ui: &imgui::Ui, e: &mut Editor, width: f32, height: f32) {
    let search_width = (width * 0.16).clamp(150., 230.);
    let actions = [
        (
            "##toolbar-build",
            HAMMER,
            [0.97, 0.72, 0.33, 1.],
            "Build",
            "Compile the game for the selected target",
            "build",
        ),
        (
            "##toolbar-package-disc",
            DISC,
            [0.46, 0.72, 0.97, 1.],
            "Package Disc",
            "Build a PlayStation disc image of the project",
            "export-disc",
        ),
    ];
    let total = actions
        .iter()
        .map(|(_, glyph, _, label, _, _)| toolbar_button_width(ui, glyph, label, false))
        .sum::<f32>()
        + TOOLBAR_GAP
        + TOOLBAR_SEPARATOR * 2.
        + search_width
        + toolbar_button_width(ui, COLUMNS, "Layout", true);
    let top = ((height - TOOLBAR_BUTTON_HEIGHT) * 0.5).floor();
    ui.same_line_with_pos((width - total - 12.).max(0.));
    ui.set_cursor_pos([ui.cursor_pos()[0], top]);
    for (i, (id, glyph, tint, label, tip, action)) in actions.into_iter().enumerate() {
        if i > 0 {
            ui.same_line_with_spacing(0., TOOLBAR_GAP);
        }
        if toolbar_button(ui, id, glyph, tint, label, false, tip) {
            e.action(action);
        }
    }
    toolbar_separator(ui);
    if toolbar_search(ui, search_width) {
        e.global_search.open_with("");
    }
    toolbar_separator(ui);
    if toolbar_button(
        ui,
        "##toolbar-layout",
        COLUMNS,
        gray(200),
        "Layout",
        true,
        "Window layouts",
    ) {
        ui.open_popup("layout-menu");
    }
    let anchor = [ui.item_rect_max()[0], ui.item_rect_max()[1] + 4.];
    if crate::busy_ui::popup_open("layout-menu") {
        unsafe {
            imgui::sys::igSetNextWindowPos(
                anchor.into(),
                imgui::sys::ImGuiCond_Appearing as i32,
                [1., 0.].into(),
            );
        }
    }
    let _vars = [
        ui.push_style_var(imgui::StyleVar::WindowPadding([10., 8.])),
        ui.push_style_var(imgui::StyleVar::ItemSpacing([10., 7.])),
        ui.push_style_var(imgui::StyleVar::PopupRounding(4.)),
    ];
    ui.popup("layout-menu", || {
        if ui
            .menu_item_config("Sequencer")
            .enabled(e.timeline_editor.open)
            .build()
        {
            e.timeline_editor.layout = true;
        }
        if ui.menu_item("Default") {
            e.reset_layout = true;
        }
    });
    // A crisp edge between the toolbar band and the dock space below.
    let window = ui.window_pos();
    ui.get_window_draw_list()
        .add_line(
            [window[0], window[1] + height - 1.],
            [window[0] + width, window[1] + height - 1.],
            gray(16),
        )
        .build();
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    ui: &imgui::Ui,
    e: &mut Editor,
    scene_textures: [imgui::TextureId; 3],
    game: Option<imgui::TextureId>,
    game_overlay: Option<imgui::TextureId>,
    asset_font: imgui::FontId,
    image_size: [f32; 2],
    initial: &mut bool,
) {
    if e.critical_busy() {
        e.console.force_follow();
        e.scene_navigation = false;
        e.scene_look = false;
        e.raw_look = None;
        e.drag_axis = None;
        e.scene_orientation.cancel();
        e.hud_drag = None;
        e.game_capture = false;
        crate::busy_ui::background(ui, || {
            draw_workspace(
                ui,
                e,
                scene_textures,
                game,
                game_overlay,
                asset_font,
                image_size,
                initial,
                true,
            )
        });
        crate::busy_ui::editor(ui, e);
    } else {
        crate::busy_ui::finish(ui);
        draw_workspace(
            ui,
            e,
            scene_textures,
            game,
            game_overlay,
            asset_font,
            image_size,
            initial,
            false,
        );
        if e.critical_busy() {
            crate::busy_ui::editor(ui, e);
        } else {
            crate::memory_ui::window(ui, e);
        }
    }
    // Panel buttons change the geometry selection too; show it this frame.
    crate::mesh_editor::redraw_on_change(e);
}

#[allow(clippy::too_many_arguments)]
fn draw_workspace(
    ui: &imgui::Ui,
    e: &mut Editor,
    scene_textures: [imgui::TextureId; 3],
    game: Option<imgui::TextureId>,
    game_overlay: Option<imgui::TextureId>,
    asset_font: imgui::FontId,
    image_size: [f32; 2],
    initial: &mut bool,
    background: bool,
) {
    let [scene, hud_texture, brand_texture] = scene_textures;
    if std::env::args().any(|arg| arg == "--screenshot-content-browser") {
        crate::project_browser::window(ui, e, asset_font);
        crate::asset_ui::windows(ui, e);
        return;
    }
    if e.timeline_editor.layout && e.timeline_editor.open {
        e.view_dirty = true;
        e.scene_look = false;
        scene_view(ui, e, scene, hud_texture, image_size);
        e.timeline_editor
            .draw(ui, &e.root, &e.class_registry, &e.scene, &e.assets.index);
        if ui.is_key_pressed(imgui::Key::Escape) && !ui.io().want_text_input {
            e.timeline_editor.layout = false;
            e.reset_layout = true;
        }
        return;
    }
    let size = ui.io().display_size;
    let menu_height = ui.frame_height();
    let toolbar_height = 40.;
    let status_height = ui.text_line_height() + 12.;
    let workspace_top = menu_height + toolbar_height;
    let workspace_height = (size[1] - workspace_top - status_height).max(1.);
    let reset = *initial || e.reset_layout;
    ui.main_menu_bar(|| {
        ui.menu("File", || {
            if ui.menu_item("Projects... (New / Open / Close)") {
                e.hub_requested = true;
            }
            if ui.menu_item("Open Project Folder") {
                crate::project_browser::reveal(&e.root);
            }
            ui.separator();
            if ui.menu_item("Save\tCtrl+S") {
                e.save_all();
            }
            if ui.menu_item("Reload Scene") {
                e.action("reload");
            }
            ui.separator();
            if ui.menu_item("Exit") {
                request_exit(e);
            }
        });
        ui.menu("Edit", || {
            for (label, shortcut, enabled, redo) in [
                ("Undo Scene Edit", "Ctrl+Z", e.can_undo_scene(), false),
                ("Redo Scene Edit", "Ctrl+Y", e.can_redo_scene(), true),
            ] {
                if ui
                    .menu_item_config(label)
                    .shortcut(shortcut)
                    .enabled(enabled && !e.playing)
                    .build()
                    && let Err(error) = if redo { e.redo_scene() } else { e.undo_scene() }
                {
                    e.log(error);
                }
            }
            ui.separator();
            for (label, redo) in [
                ("Undo Component Attachment / Blueprint Edit", false),
                ("Redo Component Attachment / Blueprint Edit", true),
            ] {
                if ui.menu_item(label)
                    && let Err(error) = e.undo_attachment(redo)
                {
                    e.log(error);
                }
            }
            ui.separator();
            if ui.menu_item("Duplicate\tCtrl+D") {
                e.action("duplicate");
            }
            if ui.menu_item("Delete\tDel") {
                e.action("delete");
            }
            ui.separator();
            if ui.menu_item("Frame Selected\tF") {
                e.action("frame-selected");
            }
            ui.separator();
            if ui.menu_item("Editor Preferences...") {
                crate::settings_ui::open_preferences(e);
            }
            if ui.menu_item("Project Settings...") {
                crate::settings_ui::open_project(e);
            }
        });
        ui.menu("Assets", || {
            if ui.menu_item("Import sample character (FBX)...")
                && let Err(error) = crate::skeletal_ui::sample(e)
            {
                e.log(error);
            }
            if ui.menu_item("Create > C++ Script") {
                e.action("new-script");
            }
            if ui.menu_item("Create > Lua Class") {
                e.action("new-lua");
            }
            if ui.menu_item("Open Code Workspace") {
                e.open_code(&e.root.join("assets"), None);
            }
        });
        ui.menu("GameObject", || {
            let actors = placeable_actor_classes(e);
            let mut actor_class = None;
            if let Some(command) = creation_menu(ui, false, &actors, &mut actor_class) {
                e.action(command);
            }
            if let Some(class) = actor_class {
                e.create_actor(&class);
            }
            ui.separator();
            let room_root = e
                .selected_actor
                .filter(|id| e.scene.actors.iter().any(|a| a.logical_parent == Some(*id)));
            if ui
                .menu_item_config(format!(
                    "{} Save Selection as Dungeon Room...",
                    crate::dungeon_room_editor::ICON
                ))
                .enabled(room_root.is_some())
                .build()
                && let Some(id) = room_root
            {
                crate::dungeon_room_editor::save_selection(e, id);
            }
            if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
                ui.tooltip_text(
                    "Make the selected actor's children a room the Dungeon Generator can place.",
                );
            }
        });
        build_menu(ui, e);
        ui.menu("Window", || {
            if ui.menu_item("Code Editor") {
                e.open_code(&e.root.join("assets/scripts"), None);
            }
            if ui.menu_item("Code Editor Setup") {
                e.open_code(&e.root.join("assets/scripts"), None);
                e.script_editor.setup_requested = true;
            }
            if ui.menu_item("Artifact Dependencies") {
                e.artifact_dependencies.open = true;
            }
            if ui.menu_item("Lighting") {
                e.lighting_window = true;
            }
            if ui.menu_item("PocketStation") {
                crate::pocketstation_ui::open(e);
            }
            if ui.menu_item("Strings (Localization)") {
                crate::localization_editor::open(e);
            }
            for name in [
                c"\u{eb86} Hierarchy###Hierarchy",
                c"\u{eb29} Scene###Scene",
                c"\u{ec17} Game###Game",
                c"\u{ea74} Inspector###Inspector",
                c"\u{eb30} Project###Project",
                c"\u{eb9b} Console###Console",
            ] {
                if ui.menu_item(
                    name.to_string_lossy()
                        .split("###")
                        .next()
                        .unwrap_or_default(),
                ) {
                    unsafe {
                        imgui::sys::igSetWindowFocus_Str(name.as_ptr());
                    }
                }
            }
            ui.separator();
            if ui.menu_item("Reset Layout") {
                e.reset_layout = true;
            }
            if ui
                .menu_item_config("Emulator Debugger")
                .enabled(e.playing && e.emulator_pid.is_some())
                .selected(e.emulator_visible && e.playing)
                .build()
            {
                e.emulator_visible = !e.emulator_visible;
                if let Some(pid) = e.emulator_pid {
                    crate::native::emulator_window(pid, e.emulator_visible);
                }
            }
        });
        ui.menu("Help", || {
            ui.text("Epok | PSX editor");
            ui.text("Rust / Dear ImGui / PsyQo");
            ui.separator();
            if ui.menu_item("About Epok...") {
                e.about_requested = true;
            }
        });
    });
    about_dialog(ui, e);
    // Ctrl+P works from text fields too: it never edits text in ImGui.
    if !background
        && !e.game_capture
        && ui.io().key_ctrl
        && !ui.io().key_shift
        && !ui.io().key_alt
        && ui.is_key_pressed_no_repeat(imgui::Key::P)
        && !e.global_search.is_open()
        // Opening a popup at the root level would dismiss another open dialog.
        && !unsafe {
            imgui::sys::igIsPopupOpen_ID(
                0,
                (imgui::sys::ImGuiPopupFlags_AnyPopupId
                    | imgui::sys::ImGuiPopupFlags_AnyPopupLevel) as i32,
            )
        }
    {
        e.global_search.open_with("");
    }
    if !background && !text_input_active(ui) && !e.game_capture {
        crate::mesh_editor::shortcuts(ui, e);
        crate::terrain_editor::shortcuts(ui, e);
        if ui.io().key_ctrl && ui.is_key_pressed(imgui::Key::S) {
            e.save_all();
        }
        if !e.mesh_editor.open
            && !e.blueprint_editor.focused
            && !e.timeline_editor.focused
            && !e.project_browser.focused
            && ui.io().key_ctrl
            && ui.is_key_pressed(imgui::Key::D)
        {
            e.action("duplicate");
        }
    }
    let fixed = W::NO_TITLE_BAR
        | W::NO_MOVE
        | W::NO_RESIZE
        | W::NO_COLLAPSE
        | W::NO_DOCKING
        | W::NO_SAVED_SETTINGS
        | W::NO_SCROLLBAR;
    let _padding = ui.push_style_var(imgui::StyleVar::WindowPadding([10., 7.]));
    ui.window("Toolbar")
        .position([0., menu_height], Condition::Always)
        .size([size[0], toolbar_height], Condition::Always)
        .flags(fixed)
        .build(|| {
            imgui::Image::new(brand_texture, [22., 22.]).build(ui);
            ui.same_line_with_spacing(0., 6.);
            ui.text("Epok");
            ui.same_line();
            ui.text_disabled("/  PSX");
            ui.same_line_with_pos(((size[0] - 180.) * 0.5).max(140.));
            if icon(
                ui,
                if e.job.is_some() { STOP } else { PLAY },
                "play",
                "Play / Stop PSX",
                e.job.is_some(),
            ) {
                e.action("play");
            }
            ui.same_line_with_spacing(0., 1.);
            crate::play_ui::toolbar(ui, e);
            ui.same_line_with_spacing(0., 3.);
            ui.disabled(e.job.is_some() || e.dependencies.busy(), || {
                if crate::memory_ui::button(ui) {
                    e.show_memory_report();
                }
            });
            if e.playing {
                ui.same_line_with_spacing(0., 3.);
                ui.disabled(e.serial_ui.command_pending, || {
                    if icon(ui, PAUSE, "pause", "Pause / Resume", e.paused) {
                        e.action("pause");
                    }
                });
                ui.same_line_with_spacing(0., 1.);
                if e.active_play_target == crate::play::Target::Serial && e.job.is_some() {
                    ui.disabled(e.serial_ui.command_pending, || {
                        if icon(ui, "R", "reset-psx", "Reset PSX (reboot console)", false) {
                            e.action("serial-reset");
                        }
                    });
                } else {
                    ui.disabled(!e.paused, || {
                        if icon(ui, "\u{ead6}", "step", "Advance one PSX frame", false)
                            && let Some(b) = e.job.as_ref().and_then(|j| j.bridge.as_ref())
                        {
                            b.step.store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                    });
                }
            } else if e.play_profile.runtime == crate::play::Runtime::PlayStation
                && e.play_profile.target == crate::play::Target::Serial
            {
                ui.same_line_with_spacing(0., 3.);
                ui.disabled(
                    e.job.is_some() || e.critical_busy() || e.assets.busy || e.bake_job.is_some(),
                    || {
                        if icon(
                            ui,
                            "R",
                            "reset-psx",
                            "Reset PSX (reconnect to the selected adapter)",
                            false,
                        ) {
                            e.action("serial-reset");
                        }
                    },
                );
            }
            toolbar_actions(ui, e, size[0], toolbar_height);
        });
    drop(_padding);
    let padding = ui.push_style_var(imgui::StyleVar::WindowPadding([0., 0.]));
    ui.window("Workspace")
        .position([0., workspace_top], Condition::Always)
        .size([size[0], workspace_height], Condition::Always)
        .flags(fixed | W::NO_BRING_TO_FRONT_ON_FOCUS)
        .build(|| unsafe {
            let id = imgui::sys::igGetID_Str(c"EpokDock".as_ptr());
            if reset {
                imgui::sys::igDockBuilderRemoveNode(id);
                imgui::sys::igDockBuilderAddNode(id, imgui::sys::ImGuiDockNodeFlags_DockSpace);
                imgui::sys::igDockBuilderSetNodeSize(
                    id,
                    imgui::sys::ImVec2 {
                        x: size[0],
                        y: workspace_height,
                    },
                );
                let (mut main, mut inspector, mut bottom, mut hierarchy, mut console) =
                    (id, 0, 0, 0, 0);
                imgui::sys::igDockBuilderSplitNode(
                    main,
                    imgui::sys::ImGuiDir_Right,
                    (360. / size[0]).clamp(0.24, 0.32),
                    &mut inspector,
                    &mut main,
                );
                imgui::sys::igDockBuilderSplitNode(
                    main,
                    imgui::sys::ImGuiDir_Down,
                    (330. / workspace_height).clamp(0.28, 0.45),
                    &mut bottom,
                    &mut main,
                );
                imgui::sys::igDockBuilderSplitNode(
                    main,
                    imgui::sys::ImGuiDir_Left,
                    (240. / (size[0] - 360.)).clamp(0.22, 0.29),
                    &mut hierarchy,
                    &mut main,
                );
                imgui::sys::igDockBuilderSplitNode(
                    bottom,
                    imgui::sys::ImGuiDir_Right,
                    0.5,
                    &mut console,
                    &mut bottom,
                );
                for (name, node) in [
                    (c"\u{eb86} Hierarchy###Hierarchy", hierarchy),
                    (c"\u{ea74} Inspector###Inspector", inspector),
                    (c"\u{eb29} Scene###Scene", main),
                    (c"\u{ec17} Game###Game", main),
                    (c"Code###CodeEditor", main),
                    (c"\u{eb30} Project###Project", bottom),
                    (c"\u{eb9b} Console###Console", console),
                ] {
                    imgui::sys::igDockBuilderDockWindow(name.as_ptr(), node);
                }
                imgui::sys::igDockBuilderFinish(id);
                *initial = false;
                e.reset_layout = false;
            }
            imgui::sys::igDockSpace(id, imgui::sys::ImVec2 { x: 0., y: 0. }, 0, std::ptr::null());
        });
    drop(padding);
    // Play can start from the toolbar in this frame. Do not dispatch editing panels afterwards.
    if !background && e.critical_busy() {
        return;
    }
    // Geometry editing replaces the Hierarchy until the mode ends, once its
    // panel has taken the Hierarchy's dock node (see mesh_editor::window).
    if !e.mesh_editor.open || !e.mesh_editor.docked {
        hierarchy(ui, e);
    }
    map_settings(ui, e);
    inspector(ui, e);
    project(ui, e, asset_font);
    crate::console::draw(ui, e);
    e.scene_look = false;
    scene_view(ui, e, scene, hud_texture, image_size);
    game_view(ui, e, game, game_overlay);
    if std::mem::take(&mut e.focus_scene) || reset {
        unsafe {
            if reset {
                imgui::sys::igSetWindowFocus_Str(c"\u{eb30} Project###Project".as_ptr());
            }
            imgui::sys::igSetWindowFocus_Str(c"\u{eb29} Scene###Scene".as_ptr());
        }
    }
    if e.focus_console {
        unsafe {
            imgui::sys::igSetWindowFocus_Str(c"\u{eb9b} Console###Console".as_ptr());
        }
        e.focus_console = false;
    }
    if e.focus_game {
        unsafe {
            imgui::sys::igSetWindowFocus_Str(c"\u{ec17} Game###Game".as_ptr());
        }
        e.focus_game = false;
    }
    // Select Project once per opened project, including layouts saved on Console.
    // Explicit Console/Game requests on later frames continue to work normally.
    if std::mem::take(&mut e.focus_project) || reset {
        unsafe {
            imgui::sys::igSetWindowFocus_Str(c"\u{eb30} Project###Project".as_ptr());
        }
    }
    // Explicit source requests take precedence over the initial Scene/Project
    // selection, including when a project starts with --open-code.
    crate::script_editor::draw(ui, e);
    ui.window("Status")
        .position([0., size[1] - status_height], Condition::Always)
        .size([size[0], status_height], Condition::Always)
        .flags(fixed)
        .build(|| {
            let text = if let Some(error) = &e.last_error {
                error.clone()
            } else if e.job_stale {
                "Sources changed. Stopping the previous build / Play.".into()
            } else if e.paused {
                "Paused".into()
            } else if e.playing {
                if e.active_play_runtime == crate::play::Runtime::NativePc {
                    "Playing on Native PC".into()
                } else if e.active_play_target == crate::play::Target::Serial {
                    "Playing on PSX / serial".into()
                } else {
                    "Playing on PCSX-Redux".into()
                }
            } else if e.job.is_some() {
                "Compiling C++ scripts...".into()
            } else if e.pending_build {
                "Source changes pending".into()
            } else {
                format!("{}{}", e.scene.name, if e.dirty { " *" } else { "" })
            };
            let build_sizes = e
                .memory
                .summary
                .as_ref()
                .filter(|_| {
                    e.memory.status_current
                        && !e.memory.stale
                        && e.memory.profile == e.play_profile
                        && e.memory.debug == e.blueprint_debug_enabled
                        && !e.pending_build
                        && (e.job.is_none() || e.playing)
                })
                .map(|summary| summary.status());
            let right = build_sizes.as_deref().unwrap_or("PSX  |  C++20  |  PsyQo");
            let width = (ui.calc_text_size(right)[0] + 12.).min(size[0] * 0.7);
            clipped(
                ui,
                &format!("\u{ea71}  {text}"),
                (size[0] - width - 28.).max(1.),
            );
            ui.same_line_with_pos(size[0] - width - 10.);
            clipped(ui, right, width);
            if ui.is_item_hovered() {
                ui.tooltip_text(right);
            }
        });
    crate::asset_ui::windows(ui, e);
    crate::play_ui::warning(ui, e);
    e.artifact_dependencies.draw(ui, &e.root);
    crate::mesh_editor::window(ui, e);
    crate::terrain_editor::window(ui, e);
    crate::settings_ui::windows(ui, e);
    if !background && e.critical_busy() {
        return;
    }
    crate::serial_ui::window(ui, e);
    if !background && e.critical_busy() {
        return;
    }
    crate::pocketstation_ui::service_link(e);
    crate::pocketstation_ui::window(ui, e);
    crate::export_ui::window(ui, e);
    crate::ps_exe_export_ui::window(ui, e);
    script_creation_dialog(ui, e);
    lua_creation_dialog(ui, e);
    crate::blueprint_workflow::draw(ui, e);
    crate::actor_workflow::draw(ui, e);
    e.view_dirty |= e.timeline_editor.scene_preview.scene.is_some();
    e.timeline_editor
        .draw(ui, &e.root, &e.class_registry, &e.scene, &e.assets.index);
    e.view_dirty |= e.timeline_editor.scene_preview.scene.is_some();
    if !background {
        crate::global_search::draw(ui, e);
    }
    if e.close_requested {
        ui.open_popup("Unsaved scene");
        e.close_requested = false;
    }
    ui.modal_popup_config("Unsaved scene")
        .always_auto_resize(true)
        .build(|| {
            ui.text("Save changes before closing?");
            if ui.button("Save and close") && e.save_all() {
                e.should_close = true;
                ui.close_current_popup();
            }
            ui.same_line();
            if ui.button("Discard") {
                e.script_editor.discard();
                e.blueprint_editor.discard();
                e.timeline_editor.discard();
                e.should_close = true;
                ui.close_current_popup();
            }
            ui.same_line();
            if ui.button("Cancel") {
                ui.close_current_popup();
            }
        });
}

fn about_dialog(ui: &imgui::Ui, editor: &mut Editor) {
    if std::mem::take(&mut editor.about_requested) {
        ui.open_popup("About Epok");
    }
    ui.modal_popup_config("About Epok")
        .always_auto_resize(true)
        .build(|| {
            ui.text("Epok Engine");
            ui.separator();
            ui.text(format!("Version {}", env!("CARGO_PKG_VERSION")));
            ui.text_disabled("Visual editor for original PlayStation games");
            ui.text_disabled("Built with Rust, Dear ImGui and PsyQo.");
            ui.dummy([0., 6.]);
            if ui.button("Close") {
                ui.close_current_popup();
            }
        });
}

fn request_exit(e: &mut Editor) {
    if e.critical_busy() {
        e.log("Wait for the current operation before exiting.");
    } else if e.has_unsaved_changes() {
        e.close_requested = true;
    } else {
        e.should_close = true;
    }
}

#[cfg(test)]
mod menu_tests {
    use super::*;

    #[test]
    fn exit_closes_clean_projects_and_confirms_dirty_projects() {
        let mut clean = Editor::new(crate::workspace::tests::temp("clean-menu-exit"));
        clean.dirty = false;
        clean.blueprint_editor.discard();
        clean.timeline_editor.discard();
        request_exit(&mut clean);
        assert!(clean.should_close);
        assert!(!clean.close_requested);

        let mut dirty = Editor::new(crate::workspace::tests::temp("dirty-menu-exit"));
        dirty.blueprint_editor.discard();
        dirty.timeline_editor.discard();
        dirty.dirty = true;
        request_exit(&mut dirty);
        assert!(!dirty.should_close);
        assert!(dirty.close_requested);
    }
}

fn parent_menu(
    ui: &imgui::Ui,
    e: &Editor,
    index: usize,
    keep_world: bool,
) -> Option<Option<usize>> {
    let mut requested = None;
    if ui
        .menu_item_config("None (Scene root)")
        .selected(e.scene.actors[index].parent.is_none())
        .build()
    {
        requested = Some(None);
    }
    for (p, entity) in e.scene.actors.iter().enumerate() {
        if !e.scene.is_descendant(p, index) {
            let _id = ui.push_id_usize(p);
            if ui
                .menu_item_config(&entity.name)
                .selected(e.scene.actors[index].parent == Some(p))
                .build()
            {
                requested = Some(Some(p));
            }
        }
    }
    if keep_world {
        ui.separator();
        ui.text_disabled("Preserves world transform");
    }
    requested
}
/// One placeable actor class offered by the Hierarchy's Actor submenu.
struct ActorClass {
    domain: crate::reflection_schema::Domain,
    class: String,
    label: String,
}
/// Placeable actor classes, grouped later by domain. Empty when the project's
/// reflection data does not resolve into a model.
fn placeable_actor_classes(e: &Editor) -> Vec<ActorClass> {
    let Some(model) = e.object_model() else {
        return Vec::new();
    };
    let mut classes = model
        .placeable()
        .map(|c| ActorClass {
            domain: c.domain,
            class: c.cpp_name.clone(),
            label: c
                .cpp_name
                .rsplit("::")
                .next()
                .unwrap_or(&c.cpp_name)
                .to_owned(),
        })
        .collect::<Vec<_>>();
    classes.sort_by(|a, b| a.label.cmp(&b.label));
    classes
}
/// The domain of a legacy entity. UI and 3D authoring data claim their
/// respective spatial domain; a bare Empty with only shared components such as
/// scripts or audio is domain-neutral and remains available in every view.
#[cfg(test)]
fn entity_domain(entity: &crate::scene::Actor) -> crate::reflection_schema::Domain {
    use crate::reflection_schema::Domain;
    if entity.canvas.is_some() || entity.rect.is_some() {
        Domain::UI
    } else if entity.kind != "Empty"
        || entity.sprite.is_some()
        || entity.light.is_some()
        || entity.collider.is_some()
        || entity.editable_mesh.is_some()
        || entity.skeletal_mesh.is_some()
        || entity.particle_emitter.is_some()
        || entity.particle_effect.is_some()
        || entity.blob_shadow.is_some()
    {
        Domain::World3D
    } else {
        Domain::None
    }
}
/// Domain-neutral objects are logic/resources shared by every authoring view.
fn domain_visible(
    domain: crate::reflection_schema::Domain,
    mode: crate::reflection_schema::Domain,
) -> bool {
    domain == crate::reflection_schema::Domain::None || domain == mode
}
#[cfg(test)]
mod hierarchy_domain_tests {
    use super::*;
    use crate::reflection_schema::Domain;

    #[test]
    fn procedural_ui_controllers_and_resources_remain_visible_in_every_view() {
        let mut entity = crate::scene::Actor::cube("Menu Director".into());
        entity.kind = "Empty".into();
        entity.set_class_defaults(&(Default::default()));
        entity.audio = Some(Default::default());
        entity.material.texture = Some(uuid::Uuid::new_v4());

        let domain = entity_domain(&entity);
        assert_eq!(domain, Domain::None);
        for mode in crate::scene_view_mode::SceneViewMode::ALL {
            assert!(domain_visible(domain, mode.domain()), "{}", mode.label());
        }
    }

    #[test]
    fn spatial_legacy_entities_still_follow_their_authoring_view() {
        let mesh = crate::scene::Actor::cube("Mesh".into());
        assert_eq!(entity_domain(&mesh), Domain::World3D);
        assert!(domain_visible(Domain::World3D, Domain::World3D));
        assert!(!domain_visible(Domain::World3D, Domain::UI));

        let mut canvas = crate::scene::Actor::cube("Canvas".into());
        canvas.kind = "Empty".into();
        canvas.canvas = Some(Default::default());
        assert_eq!(entity_domain(&canvas), Domain::UI);
        assert!(domain_visible(Domain::UI, Domain::UI));
        assert!(!domain_visible(Domain::UI, Domain::World3D));
    }

    /// UI actors belong to the Canvas view, and every command the creation
    /// menu's UI submenu can emit reaches a recipe rather than being ignored.
    #[test]
    fn every_ui_widget_command_creates_its_widget() {
        assert!(domain_visible(Domain::UI, Domain::UI));
        assert!(!domain_visible(Domain::UI, Domain::World3D));
        let mut e = Editor::new(std::env::temp_dir().join("epok-ui-widgets"));
        for (label, command) in UI_WIDGETS {
            let before = e.scene.actors.len();
            e.action(command);
            assert!(
                e.scene.actors.len() > before,
                "{command} created nothing for {label}"
            );
            let actor = &e.scene.actors[e.selected.unwrap()];
            assert!(
                actor.canvas.is_some() || actor.rect.is_some(),
                "{command} produced no UI actor"
            );
        }
        let label = e
            .scene
            .actors
            .iter()
            .find(|a| a.name == "Label")
            .expect("ui-label creates a Label");
        assert!(label.text.is_some() && !label.text.as_ref().unwrap().wrap);
    }
}
/// The domain of a document actor. `None` means the class did not resolve; the
/// caller shows it in the 3D view with a "class unresolved" tooltip rather than
/// hiding it, so an actor is never invisible in every mode.
fn actor_domain(
    actor: &crate::actor_document::ActorInstance,
    model: Option<&crate::object_model::Model>,
) -> Option<crate::reflection_schema::Domain> {
    model.and_then(|m| actor.class.resolve(m)).map(|c| c.domain)
}
/// The UI widget recipes offered by the creation menu. Each command reaches
/// `Editor::create_hud` through the `ui-` prefix that `Editor::action` strips,
/// so the menu and the recipe table have a single spelling between them.
const UI_WIDGETS: [(&str, &str); 14] = [
    ("Canvas", "ui-canvas"),
    ("Panel", "ui-panel"),
    ("Image", "ui-image"),
    ("Label", "ui-label"),
    ("Text Area", "ui-textarea"),
    ("Progress Bar", "ui-progress"),
    ("Button", "ui-button"),
    ("Check Box", "ui-checkbox"),
    ("Slider", "ui-slider"),
    ("Horizontal Box", "ui-hbox"),
    ("Vertical Box", "ui-vbox"),
    ("Grid", "ui-grid"),
    ("Margin", "ui-margin"),
    ("Center", "ui-center"),
];
/// The containers start here; the menu rules a line above them.
const UI_CONTAINERS: usize = 9;
/// The creation menu: ready-made actors first, grouped like the components
/// they carry, then the class picker for everything else. Every group is
/// offered in every view; a recipe switches the Scene window to the view that
/// shows what it created.
fn creation_menu(
    ui: &imgui::Ui,
    child: bool,
    actors: &[ActorClass],
    actor: &mut Option<String>,
) -> Option<&'static str> {
    use crate::reflection_schema::Domain;
    use crate::world3d_presets::Preset;
    let mut action = None;
    let preset_item = |preset: Preset, action: &mut Option<&'static str>| {
        if ui.menu_item(preset.label()) {
            *action = Some(preset.command());
        }
        #[cfg(test)]
        record_script_control(ui, preset.command());
        if ui.is_item_hovered() {
            ui.tooltip_text(preset.description());
        }
    };
    let presets_menu = |name: &str, action: &mut Option<&'static str>| {
        let menu = ui.begin_menu(name);
        #[cfg(test)]
        record_script_control(ui, &format!("Create {name} menu"));
        if let Some(_menu) = menu {
            for preset in Preset::ALL
                .into_iter()
                .filter(|p| p.category() == Some(name))
            {
                preset_item(preset, action);
            }
        }
    };
    preset_item(Preset::Empty, &mut action);
    presets_menu("3D Object", &mut action);
    let objects_2d = ui.begin_menu("2D Object");
    #[cfg(test)]
    record_script_control(ui, "Create 2D Object menu");
    if let Some(_menu) = objects_2d {
        let mut category = "";
        for preset in crate::world2d::Preset::ALL {
            if preset.category() != category {
                if !category.is_empty() {
                    ui.separator();
                }
                category = preset.category();
                ui.text_disabled(category);
            }
            if ui.menu_item(format!(
                "{}  {}",
                crate::world2d_editor::preset_icon(preset),
                preset.label()
            )) {
                action = Some(crate::world2d_editor::create_command(preset));
            }
            if ui.is_item_hovered() {
                ui.tooltip_text(preset.description());
            }
        }
    }
    for name in ["Light", "Audio", "Effects", "Physics"] {
        presets_menu(name, &mut action);
    }
    let widgets = ui.begin_menu("UI");
    #[cfg(test)]
    record_script_control(ui, "Create UI menu");
    if let Some(_menu) = widgets {
        for (index, (label, command)) in UI_WIDGETS.into_iter().enumerate() {
            if index == UI_CONTAINERS {
                ui.separator();
            }
            if ui.menu_item(label) {
                action = Some(command);
            }
            #[cfg(test)]
            record_script_control(ui, command);
        }
    }
    preset_item(Preset::Camera, &mut action);
    ui.separator();
    let instantiate = if child {
        "instantiate-child-actor"
    } else {
        "instantiate-actor"
    };
    if ui.menu_item(if child {
        "Instantiate Child Actor..."
    } else {
        "Instantiate Actor..."
    }) {
        action = Some(instantiate);
    }
    #[cfg(test)]
    record_script_control(ui, instantiate);
    let actor_menu = ui.begin_menu("Actor");
    #[cfg(test)]
    record_script_control(ui, "Create Actor menu");
    if let Some(_menu) = actor_menu {
        if actors.is_empty() {
            ui.text_disabled("No placeable classes");
            muted(ui, "Reflection data for this project did not resolve.");
        } else {
            for (group, domain) in [
                ("3D", Domain::World3D),
                ("2D", Domain::World2D),
                ("UI", Domain::UI),
                ("Logic", Domain::None),
            ] {
                if !actors.iter().any(|c| c.domain == domain) {
                    continue;
                }
                let group_menu = ui.begin_menu(group);
                #[cfg(test)]
                record_script_control(ui, &format!("Create group {group}"));
                if let Some(_group) = group_menu {
                    for class in actors.iter().filter(|c| c.domain == domain) {
                        if ui.menu_item(&class.label) {
                            *actor = Some(class.class.clone());
                        }
                        #[cfg(test)]
                        record_script_control(ui, &format!("Create {}", class.class));
                    }
                }
            }
        }
    }
    action
}
#[derive(Default)]
struct HierarchyResult {
    reparent: Option<(usize, Option<usize>, bool)>,
    action: Option<(usize, &'static str)>,
    /// A creation command issued from the map root, which has no index.
    root_action: Option<&'static str>,
    actor_class: Option<String>,
    open_map_settings: bool,
}
/// Domain-filtered document actors, drawn under the legacy actors.
struct ActorContext<'a> {
    children: Vec<Vec<usize>>,
    visible: Vec<bool>,
    in_domain: Vec<bool>,
    passthrough: Vec<bool>,
    resolved: Vec<bool>,
    roots: Vec<usize>,
    /// Ancestors opened this frame to bring a newly selected actor into view.
    reveal: Vec<bool>,
    /// The selected actor whose row is scrolled into view this frame.
    target: Option<usize>,
    /// The placeable classes the actor menu's creation items offer.
    classes: &'a [ActorClass],
}
fn actor_context<'a>(e: &Editor, classes: &'a [ActorClass]) -> ActorContext<'a> {
    let actors = &e.scene.actors;
    let model = e.object_model();
    let mode = e.scene_view_mode.domain();
    let index_of: std::collections::HashMap<uuid::Uuid, usize> =
        actors.iter().enumerate().map(|(i, a)| (a.id, i)).collect();
    let mut cx = ActorContext {
        children: vec![Vec::new(); actors.len()],
        visible: vec![false; actors.len()],
        in_domain: vec![false; actors.len()],
        passthrough: vec![false; actors.len()],
        resolved: vec![false; actors.len()],
        roots: Vec::new(),
        reveal: vec![false; actors.len()],
        target: None,
        classes,
    };
    let mut parent = vec![None; actors.len()];
    for (i, actor) in actors.iter().enumerate() {
        match actor
            .logical_parent
            .and_then(|id| index_of.get(&id))
            .copied()
            .filter(|p| *p != i)
        {
            Some(p) => {
                cx.children[p].push(i);
                parent[i] = Some(p);
            }
            None => cx.roots.push(i),
        }
        let domain = actor_domain(actor, model.as_deref());
        cx.resolved[i] = domain.is_some();
        cx.in_domain[i] = domain_visible(
            domain.unwrap_or(crate::reflection_schema::Domain::World3D),
            mode,
        );
    }
    let query = e.search.to_lowercase();
    for (i, actor) in actors.iter().enumerate() {
        if actor.name.to_lowercase().contains(&query) {
            let mut current = Some(i);
            while let Some(p) = current {
                cx.visible[p] = true;
                current = parent[p];
            }
        }
    }
    // A selection made elsewhere (Scene, search, MCP) opens its branch so the
    // highlighted row can be shown, even under a collapsed parent.
    if e.reveal_selected {
        cx.target = e
            .selected_actor
            .and_then(|id| index_of.get(&id).copied())
            .or(e.selected)
            .filter(|i| *i < actors.len());
        let mut current = cx.target.and_then(|i| parent[i]);
        for _ in 0..actors.len() {
            let Some(p) = current else { break };
            cx.reveal[p] = true;
            current = parent[p];
        }
    }
    // A logical parent outside the current domain still holds the branch's place.
    for i in 0..actors.len() {
        if cx.in_domain[i] {
            let mut current = parent[i];
            while let Some(p) = current {
                cx.passthrough[p] = true;
                current = parent[p];
            }
        }
    }
    cx
}
/// Actor commands collected while the tree is drawn and applied once, after the
/// walk, so the document is never mutated under an open tree node.
#[derive(Default)]
struct ActorResult {
    /// `(child, new parent)`; `None` parent is the map root.
    reparent: Option<(uuid::Uuid, Option<uuid::Uuid>)>,
    /// The clicked actor of Duplicate, Delete and Move to Map Root, which act
    /// on the whole selection when the clicked actor is part of it.
    duplicate: Option<uuid::Uuid>,
    delete: Option<uuid::Uuid>,
    to_root: Option<uuid::Uuid>,
    select_children: Option<uuid::Uuid>,
    /// `(clicked actor, Ctrl held)` of a Shift+click, applied once `rows` is complete.
    select_range: Option<(uuid::Uuid, bool)>,
    /// The selectable actor rows drawn this frame, top to bottom.
    rows: Vec<uuid::Uuid>,
    rename: Option<uuid::Uuid>,
    rename_input_drawn: bool,
    /// `(parent, creation command)` picked in an actor's menu.
    create: Option<(uuid::Uuid, &'static str)>,
    /// `(parent, actor class)` picked in an actor's menu.
    create_class: Option<(uuid::Uuid, String)>,
}
fn actor_node(
    ui: &imgui::Ui,
    e: &mut Editor,
    index: usize,
    cx: &ActorContext,
    out: &mut ActorResult,
) {
    if !cx.visible[index] || (!cx.in_domain[index] && !cx.passthrough[index]) {
        return;
    }
    let actor = &e.scene.actors[index];
    let id = actor.id;
    let glyph = if e.scene.dungeons.iter().any(|g| g.root == id) {
        crate::dungeon_editor::ICON
    } else {
        crate::world2d_editor::hierarchy_icon(actor).unwrap_or(ACTOR)
    };
    let label = format!("{glyph} {}###actor{}", actor.name, id);
    let mut flags = imgui::TreeNodeFlags::SPAN_AVAIL_WIDTH
        | imgui::TreeNodeFlags::OPEN_ON_ARROW
        | imgui::TreeNodeFlags::DEFAULT_OPEN;
    if cx.children[index].is_empty() {
        flags |= imgui::TreeNodeFlags::LEAF;
    }
    if !cx.in_domain[index] {
        let _muted = ui.push_style_color(C::Text, gray(120));
        let mut config = ui
            .tree_node_config(label)
            .flags(flags & !imgui::TreeNodeFlags::LEAF);
        if cx.reveal[index] {
            config = config.opened(true, Condition::Always);
        }
        let node = config.push();
        drop(_muted);
        if let Some(_node) = node {
            for child in &cx.children[index] {
                actor_node(ui, e, *child, cx, out);
            }
        }
        return;
    }
    if e.is_actor_selected(id) {
        flags |= imgui::TreeNodeFlags::SELECTED;
    }
    let mut config = ui.tree_node_config(label).flags(flags);
    if cx.reveal[index] {
        config = config.opened(true, Condition::Always);
    }
    let node = config.push();
    if cx.target == Some(index) && !ui.is_item_visible() {
        ui.set_scroll_here_y_with_ratio(0.5);
    }
    out.rows.push(id);
    #[cfg(test)]
    record_script_control(ui, &format!("Hierarchy actor {id}"));
    #[cfg(test)]
    if flags.contains(imgui::TreeNodeFlags::SELECTED) {
        record_script_control(ui, &format!("Hierarchy highlighted {id}"));
    }
    // A 2D node that will not work as authored carries a warning sign at the row's end.
    let warnings = crate::world2d_warnings::of(&e.scene, index);
    let row = [ui.item_rect_min(), ui.item_rect_max()];
    let sign = [row[1][0] - 20., row[0][1]];
    if !warnings.is_empty() {
        ui.get_window_draw_list().add_text(
            [sign[0], sign[1] + 1.],
            crate::world2d_warnings::COLOR,
            crate::world2d_warnings::ICON_WARNING,
        );
        #[cfg(test)]
        SCRIPT_BUTTONS.with(|buttons| {
            buttons.borrow_mut().insert(
                format!("Hierarchy warning {}", e.scene.actors[index].id),
                [sign[0] + 6., sign[1] + 8.],
            )
        });
    }
    if ui.is_item_hovered() && !warnings.is_empty() && ui.is_mouse_hovering_rect(sign, row[1]) {
        ui.tooltip(|| {
            for warning in &warnings {
                ui.text(format!(
                    "{} {}",
                    crate::world2d_warnings::ICON_WARNING,
                    warning.text
                ));
            }
        });
    } else if ui.is_item_hovered() {
        if cx.resolved[index] {
            ui.tooltip_text(&e.scene.actors[index].class.name);
        } else {
            ui.tooltip_text(format!(
                "{} — class unresolved ({})",
                e.scene.actors[index].name, e.scene.actors[index].class.name
            ));
        }
    }
    if ui.is_item_clicked() && !ui.is_item_toggled_open() {
        // Shift selects a range of rows, Ctrl toggles one; a plain click
        // selects this actor alone.
        if ui.io().key_shift {
            out.select_range = Some((id, ui.io().key_ctrl));
        } else if ui.io().key_ctrl {
            e.toggle_actor_selection(id);
        } else {
            e.select_actor(Some(id));
            if ui.is_mouse_double_clicked(imgui::MouseButton::Left) {
                e.action("frame-selected");
            }
        }
    }
    if !e.playing {
        if let Some(_source) = ui
            .drag_drop_source_config("EPOK_ACTOR")
            .begin_payload(index)
        {
            ui.text(&e.scene.actors[index].name);
            ui.text_disabled("Drop on an actor to parent; drop on the map to unparent");
        }
        if let Some(target) = ui.drag_drop_target()
            && let Some(Ok(payload)) =
                target.accept_payload::<usize, _>("EPOK_ACTOR", imgui::DragDropFlags::empty())
            && payload.delivery
            && let Some(child) = e.scene.actors.get(payload.data).map(|a| a.id)
        {
            out.reparent = Some((child, Some(id)));
        }
    }
    // Edit commands with their shortcuts, then structure, then creation, whose
    // results become this actor's children. Nothing here is explanatory text: a
    // command that does not apply stays in place, disabled, with a tooltip.
    if let Some(_popup) = ui.begin_popup_context_item() {
        // Right-clicking inside the selection keeps it, so the commands below
        // reach every selected actor; elsewhere it selects this actor alone.
        if e.is_actor_selected(id) {
            e.selected_asset = None;
        } else {
            e.select_actor(Some(id));
        }
        let leaf = cx.children[index].is_empty();
        ui.disabled(e.playing, || {
            if ui.menu_item_config("Rename").shortcut("F2").build() {
                out.rename = Some(id);
            }
            #[cfg(test)]
            record_script_control(ui, "Hierarchy Rename");
            if ui.menu_item_config("Duplicate").shortcut("Ctrl+D").build() {
                out.duplicate = Some(id);
            }
            #[cfg(test)]
            record_script_control(ui, "Hierarchy Duplicate");
            if ui.menu_item_config("Delete").shortcut("Del").build() {
                out.delete = Some(id);
            }
            #[cfg(test)]
            record_script_control(ui, "Hierarchy Delete");
            if ui
                .menu_item_config("Select Children")
                .enabled(!leaf)
                .build()
            {
                out.select_children = Some(id);
            }
            #[cfg(test)]
            record_script_control(ui, "Hierarchy Select Children");
            if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
                ui.tooltip_text(if leaf {
                    "This actor has no children to select."
                } else {
                    "Select this actor and every actor under it."
                });
            }
            ui.separator();
            if ui.menu_item("Move to Map Root") {
                out.to_root = Some(id);
            }
            #[cfg(test)]
            record_script_control(ui, "Hierarchy Move to Map Root");
            ui.separator();
            if ui.menu_item("Convert to Actor Blueprint...") {
                crate::actor_workflow::begin_convert(e, id);
            }
            if ui
                .menu_item_config(format!(
                    "{} Save as Dungeon Room...",
                    crate::dungeon_room_editor::ICON
                ))
                .enabled(!leaf)
                .build()
            {
                crate::dungeon_room_editor::save_selection(e, id);
            }
            #[cfg(test)]
            record_script_control(ui, "Hierarchy Save as Dungeon Room");
            if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
                ui.tooltip_text(if leaf {
                    "A room is made from an actor's children; this actor has none."
                } else {
                    "Make this actor's children a room the Dungeon Generator can place, from this actor's origin towards +X and +Z."
                });
            }
            ui.separator();
            let mut class = None;
            if let Some(command) = creation_menu(ui, true, cx.classes, &mut class) {
                out.create = Some((id, command));
            }
            if let Some(class) = class {
                out.create_class = Some((id, class));
            }
        });
    }
    if e.actor_rename
        .as_ref()
        .is_some_and(|(other, _)| *other == id)
    {
        out.rename_input_drawn = true;
        ui.set_next_item_width(-1.);
        let focus_requested = e.actor_rename_focus;
        if focus_requested {
            ui.set_keyboard_focus_here();
            e.actor_rename_focus = false;
        }
        let submit = ui
            .input_text(
                format!("##actor-rename{id}"),
                &mut e.actor_rename.as_mut().unwrap().1,
            )
            .auto_select_all(true)
            .enter_returns_true(true)
            .build();
        #[cfg(test)]
        record_script_control(ui, "Hierarchy rename input");
        if let Some(commit) = hierarchy_rename_finished(ui, submit, focus_requested) {
            e.finish_actor_rename(commit);
        }
    }
    if let Some(_node) = node {
        for child in &cx.children[index] {
            actor_node(ui, e, *child, cx, out);
        }
    }
}
/// A navigation control can clear text focus after this field was drawn, so a
/// one-frame deactivation event alone cannot reliably close the edit session.
fn hierarchy_rename_finished(ui: &imgui::Ui, submit: bool, focus_requested: bool) -> Option<bool> {
    let cancel = ui.is_key_pressed(imgui::Key::Escape);
    let outside_click = [
        imgui::MouseButton::Left,
        imgui::MouseButton::Right,
        imgui::MouseButton::Middle,
    ]
    .into_iter()
    .any(|button| ui.is_mouse_clicked(button))
        && !ui.is_item_hovered();
    let blur =
        !focus_requested && (ui.is_item_deactivated() || !ui.is_window_focused() || outside_click);
    (submit || cancel || blur).then_some(!cancel)
}
pub(crate) fn hierarchy(ui: &imgui::Ui, e: &mut Editor) {
    let actors = placeable_actor_classes(e);
    ui.window("\u{eb86} Hierarchy###Hierarchy").build(|| {
        let dock = unsafe { imgui::sys::igGetWindowDockID() };
        if dock != 0 {
            e.hierarchy_dock = dock;
        }
        let mut out = HierarchyResult::default();
        let mut actor_out = ActorResult::default();
        if ui.is_window_focused_with_flags(imgui::WindowFocusedFlags::ROOT_AND_CHILD_WINDOWS)
            && !text_input_active(ui)
            && !e.playing
            && !e.game_capture
            && ui.is_key_pressed(imgui::Key::F2)
        {
            e.action("rename");
        }
        if ui.button("\u{ea60} \u{eab4}") {
            ui.open_popup("create-object");
        }
        ui.popup("create-object", || {
            ui.disabled(e.playing, || {
                let mut actor_class = None;
                if let Some(command) = creation_menu(ui, false, &actors, &mut actor_class) {
                    e.action(command);
                }
                if let Some(class) = actor_class {
                    e.create_actor(&class);
                }
            });
        });
        ui.same_line();
        ui.set_next_item_width(-1.);
        ui.input_text("##hierarchy-search", &mut e.search)
            .hint(format!("{SEARCH} All"))
            .build();
        #[cfg(test)]
        record_script_control(ui, "Hierarchy search");
        ui.separator();
        // The tree owns scrolling; the creation controls and search field stay
        // in the parent window so filtering remains available at every depth.
        ui.child_window("Hierarchy tree").size([0., 0.]).build(|| {
            let mut scene_config = ui
                .tree_node_config(format!(
                    "{CUBE} {}{}###scene-root",
                    e.scene.name,
                    if e.dirty { " *" } else { "" }
                ))
                .flags(imgui::TreeNodeFlags::DEFAULT_OPEN | imgui::TreeNodeFlags::SPAN_AVAIL_WIDTH);
            if e.reveal_selected || !e.search.is_empty() {
                scene_config = scene_config.opened(true, Condition::Always);
            }
            let scene_node = scene_config.push();
            // The map root is the document itself, not an instance: it is neither
            // selectable nor a reparent target. Clicking it opens Map Settings.
            if ui.is_item_hovered() {
                ui.tooltip_text("Map root — click to open Map Settings");
            }
            if ui.is_item_clicked() && !ui.is_item_toggled_open() {
                out.open_map_settings = true;
            }
            if let Some(_popup) = ui.begin_popup_context_item() {
                ui.disabled(e.playing, || {
                    let mut actor_class = None;
                    if let Some(command) = creation_menu(ui, false, &actors, &mut actor_class) {
                        out.root_action = Some(command);
                    }
                    if actor_class.is_some() {
                        out.actor_class = actor_class;
                    }
                    ui.separator();
                    if ui.menu_item("Map Settings...") {
                        out.open_map_settings = true;
                    }
                });
            }
            if let Some(_scene) = scene_node {
                let actor_cx = actor_context(e, &actors);
                if !actor_cx.roots.is_empty() {
                    for root in actor_cx.roots.clone() {
                        actor_node(ui, e, root, &actor_cx, &mut actor_out);
                    }
                }
            }
            ui.invisible_button(
                "hierarchy-root-drop",
                [
                    ui.content_region_avail()[0].max(1.),
                    ui.content_region_avail()[1].max(24.),
                ],
            );
            if !e.playing
                && let Some(target) = ui.drag_drop_target()
            {
                if let Some(Ok(payload)) =
                    target.accept_payload::<usize, _>("EPOK_ENTITY", imgui::DragDropFlags::empty())
                    && payload.delivery
                {
                    out.reparent = Some((payload.data, None, true));
                } else if let Some(Ok(payload)) =
                    target.accept_payload::<usize, _>("EPOK_ACTOR", imgui::DragDropFlags::empty())
                    && payload.delivery
                    && let Some(child) = e.scene.actors.get(payload.data).map(|a| a.id)
                {
                    actor_out.reparent = Some((child, None));
                }
            }
            if let Some(_popup) = ui.begin_popup_context_item() {
                ui.disabled(e.playing, || {
                    let mut actor_class = None;
                    if let Some(command) = creation_menu(ui, false, &actors, &mut actor_class) {
                        out.root_action = Some(command);
                    }
                    if actor_class.is_some() {
                        out.actor_class = actor_class;
                    }
                });
            }
        });
        e.reveal_selected = false;
        if out.open_map_settings {
            e.map_settings = true;
        }
        if let Some(class) = out.actor_class {
            e.create_actor(&class);
        }
        if let Some((index, parent, keep)) = out.reparent {
            e.reparent(index, parent, keep);
        }
        if let Some(command) = out.root_action {
            e.action(command);
        }
        if let Some((index, command)) = out.action {
            e.selected = Some(index);
            e.selected_actor = None;
            e.action(command);
        }
        if let Some(id) = actor_out.rename {
            e.begin_actor_rename(id);
        } else if e.actor_rename.is_some() && !actor_out.rename_input_drawn && !e.actor_rename_focus
        {
            // Collapsing or filtering the branch must also end its hidden edit.
            e.finish_actor_rename(true);
        }
        if let Some((id, extend)) = actor_out.select_range {
            e.select_actor_range(&actor_out.rows, id, extend);
        }
        if let Some(id) = actor_out.select_children {
            e.select_actor_children(id);
        }
        if let Some((child, parent)) = actor_out.reparent {
            e.reparent_actor(child, parent);
        }
        if let Some(id) = actor_out.to_root {
            e.reparent_actors(&e.actor_command_targets(id), None);
        }
        if let Some(id) = actor_out.duplicate {
            e.duplicate_actors(&e.actor_command_targets(id));
        }
        if let Some(id) = actor_out.delete {
            e.delete_actors(&e.actor_command_targets(id));
        }
        if let Some((parent, command)) = actor_out.create {
            e.create_child(command, parent);
        }
        if let Some((parent, class)) = actor_out.create_class {
            e.create_actor_under(&class, Some(parent));
        }
        if ui.is_window_focused_with_flags(imgui::WindowFocusedFlags::ROOT_AND_CHILD_WINDOWS)
            && !ui.io().want_text_input
            && ui.is_key_pressed(imgui::Key::Delete)
        {
            // The Hierarchy's Delete key follows the selection, whichever kind
            // of node holds it.
            match e.selected_actor {
                Some(_) => e.delete_actors(&e.selected_actors()),
                None => e.action("delete"),
            }
        }
        scene_shortcuts(ui, e);
    });
}
/// Ctrl+Z / Ctrl+Y for scene edits, active only while an authoring window has
/// focus and the game is not running. The component-attachment stack keeps
/// priority inside `Editor::undo_scene`.
pub(crate) fn scene_shortcuts(ui: &imgui::Ui, e: &mut Editor) {
    if e.playing
        || !ui.is_window_focused_with_flags(imgui::WindowFocusedFlags::ROOT_AND_CHILD_WINDOWS)
        || ui.io().want_text_input
        || !ui.io().key_ctrl
    {
        return;
    }
    let redo =
        ui.is_key_pressed(imgui::Key::Y) || (ui.io().key_shift && ui.is_key_pressed(imgui::Key::Z));
    let undo = !redo && !ui.io().key_shift && ui.is_key_pressed(imgui::Key::Z);
    if !redo && !undo {
        return;
    }
    if let Err(error) = if redo { e.redo_scene() } else { e.undo_scene() } {
        e.log(error);
    }
}
/// Marker colour for an authored override, shared by the actor and component
/// property tables.
const OVERRIDE_COLOUR: [f32; 4] = [0.55, 0.78, 0.35, 1.];

/// One edit requested by a property table. At most one happens per frame, which
/// keeps the table a pure renderer over a borrowed document.
pub(crate) enum PropertyAction {
    /// An edited value. It becomes an override even when it equals the default:
    /// "I chose this" and "I did not choose" are different authored states.
    Set(String, serde_json::Value),
    /// Drops the override and lets the class default show through again.
    Reset(String),
    /// Removes a preserved value whose property the class no longer declares.
    DiscardOrphan(String),
}

/// The reflected properties of one class chain, edited with the same value
/// editors the ClassDefaults inspector uses.
///
/// `class_name` is a class id or `cpp_name`; the properties come from
/// `Registry::properties`, which already flattens the chain. Values the class
/// does not declare are shown as preserved orphans rather than dropped.
pub(crate) fn reflected_property_table(
    ui: &imgui::Ui,
    e: &Editor,
    id_prefix: &str,
    class_name: &str,
    properties: &std::collections::BTreeMap<String, serde_json::Value>,
    overrides: &std::collections::BTreeSet<String>,
) -> Option<PropertyAction> {
    reflected_properties(
        ui,
        &PropertyContext {
            scene: &e.scene,
            registry: &e.class_registry,
            assets: &e.assets.index,
        },
        id_prefix,
        class_name,
        properties,
        overrides,
    )
}

pub(crate) struct PropertyContext<'a> {
    pub scene: &'a crate::scene::Scene,
    pub registry: &'a crate::blueprint::Registry,
    pub assets: &'a crate::assets::Index,
}
pub(crate) fn reflected_properties(
    ui: &imgui::Ui,
    context: &PropertyContext<'_>,
    id_prefix: &str,
    class_name: &str,
    properties: &std::collections::BTreeMap<String, serde_json::Value>,
    overrides: &std::collections::BTreeSet<String>,
) -> Option<PropertyAction> {
    let cpp_name = context
        .registry
        .classes
        .get(class_name)
        .or_else(|| context.registry.named(class_name))
        .map(|c| c.cpp_name.clone())
        .unwrap_or_else(|| class_name.to_owned());
    let declared = context.registry.properties(&cpp_name);
    let mut action = None;
    if declared.is_empty() && properties.is_empty() {
        ui.text_disabled("No reflected properties");
    }
    for property in &declared {
        if !property.editable {
            continue;
        }
        let mut value = properties
            .get(&property.name)
            .cloned()
            .unwrap_or_else(|| property.default.clone());
        let mut chars = property.name.chars();
        let label = chars
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default()
            + chars.as_str();
        ui.align_text_to_frame_padding();
        let _ = field(ui, &label);
        ui.set_next_item_width(-1.);
        if crate::blueprint_refs::inspector(
            ui,
            &format!("##{id_prefix}-{}", property.name),
            &mut value,
            &property.value_type,
            context.scene,
            context.registry,
            context.assets,
        ) {
            action = Some(PropertyAction::Set(property.name.clone(), value));
        }
        crate::blueprint_editor::record_control(
            ui,
            &format!("{id_prefix}:value:{}", property.name),
        );
        if overrides.contains(&property.name) {
            ui.text_colored(OVERRIDE_COLOUR, "override");
            ui.same_line();
            if ui.small_button(format!("Reset to inherited##{id_prefix}-{}", property.name)) {
                action = Some(PropertyAction::Reset(property.name.clone()));
            }
            crate::blueprint_editor::record_control(
                ui,
                &format!("{id_prefix}:reset:{}", property.name),
            );
        }
    }
    for key in properties
        .keys()
        .filter(|key| !declared.iter().any(|p| p.name == **key))
    {
        ui.text_colored(
            [1., 0.72, 0.3, 1.],
            format!("Preserved orphan: {key} = {}", properties[key]),
        );
        if ui.small_button(format!("Discard orphan##{id_prefix}-{key}")) {
            action = Some(PropertyAction::DiscardOrphan(key.clone()));
        }
    }
    action
}

/// Applies a [`PropertyAction`] to one property/override pair.
pub(crate) fn apply_property_action(
    action: PropertyAction,
    properties: &mut std::collections::BTreeMap<String, serde_json::Value>,
    overrides: &mut std::collections::BTreeSet<String>,
) {
    match action {
        PropertyAction::Set(key, value) => {
            properties.insert(key.clone(), value);
            overrides.insert(key);
        }
        PropertyAction::Reset(key) | PropertyAction::DiscardOrphan(key) => {
            properties.remove(&key);
            overrides.remove(&key);
        }
    }
}

pub(crate) fn edit_class_button(
    ui: &imgui::Ui,
    e: &mut Editor,
    reference: &crate::actor_document::ClassReference,
) {
    let key = reference.class_id.as_deref().unwrap_or(&reference.name);
    let class = e
        .class_registry
        .classes
        .get(key)
        .or_else(|| e.class_registry.named(key))
        .cloned();
    if let Some(class) = class {
        if class.provider.id != "blueprint"
            && crate::blueprint_workflow::class_source(&e.root, &class).is_none()
        {
            ui.text_disabled("Engine class (read-only)");
            return;
        }
        if e.object_model().is_some_and(|m| {
            m.class(&class.id).is_some_and(|c| {
                c.domain == crate::reflection_schema::Domain::UI
                    && c.family == crate::reflection_schema::ClassFamily::Actor
            })
        }) && script_button(ui, "Edit UI Class")
        {
            crate::class_designer::open(e, &class.id);
        }
        let label = match class.provider.id.as_str() {
            "blueprint" => "Open Blueprint",
            "lua" => "Edit Lua Class",
            _ => "Edit C++ Class",
        };
        if script_button(ui, label) {
            crate::blueprint_workflow::edit_binding(
                e,
                &crate::scene::ClassDefaults {
                    name: class.cpp_name,
                    class_id: Some(class.id),
                    provider: class.provider,
                    backend: class.backend,
                    ..Default::default()
                },
            );
        }
    }
}

pub(crate) fn actor_header(ui: &imgui::Ui, actor: &mut crate::scene::Actor, glyph: &str) -> bool {
    if crate::inspector_theme::active() {
        return crate::inspector_theme::strip(ui, || actor_identity(ui, actor, glyph));
    }
    actor_identity(ui, actor, glyph)
}

/// The selected object's icon, its state toggles and its name.
fn actor_identity(ui: &imgui::Ui, actor: &mut crate::scene::Actor, glyph: &str) -> bool {
    ui.align_text_to_frame_padding();
    ui.text(glyph);
    ui.same_line();
    let mut changed = false;
    if icon(ui, "A", "actor-active", "Active", actor.active) {
        actor.active = !actor.active;
        changed = true;
    }
    #[cfg(test)]
    record_script_control(ui, "Active");
    ui.same_line();
    let disabled = ui.begin_disabled(actor.skeletal_mesh.is_some());
    if icon(
        ui,
        "S",
        "actor-static",
        "Static",
        actor.lighting.static_geometry,
    ) {
        actor.lighting.static_geometry = !actor.lighting.static_geometry;
        if !actor.lighting.static_geometry {
            actor.lighting.receive = crate::lighting::Receive::Realtime;
        }
        changed = true;
    }
    drop(disabled);
    #[cfg(test)]
    record_script_control(ui, "Static");
    ui.same_line();
    ui.set_next_item_width(-1.);
    changed |= ui.input_text("##name", &mut actor.name).build();
    #[cfg(test)]
    record_script_control(ui, "Actor name");
    changed
}

/// The actor class and component scripts associated with an existing mesh/entity
/// must be visible when that object is selected in the viewport.
fn entity_actor_inspector(ui: &imgui::Ui, e: &mut Editor, entity: usize) {
    let Some(actor) = crate::actor_scripts::owner(&e.scene, entity).cloned() else {
        return;
    };
    let _id = ui.push_id("entity-actor");
    if heading(ui, &format!("{CODE} {} (Actor Class)", actor.class.name)) {
        muted(
            ui,
            "Defines this object's actor type. Components add reusable behavior below.",
        );
        edit_class_button(ui, e, &actor.class);
        if let Some(action) = reflected_property_table(
            ui,
            e,
            "entity-actor",
            actor.class.class_id.as_deref().unwrap_or(&actor.class.name),
            &actor.properties,
            &crate::blueprint_templates::placement_property_overrides(&actor, actor.id),
        ) {
            e.edit_actor_property(actor.id, actor.id, action);
        }
    }
    for component in &actor.components {
        if component.root
            || component
                .class
                .class_id
                .as_deref()
                .is_some_and(crate::actor_components::native)
        {
            continue;
        }
        let _id = ui.push_id(component.id.to_string());
        let mut remove = false;
        let open = section(
            ui,
            &format!("{CODE} {} (Actor Component)", component.name),
            || {
                let _disabled = ui.begin_disabled(component.inherited);
                remove = script_menu_item(ui, "Remove Component");
            },
        );
        if open {
            ui.text_disabled(&component.class.name);
            edit_class_button(ui, e, &component.class);
            if let Some(action) = reflected_property_table(
                ui,
                e,
                "entity-component",
                component
                    .class
                    .class_id
                    .as_deref()
                    .unwrap_or(&component.class.name),
                &component.properties,
                &crate::blueprint_templates::placement_property_overrides(&actor, component.id),
            ) {
                e.edit_actor_property(actor.id, component.id, action);
            }
        }
        if remove {
            e.remove_actor_component(actor.id, component.id);
        }
    }
    ui.separator();
}

/// The Inspector for a selected P4 document actor: identity, the editable
/// component set and the reflected properties of the actor and each component.
fn actor_inspector(ui: &imgui::Ui, e: &mut Editor) {
    let Some(id) = e.selected_actor else {
        return;
    };
    let Some(index) = e.scene.actors.iter().position(|a| a.id == id) else {
        e.selected_actor = None;
        ui.text_disabled("Nothing selected");
        return;
    };
    let model = e.object_model();
    let resolved = model
        .as_deref()
        .and_then(|m| e.scene.actors[index].class.resolve(m))
        .map(|c| (c.cpp_name.clone(), c.domain));
    ui.disabled(e.playing, || {
        let mut actor = e.scene.actors[index].clone();
        if actor_header(ui, &mut actor, ACTOR) {
            e.scene.actors[index] = actor;
            e.changed();
        }
        ui.separator();
        if heading(ui, "\u{eb5b} Actor") {
            let class = e.scene.actors[index].class.clone();
            edit_class_button(ui, e, &class);
            let _ = field(ui, "Class");
            match &resolved {
                Some((cpp_name, domain)) => {
                    ui.text(cpp_name);
                    let _ = field(ui, "Domain");
                    ui.text(domain.label());
                }
                None => {
                    ui.text_colored(
                        [1., 0.72, 0.3, 1.],
                        &e.scene.actors[index].class.name,
                    );
                    muted(ui, "Class unresolved: shown in the 3D view until the project's reflection data resolves it.");
                }
            }
            let _ = field(ui, "Identity");
            ui.text_disabled(e.scene.actors[index].id.to_string());
            if let Some(parent) = e.scene.actors[index]
                .logical_parent
                .and_then(|p| e.scene.actors.iter().find(|a| a.id == p))
                .map(|a| a.name.clone())
            {
                let _ = field(ui, "Parent");
                ui.text(parent);
            }
        }
        if heading(ui, "\u{eb65} Components") {
            if e.scene.actors[index].components.is_empty() {
                ui.text_disabled("No components");
            }
            // One edit per frame keeps the tables pure renderers over a
            // borrowed document; the mutation happens after the whole section.
            let mut remove = None;
            let mut edit = None;
            let components: Vec<_> = e.scene.actors[index]
                .components
                .iter()
                .map(|c| {
                    (
                        c.id,
                        c.name.clone(),
                        c.class.clone(),
                        c.root,
                        c.inherited,
                        c.properties.clone(),
                        crate::blueprint_templates::placement_property_overrides(&e.scene.actors[index], c.id),
                    )
                })
                .collect();
            for (id, name, class, root, inherited, properties, overrides) in &components {
                let _id = ui.push_id(id.to_string());
                let open = ui.tree_node_config(format!("{name}##component"))
                    .flags(imgui::TreeNodeFlags::SPAN_AVAIL_WIDTH)
                    .push();
                ui.same_line();
                ui.text_disabled(&class.name);
                if *root {
                    ui.same_line();
                    ui.text_colored(OVERRIDE_COLOUR, "root");
                }
                if *inherited {
                    ui.same_line();
                    ui.text_disabled("(class default)");
                }
                if let Some(_node) = open {
                    edit_class_button(ui, e, class);
                    let _ = field(ui, "Identity");
                    ui.text_disabled(id.to_string());
                    if let Some(action) = reflected_property_table(
                        ui,
                        e,
                        "component",
                        class
                            .class_id
                            .as_deref()
                            .unwrap_or(class.name.as_str()),
                        properties,
                        overrides,
                    ) {
                        edit = Some((*id, action));
                    }
                    // The root defines the actor's spatial contract and a class
                    // default belongs to the class, not to this placement.
                    let blocked = *root || *inherited;
                    let _disabled = ui.begin_disabled(blocked);
                    if ui.small_button("Remove") {
                        remove = Some(*id);
                    }
                    drop(_disabled);
                    if blocked
                        && ui.is_item_hovered_with_flags(
                            imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED,
                        )
                    {
                        ui.tooltip_text(if *root {
                            "the root component cannot be removed"
                        } else {
                            "inherited from the class; disable instead"
                        });
                    }
                }
            }
            ui.spacing();
            if ui.button("Add Component") {
                ui.open_popup("add-component");
            }
            #[cfg(test)]
            record_script_control(ui, "Add Component");
            add_component_menu(ui, e, id);
            if let Some((component, action)) = edit {
                e.edit_actor_property(id, component, action);
            }
            if let Some(component) = remove {
                e.remove_actor_component(id, component);
            }
        }
        if heading(ui, "\u{eb2b} Properties") {
            let (properties, overrides) = (
                e.scene.actors[index].properties.clone(),
                crate::blueprint_templates::placement_property_overrides(&e.scene.actors[index], id),
            );
            let class = e.scene.actors[index].class.clone();
            if let Some(action) = reflected_property_table(
                ui,
                e,
                "actor",
                class.class_id.as_deref().unwrap_or(class.name.as_str()),
                &properties,
                &overrides,
            ) {
                e.edit_actor_property(id, id, action);
            }
            muted(
                ui,
                "An edited value is an override even when it equals the class default.",
            );
        }
    });
    if e.playing {
        ui.spacing();
        ui.text_disabled("Stop Play to edit this actor.");
    }
}
/// Map Settings: the document's own properties, opened from the Hierarchy's map
/// root line. Scene-wide values that used to live in Project Settings move here.
pub(crate) fn map_settings(ui: &imgui::Ui, e: &mut Editor) {
    if !e.map_settings {
        return;
    }
    let mut open = true;
    ui.window("\u{eb29} Map Settings###MapSettings")
        .opened(&mut open)
        .size([420., 380.], Condition::FirstUseEver)
        .build(|| {
            let _ = field(ui, "Name");
            ui.text(&e.scene.name);
            let _ = field(ui, "Document Version");
            ui.text(e.scene.version.to_string());
            let _ = field(ui, "Actors");
            ui.text(e.scene.actors.len().to_string());
            ui.separator();
            scene_blueprint_settings(ui, e);
            ui.separator();
            if heading(ui, "Runtime Spawn Reserve") {
                let _disabled = ui.begin_disabled(e.playing);
                let mut authored = e.scene.spawn_reserve.is_some();
                let mut slots = e.scene.spawn_slots() as i32;
                let toggled = ui.checkbox("Author reserve##spawn_reserve", &mut authored);
                let dragged = authored
                    && crate::gui::Drag::new("Actor slots##spawn_reserve")
                        .speed(1.)
                        .range(0, crate::scene::Scene::SPAWN_RESERVE as i32)
                        .build(ui, &mut slots);
                if toggled || dragged {
                    let before = e.scene.spawn_reserve;
                    e.scene.spawn_reserve = authored.then_some(slots.max(0) as usize);
                    if let Err(error) = e.scene.validate() {
                        e.scene.spawn_reserve = before;
                        e.last_error = Some(error);
                    } else {
                        e.changed();
                    }
                }
                drop(_disabled);
                muted(
                    ui,
                    "Slots for actors created at runtime. Authoring it also sizes object storage for this map's live peak; a spawn beyond it is refused.",
                );
            }
            ui.separator();
            if heading(ui, "Current Scene HUD Budget") {
                let mut values = [
                    e.scene.hud_budget.layouts as i32,
                    e.scene.hud_budget.rectangles as i32,
                    e.scene.hud_budget.texts as i32,
                    e.scene.hud_budget.glyphs as i32,
                    e.scene.hud_budget.rotated as i32,
                ];
                let _disabled = ui.begin_disabled(e.playing);
                if crate::gui::Drag::new("Layouts / Rects / Texts / Glyphs / Rotated")
                    .speed(1.)
                    .build_array(ui, &mut values)
                {
                    let before = e.scene.hud_budget.clone();
                    e.scene.hud_budget = crate::hud::Budget {
                        layouts: values[0].max(1) as usize,
                        rectangles: values[1].max(1) as usize,
                        texts: values[2].max(1) as usize,
                        glyphs: values[3].max(1) as usize,
                        rotated: values[4].max(1) as usize,
                    };
                    if let Err(error) = e.scene.validate() {
                        e.scene.hud_budget = before;
                        e.last_error = Some(error);
                    } else {
                        e.changed();
                    }
                }
                drop(_disabled);
                muted(
                    ui,
                    "Budgets apply to this map only and are saved with it. Rotated elements draw from their own quad pool.",
                );
            }
        });
    e.map_settings = open;
}
fn scene_blueprint_settings(ui: &imgui::Ui, e: &mut Editor) {
    if !heading(ui, "Scene Blueprint") {
        return;
    }
    let model = e.object_model();
    // Only `epok::SceneScriptActor` subclasses can be a map's script: the Level
    // loader creates exactly one of them and nothing else belongs in that slot.
    let parents = model
        .as_deref()
        .map(|m| {
            let mut names = m
                .scene_script_parents()
                .map(|c| c.cpp_name.clone())
                .collect::<Vec<_>>();
            names.sort();
            names
        })
        .unwrap_or_default();
    if parents.is_empty() {
        ui.text_disabled("No SceneScriptActor class is available in this project.");
        return;
    }
    if e.map_scene_script_parent.is_empty() {
        e.map_scene_script_parent = e
            .project_default_scene_script_parent()
            .filter(|name| parents.contains(name))
            .unwrap_or_else(|| parents[0].clone());
    }
    let existing = e
        .scene
        .scene_script
        .as_ref()
        .map(|script| (script.parent.name.clone(), script.blueprint.name.clone()));
    match existing {
        Some((parent, blueprint)) => {
            let _ = field(ui, "Parent");
            ui.set_next_item_width(-1.);
            let mut chosen = None;
            let _disabled = ui.begin_disabled(e.playing);
            if let Some(_combo) = ui.begin_combo("##scene-script-parent", &parent) {
                for cpp_name in &parents {
                    if ui
                        .selectable_config(cpp_name)
                        .selected(*cpp_name == parent)
                        .build()
                    {
                        chosen = Some(cpp_name.clone());
                    }
                }
            }
            drop(_disabled);
            if let Some(chosen) = chosen.filter(|chosen| *chosen != parent) {
                e.set_scene_script_parent(&chosen);
            }
            let _ = field(ui, "Blueprint");
            ui.text(&blueprint);
            muted(
                ui,
                "Changing the parent validates the whole project first. Undo with Edit > Undo Scene Edit.",
            );
            let _disabled = ui.begin_disabled(e.playing);
            if ui.button("Open Scene Blueprint")
                && let Err(error) = e.open_scene_blueprint()
            {
                e.last_error = Some(error);
            }
            drop(_disabled);
            muted(
                ui,
                "The scene Blueprint belongs to this map: its edits are map edits and Save writes the map.",
            );
        }
        None => {
            let _ = field(ui, "Parent");
            ui.set_next_item_width(-1.);
            let current = e.map_scene_script_parent.clone();
            if let Some(_combo) = ui.begin_combo("##scene-script-parent", &current) {
                for cpp_name in &parents {
                    if ui
                        .selectable_config(cpp_name)
                        .selected(*cpp_name == current)
                        .build()
                    {
                        e.map_scene_script_parent = cpp_name.clone();
                    }
                }
            }
            let _disabled = ui.begin_disabled(e.playing);
            if ui.button("Create Scene Blueprint") {
                e.create_scene_script();
            }
            drop(_disabled);
            muted(
                ui,
                "One SceneScriptActor per map, created by the loader and never placed by hand.",
            );
        }
    }
}
/// A section header that carries the section's own commands. They open from the
/// affordance at the header's right end or by right-clicking the header itself,
/// which keeps destructive commands out of the section's body.
pub(crate) fn section(ui: &imgui::Ui, text: &str, commands: impl FnOnce()) -> bool {
    let open = heading(ui, text);
    let header = [ui.item_rect_min(), ui.item_rect_max()];
    let visible = text.split("##").next().unwrap_or(text);
    let menu = format!("{visible}-commands");
    let mut requested = ui.is_item_clicked_with_button(imgui::MouseButton::Right);
    requested |= section_commands(ui, visible, header);
    #[cfg(test)]
    record_script_control(ui, &format!("{visible} menu"));
    if requested {
        ui.open_popup(&menu);
    }
    ui.popup(&menu, commands);
    open
}

/// The three dots that open a section's commands, at the right end of its header.
fn section_commands(ui: &imgui::Ui, id: &str, header: [[f32; 2]; 2]) -> bool {
    let [min, max] = header;
    let resume = ui.cursor_screen_pos();
    let height = max[1] - min[1];
    let width = height.min(18.);
    let left = max[0] - width - 2.;
    ui.set_cursor_screen_pos([left, min[1]]);
    let pressed = ui.invisible_button(format!("##commands-{id}"), [width, height]);
    let hovered = ui.is_item_hovered();
    let draw = ui.get_window_draw_list();
    if hovered {
        draw.add_rect(
            [left, min[1] + 2.],
            [left + width, max[1] - 2.],
            ui.style_color(C::ButtonHovered),
        )
        .filled(true)
        .rounding(2.)
        .build();
    }
    let color = ui.style_color(if hovered { C::Text } else { C::TextDisabled });
    let center = [left + width * 0.5, (min[1] + max[1]) * 0.5];
    for step in [-4., 0., 4.] {
        draw.add_circle([center[0], center[1] + step], 1.4, color)
            .filled(true)
            .build();
    }
    ui.set_cursor_screen_pos(resume);
    pressed
}

/// A command in a section menu, recorded like a button so the harness can drive it.
pub(crate) fn script_menu_item(ui: &imgui::Ui, label: &str) -> bool {
    let pressed = ui.menu_item(label);
    #[cfg(test)]
    record_script_control(ui, label);
    pressed
}

pub(crate) fn heading(ui: &imgui::Ui, text: &str) -> bool {
    if crate::inspector_theme::active() {
        return crate::inspector_theme::band(ui, text);
    }
    let _color = ui.push_style_color(C::Header, gray(43));
    ui.collapsing_header(
        text,
        imgui::TreeNodeFlags::DEFAULT_OPEN | imgui::TreeNodeFlags::ALLOW_ITEM_OVERLAP,
    )
}
fn vector(ui: &imgui::Ui, label: &str, values: &mut [f32; 3]) {
    let _id = ui.push_id(label);
    let left = ui.cursor_pos()[0];
    let width = ui.content_region_avail()[0];
    ui.align_text_to_frame_padding();
    ui.text(label);
    let column = if crate::inspector_theme::active() {
        crate::inspector_theme::label_column(width)
    } else {
        86.
    };
    let value_width = if width >= 170. {
        ui.same_line_with_pos(left + column);
        width - column
    } else {
        width
    };
    let field = ((value_width - 2. * 7. - 3. * (ui.calc_text_size("X")[0] + 2.)) / 3.).max(1.);
    for i in 0..3 {
        if i > 0 {
            ui.same_line();
        }
        ui.text_colored(
            [
                [0.87, 0.40, 0.36, 1.],
                [0.55, 0.78, 0.35, 1.],
                [0.35, 0.62, 0.90, 1.],
            ][i],
            ["X", "Y", "Z"][i],
        );
        ui.same_line_with_spacing(0., 2.);
        ui.set_next_item_width(field);
        crate::gui::Drag::new(format!("##{i}"))
            .speed(if label == "Rotation" { 0.5 } else { 0.02 })
            .display_format("%.2f")
            .build(ui, &mut values[i]);
    }
}
pub(crate) fn inspector(ui: &imgui::Ui, e: &mut Editor) {
    crate::dungeon_editor::apply_pending(e);
    crate::dungeon_style_editor::window(ui, e);
    crate::data_table_editor::window(ui, e);
    crate::dialogue_editor::window(ui, e);
    crate::class_designer::window(ui, e);
    crate::dungeon_recipe_editor::window(ui, e);
    crate::dungeon_room_editor::window(ui, e);
    crate::dungeon_seeds::window(ui, e);
    crate::dungeon_volumes_editor::window(ui, e);
    crate::world2d_editor::dialogs(ui, e);
    crate::localization_editor::window(ui, e);
    crate::lighting_editor::window(ui, e);
    crate::visibility_bake_ui::window(ui, e);
    crate::camera_path_ui::window(ui, e);
    let _style = crate::inspector_theme::scope(ui, e.inspector_font);
    ui.window("\u{ea74} Inspector###Inspector").build(|| {
        // Properties are inset from the panel edges; only section bands reach them.
        ui.indent_by(crate::inspector_theme::INDENT);
        if e.selected_asset.is_some() {
            crate::asset_inspector::draw(ui, e);
            return;
        }
        crate::project_browser::inspector_drop(ui, e);
        crate::game_helper_catalog::inspector_drop(e);
        // A 2D actor selected from any view (Hierarchy, Scene, MCP) gets the 2D Inspector.
        let selected_2d = e
            .selected_actor
            .or_else(|| e.selected.and_then(|i| e.scene.actors.get(i)).map(|a| a.id))
            .filter(|id| crate::world2d_editor::is_world2d_actor(e, *id));
        if let Some(selected) = selected_2d {
            if e.selected_actor != Some(selected) {
                e.select_actor(Some(selected));
            }
            crate::world2d_editor::inspector(ui, e);
            return;
        }
        if e.selected_actor.is_some()
            && e.scene_view_mode == crate::scene_view_mode::SceneViewMode::TwoD
        {
            actor_inspector(ui, e);
            return;
        }
        let Some(index) = e.selected else {
            ui.text_disabled("Nothing selected");
            return;
        };
        crate::blueprint_workflow::instance_inspector(ui, e, index);
        let mut entity = e.scene.actors[index].clone();
        let original = entity.clone();
        let focus_targets = crate::hud::focus_targets(&e.scene, index);
        let mut requested_parent = None;
        ui.disabled(e.playing, || {
            let glyph = if entity.kind == "Camera" {
                CAMERA
            } else {
                CUBE
            };
            actor_header(ui, &mut entity, glyph);
            ui.separator();
            entity_actor_inspector(ui, e, index);
            crate::dungeon_editor::inspector(ui, e, entity.id);
            let strings = crate::localization::project_table(&e.assets.index).map(|(_, t)| t);
            if crate::hud_editor::inspector(
                ui,
                &mut entity,
                &focus_targets,
                &crate::hud_editor::Resources {
                    index: &e.assets.index,
                    strings: strings.as_ref(),
                    language: e.scene.preview_language,
                },
            ) {
                crate::localization_editor::open(e);
            }
            let mut reset_transform = false;
            if entity.rect.is_none()
                && entity.canvas.is_none()
                && section(ui, &format!("{MOVE} Transform"), || {
                    reset_transform = ui.menu_item("Reset Transform");
                })
            {
                let _ = field(ui, "Parent");
                ui.set_next_item_width(-1.);
                let parent_name = entity
                    .parent
                    .map_or("None (Scene root)", |p| e.scene.actors[p].name.as_str());
                if let Some(_combo) = ui.begin_combo("##parent", parent_name) {
                    requested_parent = parent_menu(ui, e, index, true);
                }
                if entity.parent.is_some() {
                    ui.text_disabled("Position / Rotation / Scale are local");
                }
                vector(ui, "Position", &mut entity.position);
                vector(ui, "Rotation", &mut entity.rotation);
                vector(ui, "Scale", &mut entity.scale);
            }
            if reset_transform {
                entity.position = [0.; 3];
                entity.rotation = [0.; 3];
                entity.scale = [1.; 3];
            }
            ui.separator();
            crate::lighting_editor::inspector(ui, &mut entity);
            crate::shadows::inspector(ui, &mut entity);
            crate::sprites_editor::inspector(ui, e, &mut entity);
            crate::collision_editor::inspector(ui, &mut entity);
            crate::palette::inspector(ui, e, &mut entity);
            if entity.kind == "Mesh"
                && entity.editable_mesh.is_none()
                && entity.terrain.is_none()
                && entity.skeletal_mesh.is_none()
            {
                let mut reset_material = false;
                let mut remove_renderer = false;
                let renderer = section(ui, "\u{eb5c} Mesh Renderer", || {
                    reset_material = ui.menu_item("Reset Material");
                    remove_renderer = ui.menu_item("Remove Mesh Renderer");
                });
                if renderer {
                    crate::mesh_editor::selector(ui, e, &mut entity);
                }
                // Choosing a project mesh hands the actor to that mesh's own
                // renderer section, so the engine cube's rows stop here.
                if renderer && entity.editable_mesh.is_none() && entity.skeletal_mesh.is_none() {
                    let _ = field(ui, "Material");
                    ui.text("PSX Material (instance)");
                    ui.align_text_to_frame_padding();
                    let _ = field(ui, "Color");
                    ui.set_next_item_width(-1.);
                    ui.color_edit3("##material-color", &mut entity.material.color);
                    crate::texture::picker(ui, &e.assets.index, &mut entity.material);
                    crate::lighting_editor::mesh(ui, &mut entity);
                }
                if reset_material {
                    entity.material = Default::default();
                }
                if remove_renderer {
                    entity.kind = "Empty".into();
                }
                ui.separator();
            } else if entity.kind == "Camera" && heading(ui, &format!("{CAMERA} Camera")) {
                let _ = field(ui, "Projection");
                ui.text_disabled("Perspective");
                crate::gui::Drag::new(field(ui, "Horizontal FOV"))
                    .range(25., 120.)
                    .speed(0.25)
                    .build(ui, &mut entity.camera_fov);
                sky_background(ui, &mut entity);
                ui.checkbox(field(ui, "Mirror X"), &mut entity.camera_mirror_x);
                let _ = field(ui, "Target");
                ui.text_disabled(format!(
                    "{} x {} / NTSC",
                    e.scene.display_size[0], e.scene.display_size[1]
                ));
                ui.separator();
            }
            crate::skeletal_ui::component(ui, e, &mut entity);
            crate::timeline_scene::inspector(ui, e, &mut entity);
            crate::particle_effect_scene::inspector(ui, e, &mut entity);
            crate::asset_ui::component(ui, e, &mut entity);
            let extra_audio = entity
                .components
                .iter()
                .filter(|c| {
                    c.class.class_id.as_deref() == Some(crate::object_model::AUDIO_COMPONENT_ID)
                })
                .skip(1)
                .cloned()
                .collect::<Vec<_>>();
            for component in extra_audio {
                let _id = ui.push_id(component.id.to_string());
                ui.text(&component.name);
                let mut preview = entity.clone();
                preview.audio = Some(
                    component
                        .properties
                        .get("audio")
                        .and_then(|v| serde_json::from_value(v.clone()).ok())
                        .unwrap_or_default(),
                );
                let before = preview.audio.clone();
                crate::asset_ui::component(ui, e, &mut preview);
                if before != preview.audio {
                    if let Some(audio) = &preview.audio {
                        if let Some(target) =
                            entity.components.iter_mut().find(|c| c.id == component.id)
                        {
                            target
                                .properties
                                .insert("audio".into(), serde_json::json!(audio));
                            target.overrides.insert("audio".into());
                        }
                    } else if !component.inherited {
                        entity.components.retain(|c| c.id != component.id);
                    }
                }
            }
            crate::mesh_editor::component(ui, e, &mut entity);
            crate::terrain_editor::component(ui, e, &mut entity);
            ui.dummy([0., 7.]);
            let width = ui.content_region_avail()[0];
            ui.set_cursor_pos([
                ui.cursor_pos()[0] + (width - 210.).max(0.) * 0.5,
                ui.cursor_pos()[1],
            ]);
            if ui.button_with_size("Add Component", [210_f32.min(width), 23.]) {
                ui.open_popup("add-component");
            }
            #[cfg(test)]
            record_script_control(ui, "Add Component");
            if add_component_menu(ui, e, entity.id) {
                entity = e.scene.actors[index].clone();
            }
        });
        if entity != original {
            let previous = e.scene.actors[index].clone();
            e.scene.actors[index] = entity;
            if e.scene.validate().is_ok() {
                e.changed();
            } else {
                e.scene.actors[index] = previous;
            }
        }
        if let Some(parent) = requested_parent {
            e.reparent(index, parent, true);
        }
        if e.playing {
            ui.spacing();
            ui.text_disabled("Stop Play to edit this object.");
        }
    });
}
fn project(ui: &imgui::Ui, e: &mut Editor, asset_font: imgui::FontId) {
    crate::project_browser::window(ui, e, asset_font);
}

/// The Scene window in `SceneViewMode::TwoD`: the 2D world editor.
fn world2d_view(ui: &imgui::Ui, e: &mut Editor) {
    crate::world2d_editor::viewport(ui, e);
}
fn scene_view(
    ui: &imgui::Ui,
    e: &mut Editor,
    texture: imgui::TextureId,
    hud_texture: imgui::TextureId,
    image_size: [f32; 2],
) {
    if e.focus_scene {
        unsafe {
            imgui::sys::igSetNextWindowCollapsed(false, imgui::sys::ImGuiCond_Always as i32);
        }
    }
    let compact = e.timeline_editor.layout && e.timeline_editor.open;
    let mut window = ui.window("\u{eb29} Scene###Scene");
    if compact {
        window = window
            .position([0., 0.], Condition::Always)
            .size(
                [ui.io().display_size[0], ui.io().display_size[1] * 0.537],
                Condition::Always,
            )
            .title_bar(false)
            .resizable(false)
            .movable(false)
            .scroll_bar(false)
            .scrollable(false);
    }
    let _compact_padding =
        compact.then(|| ui.push_style_var(imgui::StyleVar::WindowPadding([0., 0.])));
    let mut orientation_visible = false;
    window.build(|| {
        if !compact {
            for mode in crate::scene_view_mode::SceneViewMode::ALL {
                if mode != crate::scene_view_mode::SceneViewMode::ALL[0] {
                    ui.same_line();
                }
                if ui.radio_button_bool(mode.label(), e.scene_view_mode == mode) {
                    e.set_scene_view_mode(mode);
                }
            }
            inline(ui, "Shaded");
            match e.scene_view_mode {
                crate::scene_view_mode::SceneViewMode::UI => {
                    ui.text("Canvas / HUD");
                    ui.separator();
                    crate::hud_editor::view(ui, e, hud_texture);
                    return;
                }
                crate::scene_view_mode::SceneViewMode::TwoD => {
                    // The 3D simulation and preview state are untouched: switching
                    // back to 3D resumes exactly where the author left it.
                    world2d_view(ui, e);
                    return;
                }
                crate::scene_view_mode::SceneViewMode::ThreeD => {}
            }
            if ui.button("Shaded  \u{eab4}") {
                ui.open_popup("shading");
            }
            ui.popup("shading", || {
                if ui.menu_item_config("Shaded").selected(!e.wire).build() {
                    e.wire = false;
                    e.view_dirty = true;
                }
                if ui.menu_item_config("Wireframe").selected(e.wire).build() {
                    e.wire = true;
                    e.view_dirty = true;
                }
            });
            inline(ui, "Grid");
            if ui.checkbox("Grid", &mut e.grid) {
                e.view_dirty = true;
            }
            inline(ui, "Lighting");
            crate::lighting_editor::preview_toggle(ui, e);
            inline(ui, "Reset View");
            if ui.button("Reset View") {
                e.action("reset-view");
            }
            inline_width(ui, 130.);
            let right = ui.window_content_region_max()[0] - 130.;
            if right > ui.cursor_pos()[0] {
                ui.set_cursor_pos([right, ui.cursor_pos()[1]]);
            }
            if ui.button_with_size(format!("{CAMERA} {:.1}  \u{eab4}##camera-speed", e.view.camera_speed_level()), [130., 0.]) {
                ui.open_popup("scene-camera-speed");
            }
            #[cfg(test)]
            record_script_control(ui, "Camera Speed Menu");
            if ui.is_item_hovered() {
                ui.tooltip_text(format!("Camera Speed\nRMB + mouse wheel: adjust speed\nCurrent movement: {:.2} units/s", e.view.navigation_speed()));
            }
            ui.popup("scene-camera-speed", || {
                if camera_speed_controls(ui, &mut e.view) {
                    e.view_dirty = true;
                }
            });
            muted(ui, "RMB + WASD: fly | Q/E: down/up | Alt + LMB: orbit");
            crate::lighting_editor::preview_status(ui, e);
            crate::baked_preview::ui(ui, e);
            if crate::navigation::selected_volume(&e.scene, e.selected).is_some() {
                match &e.navigation_preview_status {
                    Some(Ok(count)) => ui.text_colored(
                        [0.35, 0.95, 0.5, 1.],
                        format!("Navigation preview: {count} points | Green: walkable area"),
                    ),
                    Some(Err(error)) => {
                        ui.text_colored([1., 0.5, 0.3, 1.], format!("Navigation preview: {error}"))
                    }
                    None => ui.text_disabled("Generating navigation preview..."),
                }
            }
            ui.separator();
        }
        let position = ui.cursor_screen_pos();
        let available = ui.content_region_avail().map(|v| v.max(1.));
        // Fill the Scene panel, preserving projection aspect by cropping the preview texture.
        e.scene_panel_size = available;
        let factor = (available[0] / image_size[0]).max(available[1] / image_size[1]);
        let uv = [
            available[0] / (image_size[0] * factor),
            available[1] / (image_size[1] * factor),
        ];
        imgui::Image::new(texture, available)
            .uv0([(1. - uv[0]) * 0.5, (1. - uv[1]) * 0.5])
            .uv1([(1. + uv[0]) * 0.5, (1. + uv[1]) * 0.5])
            .build(ui);
        #[cfg(test)]
        record_script_control(ui, "3D Scene image");
        crate::project_browser::scene_drop(ui, e);
        crate::game_helper_catalog::scene_drop(ui, e);
        let hovered = ui.is_item_hovered();
        // A text field may own ActiveId until navigation explicitly relinquishes it.
        let navigation_hovered = ui
            .is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM);
        let right = ui.is_mouse_down(imgui::MouseButton::Right);
        let middle = ui.is_mouse_down(imgui::MouseButton::Middle);
        let orientation_position = [
            position[0] + available[0] - crate::gizmo::ORIENTATION_SIZE - 9.,
            position[1] + 8.,
        ];
        orientation_visible = true;
        let orientation_enabled = !e.critical_busy() && e.drag_axis.is_none() && !right && !middle;
        if e.scene_orientation.interact(ui, &mut e.view, orientation_position, orientation_enabled) {
            e.view_dirty = true;
        }
        let over_orientation = e.scene_orientation.owns_pointer;
        if hovered && !over_orientation && ui.io().mouse_wheel != 0. {
            if ui.is_mouse_down(imgui::MouseButton::Right) {
                e.view.adjust_camera_speed(ui.io().mouse_wheel);
            } else {
                e.view.dolly(ui.io().mouse_wheel);
            }
            e.view_dirty = true;
        }
        if navigation_hovered
            && !over_orientation
            && (ui.is_mouse_clicked(imgui::MouseButton::Right)
                || ui.is_mouse_clicked(imgui::MouseButton::Middle))
        {
            e.scene_navigation = true;
            // Dear ImGui does not focus windows on middle-click by default.
            unsafe {
                imgui::sys::igClearActiveID();
                imgui::sys::igSetWindowFocus_Str(c"\u{eb29} Scene###Scene".as_ptr());
            }
        }
        if (!right && !middle) || !ui.is_window_focused() || ui.is_key_pressed(imgui::Key::Escape) {
            e.scene_navigation = false;
        }
        e.scene_look = e.scene_navigation && right && !ui.io().key_alt;
        if e.scene_navigation && middle {
            e.view.pan(ui.io().mouse_delta, factor);
            e.view_dirty = true;
        }
        if e.scene_look {
            if !ui.is_mouse_clicked(imgui::MouseButton::Right) {
                e.view
                    .look(e.raw_look.take().unwrap_or(ui.io().mouse_delta), false);
            }
            let key = |k| if ui.is_key_down(k) { 1. } else { 0. };
            let axes = [
                key(imgui::Key::D) - key(imgui::Key::A),
                key(imgui::Key::E) - key(imgui::Key::Q),
                key(imgui::Key::W) - key(imgui::Key::S),
            ];
            e.view.fly(axes, ui.io().delta_time, ui.io().key_shift);
            e.view_dirty = true;
        }
        if hovered && !over_orientation && ui.is_mouse_dragging(imgui::MouseButton::Left) && ui.io().key_alt {
            e.view.look(ui.io().mouse_delta, true);
            e.view_dirty = true;
        }
        let clip = [position, [position[0] + available[0], position[1] + available[1]]];
        let to_panel = |p: [f32; 2]| [
            position[0] + (p[0] - (1. - uv[0]) * 480.) * factor,
            position[1] + (p[1] - (1. - uv[1]) * 300.) * factor,
        ];
        let over_path_key = crate::camera_path_ui::overlay(ui, e, clip, to_panel);
        if !e.mesh_editor.open && !e.terrain_editor.sculpting() {
            crate::gizmo::draw(ui, e, position, available, factor, uv);
        }
        let mouse = ui.io().mouse_pos;
        let local = [mouse[0] - position[0], mouse[1] - position[1]];
        // Overlay controls own their clicks, even though they overlap the image.
        let over_tools = (7. ..=43.).contains(&local[0]) && (9. ..=121.).contains(&local[1]);
        let over_axes = local[0] >= available[0] - 95. && local[1] <= 85.;
        let over_banner = crate::mesh_editor::banner_rect(ui, e, position, available)
            .is_some_and(|[a, b]| (a[0]..=b[0]).contains(&mouse[0]) && (a[1]..=b[1]).contains(&mouse[1]));
        let eligible = hovered
            && !over_tools
            && !over_axes
            && !over_banner
            && !over_orientation
            && !over_path_key
            && !e.playing
            && !ui.io().key_alt
            && !ui.is_mouse_down(imgui::MouseButton::Right)
            && !ui.is_mouse_down(imgui::MouseButton::Middle)
            && ui.io().mouse_wheel == 0.
            && e.drag_axis.is_none();
        let pixel = crate::picking::texture_pixel(mouse, position, factor, uv);
        // Geometry editing highlights the element a click would select.
        crate::mesh_editor::hover(
            e,
            (eligible && !crate::mesh_editor::boxing(e)).then_some(pixel),
        );
        // A brush needs press-drag-release, which the click gesture cannot
        // express. While the terrain tool is stroking it owns the viewport, so
        // selection and the gizmo never fight it for the same drag.
        let spline_gesture = crate::spline_editor::overlay(ui, e, pixel, eligible && !e.critical_busy(), clip, to_panel);
        let sculpting = crate::terrain_editor::drag(ui, e, pixel, eligible && !spline_gesture);
        // Geometry editing turns left drags into box or paint selection.
        let selecting = !sculpting
            && crate::mesh_editor::drag(
                ui,
                e,
                clip,
                |mouse| crate::picking::texture_pixel(mouse, position, factor, uv),
                eligible && !spline_gesture,
            );
        if !sculpting
            && e.scene_click.update(
                mouse,
                ui.is_mouse_clicked(imgui::MouseButton::Left),
                ui.is_mouse_released(imgui::MouseButton::Left),
                ui.is_mouse_down(imgui::MouseButton::Left),
                eligible && !spline_gesture,
            )
            && !selecting
        {
            e.selected_asset = None;
            let op = crate::mesh_editor::SelectOp::click(ui.io().key_shift, ui.io().key_ctrl);
            if !crate::mesh_editor::pick(e, pixel, op) {
                let scene = e
                    .timeline_editor
                    .scene_preview
                    .scene
                    .as_ref()
                    .filter(|_| e.timeline_editor.open && !e.playing)
                    .unwrap_or(&e.scene);
                let picked = crate::picking::pick(scene, &e.view, pixel)
                    .and_then(|index| Some((index, scene.actors.get(index)?.id)));
                e.select_picked(picked);
            }
            e.view_dirty = true;
            e.reveal_selected = e.selected.is_some();
            if e.selected.is_some() {
                e.search.clear();
            }
        }
        if ui.is_window_focused() && !ui.io().want_text_input && !right && !middle && !over_orientation {
            crate::mesh_editor::geometry_shortcuts(ui, e);
            crate::terrain_editor::brush_shortcuts(ui, e);
            for (i, key) in [imgui::Key::Q, imgui::Key::W, imgui::Key::E, imgui::Key::R]
                .iter()
                .enumerate()
            {
                if !e.mesh_editor.open && !e.terrain_editor.sculpting() && ui.is_key_pressed(*key) {
                    e.tool = i;
                }
            }
            if ui.is_key_pressed(imgui::Key::F) {
                e.action("frame-selected");
            }
        }
        ui.set_cursor_screen_pos([position[0] + 7., position[1] + 9.]);
        let tool_padding = ui.push_style_var(imgui::StyleVar::WindowPadding([3., 3.]));
        let tool_spacing = ui.push_style_var(imgui::StyleVar::ItemSpacing([3., 3.]));
        ui.child_window("scene-tools")
            .size([36., 112.])
            .border(true)
            .build(|| {
                for (i, glyph, tip) in [
                    (0, "\u{f256}", "Select: click geometry; Alt + drag orbits"),
                    (1, MOVE, "Move (W): drag an axis"),
                    (2, "\u{eb37}", "Rotate (E): drag a rotation ring"),
                    (3, "\u{eb4c}", "Scale (R): drag an axis"),
                ] {
                    if icon(ui, glyph, &format!("tool{i}"), tip, e.tool == i) {
                        e.tool = i;
                    }
                }
            });
        drop(tool_spacing);
        drop(tool_padding);
        crate::mesh_editor::banner(ui, e, position, available);
        crate::gizmo::draw_orientation(ui, &e.view, &e.scene_orientation, orientation_position);
    });
    if !orientation_visible {
        e.scene_orientation.cancel();
    }
}
fn game_view(
    ui: &imgui::Ui,
    e: &mut Editor,
    texture: Option<imgui::TextureId>,
    overlay: Option<imgui::TextureId>,
) {
    let mut visible = false;
    ui.window("\u{ec17} Game###Game").build(|| {
        visible = true;
        if (e.active_play_runtime == crate::play::Runtime::PlayStation
            && e.active_play_target == crate::play::Target::Serial
            && e.job.is_some())
            || (e.job.is_none() && e.play_profile.runtime == crate::play::Runtime::PlayStation
                && e.play_profile.target == crate::play::Target::Serial)
        {
            ui.text_wrapped(if e.playing {
                "PSX serial session. The picture is on the console's display; use its controller. Stop requests a console reset before disconnecting."
            } else {
                "PSX via serial. Start Play from the Unirom loader. Reset PSX can reconnect to recover a previous execution if its resident handler still responds."
            });
            ui.disabled(!e.playing || e.serial_ui.command_pending || e.job.as_ref().is_some_and(crate::pipeline::Job::stopping), || {
                if ui.button("Pause PSX") { e.action("serial-pause"); }
                ui.same_line();
                if ui.button("Continue PSX") { e.action("serial-resume"); }
            });
            ui.same_line();
            ui.disabled(e.serial_ui.command_pending || e.job.as_ref().is_some_and(|job| !e.playing || job.stopping()) || e.critical_busy() || e.assets.busy || e.bake_job.is_some(), || {
                if ui.button("Reset PSX") { e.action("serial-reset"); }
            });
            if e.serial_ui.command_pending { ui.text_disabled("Waiting for Unirom..."); }
            ui.text_wrapped("Reset reboots the console; it does not automatically reload the game. Return to the Unirom loader before the next Play.");
            return;
        }
        ui.text(if e.active_play_runtime == crate::play::Runtime::NativePc {
            "Native PC / PSX limits / Point filter"
        } else {
            "PSX native / Point filter"
        });
        inline_width(ui, 140.);
        ui.set_next_item_width(140.);
        if let Some(_combo) = ui.begin_combo("##game-scale", e.preferences.game_scale.label()) {
            for mode in crate::settings::GameScale::ALL {
                if ui.selectable_config(mode.label()).selected(e.preferences.game_scale == mode).build() {
                    e.preferences.game_scale = mode;
                    if let Err(error) = e.preferences.save() { e.log(error); }
                }
            }
        }
        if e.active_play_runtime == crate::play::Runtime::PlayStation {
            inline(ui, "Debugger");
            if ui.small_button("Debugger")
                && let Some(pid) = e.emulator_pid
            {
                e.emulator_visible = true;
                crate::native::emulator_window(pid, true);
            }
        } else if e.playing {
            inline(ui, "Reset");
            if ui.small_button("Reset")
                && let Some(job) = &e.job
            {
                job.control(crate::pipeline::Control::Reset);
            }
        }
        ui.separator();
        if let Some(error) = &e.game_error {
            ui.text_colored([1., 0.55, 0.4, 1.], format!("Video disconnected: {error}"));
        }
        let region = ui.content_region_avail();
        let dimensions = e
            .native_frame
            .as_ref()
            .map(|frame| frame.hud_size)
            .or_else(|| e.game_frame.as_ref().map(|frame| [frame.width, frame.height]));
        if let (Some(dimensions), Some(texture)) = (dimensions, texture) {
            let footer_height = ui.text_line_height() + 8.;
            let image_height = (region[1] - footer_height).max(1.);
            let size = e.preferences.game_scale.image_size(dimensions, [region[0].max(1.), image_height]);
            let p = ui.cursor_pos();
            ui.set_cursor_pos([
                p[0] + (region[0] - size[0]) * 0.5,
                p[1] + (image_height - size[1]) * 0.5,
            ]);
            imgui::Image::new(texture, size).build(ui);
            if let Some(overlay) = overlay {
                ui.get_window_draw_list()
                    .add_image(overlay, ui.item_rect_min(), ui.item_rect_max())
                    .build();
            }
            if ui.is_item_clicked() {
                e.game_capture = true;
            }
            if !ui.is_window_focused() || ui.is_key_pressed(imgui::Key::Escape) {
                e.game_capture = false;
            }
            ui.set_cursor_pos([p[0], p[1] + image_height + 4.]);
            clipped(
                ui,
                &format!(
                    "{} x {}  |  {}",
                    dimensions[0],
                    dimensions[1],
                    if e.game_capture {
                        "Keyboard active - Esc releases"
                    } else {
                        "Click Game to control"
                    }
                ),
                region[0],
            );
            if ui.is_item_hovered() {
                ui.tooltip_text(if let Some(frame) = &e.native_frame {
                    format!(
                        "Pad {:04X} / Frame {} / Actors {} / Audio {}/{} / HUD dropped {}",
                        frame.buttons,
                        frame.number,
                        frame.actor_count,
                        frame.audio_voices,
                        frame.audio_pending,
                        frame.stats[4]
                    )
                } else if let Some(frame) = &e.game_frame {
                    format!(
                        "Pad {:04X} / VBlank {} / Cycles {}",
                        frame.buttons, frame.vsyncs, frame.cycles
                    )
                } else {
                    String::new()
                });
            }
            let pads=if e.game_capture && e.game_error.is_none(){e.sample_controls()}else{e.controls.clear_motion();Default::default()};
            e.set_controls(pads);
        } else {
            ui.dummy([0., region[1] * 0.35]);
            ui.text_wrapped(if e.playing {
                if e.active_play_runtime == crate::play::Runtime::NativePc {
                    "Connecting to the Native PC runtime..."
                } else {
                    "Connecting to the PSX display..."
                }
            } else if e.job.is_some() {
                "Compiling C++ gameplay and scene..."
            } else {
                "Press Play to run the selected runtime."
            });
        }
    });
    if !visible {
        e.game_capture = false;
        e.set_buttons(0);
    }
}
#[cfg(test)]
mod interaction_tests {
    use super::*;

    #[test]
    fn spline_scene_draw_drag_undo_and_reopen() {
        let mut context = crate::gui::tests::imgui_context();
        configure_input(context.io_mut());
        context.io_mut().display_size = [1200., 800.];
        context.io_mut().delta_time = 1. / 60.;
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][###Scene]\nPos=10,10\nSize=1100,700\nCollapsed=0\n");
        let root = crate::workspace::tests::temp("spline-scene");
        let project =
            crate::workspace::create(&root, "Spline", crate::workspace::Template::Basic).unwrap();
        let mut editor = Editor::open(project).unwrap();
        editor.auto_build = false;
        editor.view = crate::viewport::View {
            distance: 20.,
            ..Default::default()
        };
        editor.action("create-3d-spline");
        let index = editor.selected.unwrap();
        let actor = editor.scene.actors[index].id;
        editor.scene.actors[index].rotation = [10., 30., 0.];
        editor.scene.actors[index].scale = [1.3, 1., 0.8];
        editor.changed();
        let frame = |ctx: &mut imgui::Context, e: &mut Editor| {
            scene_view(
                ctx.frame(),
                e,
                imgui::TextureId::new(1),
                imgui::TextureId::new(2),
                [960., 600.],
            );
            ctx.render();
        };
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        let center = script_control("3D Scene image").unwrap();
        let size = editor.scene_panel_size;
        let scale = (size[0] / 960.).max(size[1] / 600.);
        let world = editor.scene.world_matrix(index);
        let view = editor.view;
        let screen = |p| {
            let p = crate::viewport::project(&view, world.point(p));
            [
                center[0] + (p[0] - 480.) * scale,
                center[1] + (p[1] - 300.) * scale,
            ]
        };
        let curve = |e: &Editor| e.mesh_editor.doc.as_ref().unwrap().spline.clone().unwrap();
        let point = [2., 0., 5.];
        context.io_mut().add_mouse_pos_event(screen(point));
        context.io_mut().add_key_event(imgui::Key::ModShift, true);
        frame(&mut context, &mut editor);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(&mut context, &mut editor);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        context.io_mut().add_key_event(imgui::Key::ModShift, false);
        frame(&mut context, &mut editor);
        let appended = curve(&editor);
        assert_eq!(appended.points.len(), 3, "{:?}", editor.mesh_editor.error);
        // ImGui rounds the supplied mouse position to whole screen pixels.
        let on_target = |actual: [f32; 3], expected| {
            actual[1].abs() < 0.0001
                && screen(actual)
                    .iter()
                    .zip(screen(expected))
                    .all(|(a, b)| (a - b).abs() < 1.5)
        };
        assert!(on_target(appended.points[2].position, point));
        let moved = [3.5, 0., 4.];
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(&mut context, &mut editor);
        context.io_mut().add_mouse_pos_event(screen(moved));
        frame(&mut context, &mut editor);
        assert_eq!(curve(&editor), appended, "drag commits once on release");
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        frame(&mut context, &mut editor);
        let edited = curve(&editor);
        assert!(on_target(edited.points[2].position, moved), "{edited:?}");
        crate::mesh_editor::undo(&mut editor, false).unwrap();
        assert_eq!(curve(&editor), appended);
        crate::mesh_editor::undo(&mut editor, true).unwrap();
        assert!(editor.save());
        let reopened = crate::scene::Scene::load(&editor.scene_path()).unwrap();
        let index = reopened.actor_index(actor).unwrap();
        let doc = reopened.actors[index]
            .editable_mesh
            .as_ref()
            .unwrap()
            .document
            .as_ref()
            .unwrap();
        assert_eq!(doc.spline.as_ref(), Some(&edited));
        let catalog = crate::scripts::catalog(&root).unwrap();
        let registry = crate::scripts::declaration_registry(&root).unwrap();
        let header = crate::project::scene_header_with_registry(
            &reopened, &catalog, &reopened, true, &reopened, &registry,
        )
        .unwrap();
        assert!(header.contains("MeshGeometry"));
        drop(editor);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn camera_speed_dropdown_changes_navigation_and_preserves_scene_data() {
        let mut context = crate::gui::tests::imgui_context();
        configure_input(context.io_mut());
        context.set_ini_filename(None);
        context.io_mut().display_size = [1200., 800.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][###Scene]\nPos=10,10\nSize=1100,700\nCollapsed=0\n");
        let root = crate::workspace::tests::temp("camera-speed-dropdown");
        let mut editor = Editor::new(root.clone());
        editor.auto_build = false;
        editor.view = Default::default();
        let scene = editor.scene.clone();
        let dirty = editor.dirty;
        let undo = (editor.can_undo_scene(), editor.can_redo_scene());
        fn frame(context: &mut imgui::Context, editor: &mut Editor) {
            clear_script_controls();
            let ui = context.frame();
            scene_view(
                ui,
                editor,
                imgui::TextureId::new(999),
                imgui::TextureId::new(1000),
                [960., 600.],
            );
            context.render();
        }
        fn click(context: &mut imgui::Context, editor: &mut Editor, point: [f32; 2]) {
            context.io_mut().add_mouse_pos_event(point);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, true);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, false);
            frame(context, editor);
        }
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        let menu = script_control("Camera Speed Menu").unwrap();
        click(&mut context, &mut editor, menu);
        // Popups at the right edge settle their auto-fit position on the next frame.
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        let slider = script_control("Camera Speed").expect("Camera Speed dropdown opens");
        click(&mut context, &mut editor, [slider[0] + 80., slider[1]]);
        assert!(
            editor.view.camera_speed_level() > 6.,
            "level={}, slider={slider:?}, current={:?}",
            editor.view.camera_speed_level(),
            script_control("Camera Speed")
        );
        let scalar = script_control("Camera Speed Scalar").unwrap();
        context.io_mut().add_mouse_pos_event(scalar);
        frame(&mut context, &mut editor);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(&mut context, &mut editor);
        context
            .io_mut()
            .add_mouse_pos_event([scalar[0] + 60., scalar[1]]);
        frame(&mut context, &mut editor);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        frame(&mut context, &mut editor);
        assert!(editor.view.camera_speed_scalar > 1.);
        let toggle = script_control("Distance Based Camera Speed").unwrap();
        click(&mut context, &mut editor, toggle);
        assert!(editor.view.distance_scaled_speed);
        let chosen = (editor.view.fly_speed, editor.view.camera_speed_scalar);
        editor.action("reset-view");
        assert_eq!(
            (editor.view.fly_speed, editor.view.camera_speed_scalar),
            chosen
        );
        assert!(editor.view.distance_scaled_speed);
        context.io_mut().add_key_event(imgui::Key::Escape, true);
        frame(&mut context, &mut editor);
        context.io_mut().add_key_event(imgui::Key::Escape, false);
        frame(&mut context, &mut editor);
        let before = editor.view;
        context.io_mut().add_mouse_pos_event([300., 330.]);
        frame(&mut context, &mut editor);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Right, true);
        frame(&mut context, &mut editor);
        context.io_mut().add_mouse_wheel_event([0., -1.]);
        frame(&mut context, &mut editor);
        assert!(editor.view.fly_speed < before.fly_speed);
        assert_eq!(
            editor.view.center, before.center,
            "Speed wheel must not dolly"
        );
        assert_eq!(editor.view.camera_speed_scalar, before.camera_speed_scalar);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Right, false);
        frame(&mut context, &mut editor);
        let menu = script_control("Camera Speed Menu").unwrap();
        click(&mut context, &mut editor, menu);
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        let reset = script_control("Reset Speed").unwrap();
        click(&mut context, &mut editor, reset);
        assert_eq!(editor.view.fly_speed, 5.);
        assert_eq!(editor.view.camera_speed_scalar, 1.);
        assert!(!editor.view.distance_scaled_speed);
        assert_eq!(editor.scene, scene);
        assert_eq!(editor.dirty, dirty);
        assert_eq!((editor.can_undo_scene(), editor.can_redo_scene()), undo);
        drop(editor);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn hierarchy_double_click_frames_and_rename_respects_focus_and_outside_clicks() {
        let mut context = crate::gui::tests::imgui_context();
        configure_input(context.io_mut());
        context.io_mut().display_size = [900., 650.];
        context.io_mut().delta_time = 1. / 60.;
        context.io_mut().config_flags |= imgui::ConfigFlags::NAV_ENABLE_KEYBOARD;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][###Hierarchy]\nPos=10,10\nSize=360,600\nCollapsed=0\n");
        let mut editor = Editor::new(crate::workspace::tests::temp("hierarchy-navigation"));
        editor.auto_build = false;
        let index = 1;
        let actor = editor.scene.actors[index].id;
        editor.scene.actors[index].position = [8., 3., -2.];
        let mut child = crate::scene::Actor::cube("Nested actor".into());
        child.logical_parent = Some(actor);
        let child_id = child.id;
        editor.scene.actors.push(child);
        editor.scene.sync_actor_components();
        editor.select_actor(None);
        let mut other_text = String::new();

        fn frame(ctx: &mut imgui::Context, e: &mut Editor, other_text: &mut String) {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            let ui = ctx.frame();
            hierarchy(ui, e);
            ui.window("Other panel")
                .position([400., 10.], Condition::Always)
                .size([400., 500.], Condition::Always)
                .build(|| {
                    ui.input_text("Other text", other_text).build();
                    record_script_control(ui, "Other text");
                });
            ctx.render();
        }
        fn click_at(
            ctx: &mut imgui::Context,
            e: &mut Editor,
            other_text: &mut String,
            point: [f32; 2],
            button: imgui::MouseButton,
        ) {
            ctx.io_mut().add_mouse_pos_event(point);
            frame(ctx, e, other_text);
            ctx.io_mut().add_mouse_button_event(button, true);
            frame(ctx, e, other_text);
            ctx.io_mut().add_mouse_button_event(button, false);
            frame(ctx, e, other_text);
        }
        fn key(ctx: &mut imgui::Context, e: &mut Editor, other_text: &mut String, key: imgui::Key) {
            ctx.io_mut().add_key_event(key, true);
            frame(ctx, e, other_text);
            ctx.io_mut().add_key_event(key, false);
            frame(ctx, e, other_text);
            frame(ctx, e, other_text);
        }
        let point = |label: &str| SCRIPT_BUTTONS.with(|buttons| buttons.borrow()[label]);
        for _ in 0..3 {
            frame(&mut context, &mut editor, &mut other_text);
        }
        let row = point(&format!("Hierarchy actor {actor}"));
        let before = editor.view.center;
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            row,
            imgui::MouseButton::Left,
        );
        assert_eq!(editor.selected, Some(index));
        assert_eq!(editor.view.center, before, "Single click only selects");
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            row,
            imgui::MouseButton::Left,
        );
        assert_eq!(
            editor.view.center,
            editor.scene.world_matrix(index).point([0.; 3])
        );
        assert!(
            editor.actor_rename.is_none(),
            "Double click frames, never renames"
        );
        assert!(editor.rename.is_none());

        key(&mut context, &mut editor, &mut other_text, imgui::Key::R);
        assert!(
            editor.actor_rename.is_none(),
            "R is not a Hierarchy rename shortcut"
        );
        key(&mut context, &mut editor, &mut other_text, imgui::Key::F2);
        assert!(editor.actor_rename.is_some());
        assert!(context.io().want_text_input);
        for c in "Renamed actor".chars() {
            context.io_mut().add_input_character(c);
        }
        frame(&mut context, &mut editor, &mut other_text);
        // An ordinary click into another input commits and gives that field focus.
        let other_input = point("Other text");
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            other_input,
            imgui::MouseButton::Left,
        );
        assert!(editor.actor_rename.is_none());
        assert_eq!(editor.scene.actors[index].name, "Renamed actor");
        context.io_mut().add_input_character('x');
        frame(&mut context, &mut editor, &mut other_text);
        assert_eq!(
            other_text, "x",
            "Dismissal must not consume the destination click"
        );
        key(&mut context, &mut editor, &mut other_text, imgui::Key::F2);
        assert!(
            editor.actor_rename.is_none(),
            "Another text field owns its keyboard input"
        );
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            [500., 300.],
            imgui::MouseButton::Left,
        );
        key(&mut context, &mut editor, &mut other_text, imgui::Key::F2);
        assert!(editor.actor_rename.is_none(), "F2 requires Hierarchy focus");

        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            row,
            imgui::MouseButton::Left,
        );
        editor.playing = true;
        key(&mut context, &mut editor, &mut other_text, imgui::Key::F2);
        assert!(editor.actor_rename.is_none(), "Play prohibits rename");
        editor.playing = false;
        let search = point("Hierarchy search");
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            search,
            imgui::MouseButton::Left,
        );
        key(&mut context, &mut editor, &mut other_text, imgui::Key::F2);
        assert!(
            editor.actor_rename.is_none(),
            "Hierarchy search owns its text keys"
        );

        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            row,
            imgui::MouseButton::Left,
        );
        key(&mut context, &mut editor, &mut other_text, imgui::Key::F2);
        for c in "Discard this".chars() {
            context.io_mut().add_input_character(c);
        }
        frame(&mut context, &mut editor, &mut other_text);
        key(
            &mut context,
            &mut editor,
            &mut other_text,
            imgui::Key::Escape,
        );
        assert!(editor.actor_rename.is_none());
        assert_eq!(editor.scene.actors[index].name, "Renamed actor");
        key(&mut context, &mut editor, &mut other_text, imgui::Key::F2);
        for c in "   ".chars() {
            context.io_mut().add_input_character(c);
        }
        frame(&mut context, &mut editor, &mut other_text);
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            [120., 480.],
            imgui::MouseButton::Left,
        );
        assert!(
            editor.actor_rename.is_none(),
            "Empty rename still dismisses"
        );
        assert_eq!(editor.scene.actors[index].name, "Renamed actor");

        // The context command stays available and does not dismiss on its opening click.
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            row,
            imgui::MouseButton::Right,
        );
        frame(&mut context, &mut editor, &mut other_text);
        let rename_menu = point("Hierarchy Rename");
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            rename_menu,
            imgui::MouseButton::Left,
        );
        frame(&mut context, &mut editor, &mut other_text);
        frame(&mut context, &mut editor, &mut other_text);
        frame(&mut context, &mut editor, &mut other_text);
        assert!(editor.actor_rename.is_some());
        assert!(
            context.io().want_text_input,
            "The context command focuses its input; pending={}, active={}, controls={:?}",
            editor.actor_rename_focus,
            unsafe { imgui::sys::igGetActiveID() },
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow().keys().cloned().collect::<Vec<_>>())
        );
        for c in "Context name".chars() {
            context.io_mut().add_input_character(c);
        }
        frame(&mut context, &mut editor, &mut other_text);
        key(
            &mut context,
            &mut editor,
            &mut other_text,
            imgui::Key::Enter,
        );
        assert!(editor.actor_rename.is_none());
        assert_eq!(editor.scene.actors[index].name, "Context name");

        key(&mut context, &mut editor, &mut other_text, imgui::Key::F2);
        assert!(editor.actor_rename.is_some());
        // A later-rendered navigation panel may clear the active ID after this
        // input's draw call, leaving no deactivation event on the following frame.
        unsafe {
            imgui::sys::igClearActiveID();
            imgui::sys::igSetWindowFocus_Str(c"Other panel".as_ptr());
        }
        frame(&mut context, &mut editor, &mut other_text);
        assert!(
            editor.actor_rename.is_none(),
            "Lost window focus must close rename"
        );
        frame(&mut context, &mut editor, &mut other_text);
        let leaf = point(&format!("Hierarchy actor {child_id}"));
        editor.view.center = [500.; 3];
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            leaf,
            imgui::MouseButton::Left,
        );
        click_at(
            &mut context,
            &mut editor,
            &mut other_text,
            leaf,
            imgui::MouseButton::Left,
        );
        assert_eq!(editor.selected_actor, Some(child_id));
        assert_ne!(
            editor.view.center, [500.; 3],
            "Leaf rows also frame on double click"
        );
        assert!(editor.actor_rename.is_none());
    }

    /// An actor picked in the Scene view is the Hierarchy's selection too: its
    /// row is highlighted (a child as well as a root), scrolled into view when
    /// it was off screen, and empty space clears the highlight.
    #[test]
    fn scene_view_picks_select_and_reveal_the_hierarchy_row() {
        let mut context = crate::gui::tests::imgui_context();
        configure_input(context.io_mut());
        context.io_mut().display_size = [900., 650.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][###Hierarchy]\nPos=10,10\nSize=360,600\nCollapsed=0\n");
        let root = crate::workspace::tests::temp("hierarchy-scene-pick");
        let mut editor = Editor::new(root.clone());
        editor.auto_build = false;
        editor.scene.actors.clear();
        editor.catalog = crate::mcp_tests::actor_catalog();
        editor.class_registry =
            crate::blueprint::registry_from_catalog(&editor.root, &editor.catalog);
        editor.registry_revision += 1;
        editor.create_actor("epok::Actor3D");
        let player = editor.selected_actor.unwrap();
        editor.create_actor_under("epok::Actor3D", Some(player));
        let visual = editor.selected_actor.unwrap();
        for _ in 0..60 {
            editor.create_actor("epok::Actor3D");
        }
        let last = editor.selected_actor.unwrap();
        editor.select_actor(None);

        fn frame(ctx: &mut imgui::Context, e: &mut Editor) {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            let ui = ctx.frame();
            hierarchy(ui, e);
            ctx.render();
        }
        // What the Scene view does with a pick, without rendering the scene.
        fn pick(ctx: &mut imgui::Context, e: &mut Editor, id: Option<uuid::Uuid>) {
            let picked = id.map(|id| (e.scene.actor_index(id).unwrap(), id));
            e.select_picked(picked);
            e.reveal_selected = e.selected.is_some();
            for _ in 0..4 {
                frame(ctx, e);
            }
        }
        let highlighted = |id: uuid::Uuid| script_control(&format!("Hierarchy highlighted {id}"));
        for _ in 0..3 {
            frame(&mut context, &mut editor);
        }
        // The picked child, not a row selected earlier in the Hierarchy.
        editor.select_actor(Some(player));
        pick(&mut context, &mut editor, Some(visual));
        assert_eq!(editor.selected_actor, Some(visual));
        assert_eq!(editor.selected, editor.scene.actor_index(visual));
        assert!(
            highlighted(visual).is_some(),
            "the picked child is highlighted"
        );
        assert!(highlighted(player).is_none(), "the previous row is not");
        // A row far below the fold is scrolled into the 600 px panel.
        let before = script_control(&format!("Hierarchy actor {last}")).unwrap();
        assert!(
            before[1] > 610.,
            "the last row starts off screen: {before:?}"
        );
        pick(&mut context, &mut editor, Some(last));
        let row = highlighted(last).expect("the picked root is highlighted");
        assert!(
            (10. ..610.).contains(&row[1]),
            "scrolled into view: {row:?}"
        );
        // Empty space clears the selection and the highlight.
        pick(&mut context, &mut editor, None);
        assert!(editor.selected.is_none() && editor.selected_actor.is_none());
        assert!(highlighted(last).is_none());
        drop(context);
        let _ = std::fs::remove_dir_all(root);
    }

    /// The actor menu keeps Save as Dungeon Room in place, disabled on a leaf,
    /// and what its Actor submenu creates becomes the clicked actor's child.
    #[test]
    fn actor_context_menu_disables_leaf_room_and_creates_children() {
        let mut context = crate::gui::tests::imgui_context();
        configure_input(context.io_mut());
        context.io_mut().display_size = [900., 650.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][###Hierarchy]\nPos=10,10\nSize=360,600\nCollapsed=0\n");
        let root = crate::workspace::tests::temp("hierarchy-actor-menu");
        let mut editor = Editor::new(root.clone());
        editor.auto_build = false;
        editor.scene.actors.clear();
        editor.catalog = crate::mcp_tests::actor_catalog();
        editor.class_registry =
            crate::blueprint::registry_from_catalog(&editor.root, &editor.catalog);
        editor.registry_revision += 1;
        editor.create_actor("epok::Actor3D");
        let hero = editor.selected_actor.unwrap();
        editor.select_actor(None);

        fn frame(ctx: &mut imgui::Context, e: &mut Editor) {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            let ui = ctx.frame();
            hierarchy(ui, e);
            ctx.render();
        }
        fn hover(ctx: &mut imgui::Context, e: &mut Editor, point: [f32; 2]) {
            ctx.io_mut().add_mouse_pos_event(point);
            for _ in 0..10 {
                frame(ctx, e);
            }
        }
        fn click_at(
            ctx: &mut imgui::Context,
            e: &mut Editor,
            point: [f32; 2],
            button: imgui::MouseButton,
        ) {
            hover(ctx, e, point);
            ctx.io_mut().add_mouse_button_event(button, true);
            frame(ctx, e);
            ctx.io_mut().add_mouse_button_event(button, false);
            frame(ctx, e);
            frame(ctx, e);
        }
        let point = |label: &str| {
            SCRIPT_BUTTONS
                .with(|buttons| buttons.borrow().get(label).copied())
                .unwrap_or_else(|| {
                    panic!(
                        "{label} was not drawn; drawn: {:?}",
                        script_control_labels()
                    )
                })
        };
        for _ in 0..3 {
            frame(&mut context, &mut editor);
        }
        let row = point(&format!("Hierarchy actor {hero}"));
        click_at(&mut context, &mut editor, row, imgui::MouseButton::Right);
        let save_room = point("Hierarchy Save as Dungeon Room");
        click_at(
            &mut context,
            &mut editor,
            save_room,
            imgui::MouseButton::Left,
        );
        assert!(
            script_control("Hierarchy Duplicate").is_some(),
            "A leaf's Save as Dungeon Room is disabled, so clicking it keeps the menu open"
        );

        let count = editor.scene.actors.len();
        hover(&mut context, &mut editor, point("Create Actor menu"));
        hover(&mut context, &mut editor, point("Create group 3D"));
        let class = point("Create epok::Actor3D");
        click_at(&mut context, &mut editor, class, imgui::MouseButton::Left);
        assert!(editor.last_error.is_none(), "{:?}", editor.last_error);
        assert_eq!(editor.scene.actors.len(), count + 1);
        let child = editor.selected_actor.unwrap();
        assert_ne!(child, hero);
        let index = editor.scene.actor_index(child).unwrap();
        assert_eq!(editor.scene.actors[index].logical_parent, Some(hero));
        drop(editor);
        if root.exists() {
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    /// Shift+click and Ctrl+click select several Hierarchy rows, every one of
    /// them highlighted; the actor menu then acts on all of them, and Select
    /// Children is disabled on a leaf.
    #[test]
    fn hierarchy_multi_selection_highlights_rows_and_menu_commands_take_all_of_it() {
        use std::collections::BTreeSet;
        let mut context = crate::gui::tests::imgui_context();
        configure_input(context.io_mut());
        context.io_mut().display_size = [900., 650.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][###Hierarchy]\nPos=10,10\nSize=360,600\nCollapsed=0\n");
        let root = crate::workspace::tests::temp("hierarchy-multi-selection");
        let mut editor = Editor::new(root.clone());
        editor.auto_build = false;
        editor.scene.actors.clear();
        editor.catalog = crate::mcp_tests::actor_catalog();
        editor.class_registry =
            crate::blueprint::registry_from_catalog(&editor.root, &editor.catalog);
        editor.registry_revision += 1;
        editor.create_actor("epok::Actor3D");
        let hero = editor.selected_actor.unwrap();
        editor.create_actor("epok::Actor3D");
        let crate_actor = editor.selected_actor.unwrap();
        editor.create_actor("epok::Actor3D");
        let lamp = editor.selected_actor.unwrap();
        editor.create_actor_under("epok::Actor3D", Some(hero));
        let child = editor.selected_actor.unwrap();
        editor.select_actor(None);

        fn frame(ctx: &mut imgui::Context, e: &mut Editor) {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            let ui = ctx.frame();
            hierarchy(ui, e);
            ctx.render();
        }
        fn click_at(
            ctx: &mut imgui::Context,
            e: &mut Editor,
            point: [f32; 2],
            button: imgui::MouseButton,
            modifier: Option<imgui::Key>,
        ) {
            if let Some(modifier) = modifier {
                ctx.io_mut().add_key_event(modifier, true);
            }
            ctx.io_mut().add_mouse_pos_event(point);
            for _ in 0..10 {
                frame(ctx, e);
            }
            ctx.io_mut().add_mouse_button_event(button, true);
            frame(ctx, e);
            ctx.io_mut().add_mouse_button_event(button, false);
            frame(ctx, e);
            if let Some(modifier) = modifier {
                ctx.io_mut().add_key_event(modifier, false);
            }
            frame(ctx, e);
        }
        let point = |label: &str| {
            SCRIPT_BUTTONS
                .with(|buttons| buttons.borrow().get(label).copied())
                .unwrap_or_else(|| {
                    panic!(
                        "{label} was not drawn; drawn: {:?}",
                        script_control_labels()
                    )
                })
        };
        let row = |id: uuid::Uuid| point(&format!("Hierarchy actor {id}"));
        let highlighted = || {
            script_control_labels()
                .iter()
                .filter_map(|label| label.strip_prefix("Hierarchy highlighted "))
                .map(|id| id.parse::<uuid::Uuid>().unwrap())
                .collect::<BTreeSet<_>>()
        };
        let left = imgui::MouseButton::Left;
        let right = imgui::MouseButton::Right;
        for _ in 0..3 {
            frame(&mut context, &mut editor);
        }

        // Rows read hero, its child, crate, lamp. A plain click, then Shift.
        click_at(&mut context, &mut editor, row(child), left, None);
        click_at(
            &mut context,
            &mut editor,
            row(crate_actor),
            left,
            Some(imgui::Key::ModShift),
        );
        assert_eq!(editor.selected_actors(), vec![crate_actor, child]);
        assert_eq!(editor.selected_actor, Some(crate_actor));
        assert_eq!(highlighted(), BTreeSet::from([crate_actor, child]));
        click_at(
            &mut context,
            &mut editor,
            row(lamp),
            left,
            Some(imgui::Key::ModCtrl),
        );
        assert_eq!(editor.selected_actors(), vec![crate_actor, lamp, child]);
        assert_eq!(
            editor.selected_actor,
            Some(lamp),
            "Ctrl+click makes the actor primary"
        );
        assert_eq!(highlighted(), BTreeSet::from([crate_actor, lamp, child]));

        // Right-clicking inside the selection keeps it; Move to Map Root takes
        // every selected actor in one step.
        let before = editor.scene.clone();
        click_at(&mut context, &mut editor, row(crate_actor), right, None);
        assert_eq!(editor.selected_actors().len(), 3);
        click_at(
            &mut context,
            &mut editor,
            point("Hierarchy Move to Map Root"),
            left,
            None,
        );
        let parent =
            |e: &Editor, id| e.scene.actors[e.scene.actor_index(id).unwrap()].logical_parent;
        assert_eq!(parent(&editor, child), None);
        editor.undo_scene().unwrap();
        assert_eq!(editor.scene, before, "Moving the selection is one step");
        frame(&mut context, &mut editor);

        // Duplicate copies the three selected actors in one step.
        click_at(&mut context, &mut editor, row(crate_actor), right, None);
        click_at(
            &mut context,
            &mut editor,
            point("Hierarchy Duplicate"),
            left,
            None,
        );
        assert!(editor.last_error.is_none(), "{:?}", editor.last_error);
        assert_eq!(editor.scene.actors.len(), before.actors.len() + 3);
        assert_eq!(editor.selected_actors().len(), 3, "The copies are selected");
        let copies = highlighted();
        assert_eq!(copies.len(), 3, "Every copy is highlighted");
        assert!(copies.iter().all(|id| before.actor_index(*id).is_none()));
        editor.undo_scene().unwrap();
        assert_eq!(
            editor.scene, before,
            "Duplicating the selection is one step"
        );
        frame(&mut context, &mut editor);

        // Right-clicking outside the selection selects that actor alone. A leaf's
        // Select Children is disabled: clicking it keeps the menu open.
        editor.select_actor(Some(lamp));
        editor.toggle_actor_selection(crate_actor);
        frame(&mut context, &mut editor);
        click_at(&mut context, &mut editor, row(child), right, None);
        assert_eq!(editor.selected_actors(), vec![child]);
        click_at(
            &mut context,
            &mut editor,
            point("Hierarchy Select Children"),
            left,
            None,
        );
        assert_eq!(editor.selected_actors(), vec![child]);
        assert!(
            script_control("Hierarchy Delete").is_some(),
            "A leaf's Select Children is disabled, so clicking it keeps the menu open"
        );
        click_at(&mut context, &mut editor, [180., 500.], left, None);

        // Select Children takes the clicked actor's branch, and Delete in the
        // Hierarchy removes the whole selection in one step.
        click_at(&mut context, &mut editor, row(hero), right, None);
        click_at(
            &mut context,
            &mut editor,
            point("Hierarchy Select Children"),
            left,
            None,
        );
        assert_eq!(editor.selected_actors(), vec![hero, child]);
        assert_eq!(editor.selected_actor, Some(hero));
        assert_eq!(highlighted(), BTreeSet::from([hero, child]));
        click_at(&mut context, &mut editor, [180., 500.], left, None);
        context.io_mut().add_key_event(imgui::Key::Delete, true);
        frame(&mut context, &mut editor);
        context.io_mut().add_key_event(imgui::Key::Delete, false);
        frame(&mut context, &mut editor);
        assert_eq!(editor.scene.actors.len(), before.actors.len() - 2);
        assert!(editor.selected_actors().is_empty());
        editor.undo_scene().unwrap();
        assert_eq!(editor.scene, before, "Deleting the selection is one step");
        drop(editor);
        if root.exists() {
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    /// The Hierarchy's creation menu offers ready-made actors in every view: a
    /// Point Light from the Light submenu, a Cube under it from its own menu,
    /// and a UI Button from the 3D view.
    #[test]
    fn hierarchy_creation_menu_creates_ready_made_actors_in_every_view() {
        let mut context = crate::gui::tests::imgui_context();
        configure_input(context.io_mut());
        context.io_mut().display_size = [900., 650.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][###Hierarchy]\nPos=10,10\nSize=360,600\nCollapsed=0\n");
        let root = crate::workspace::tests::temp("hierarchy-ready-made-actors");
        let project =
            crate::workspace::create(&root, "Presets", crate::workspace::Template::Basic).unwrap();
        let mut editor = Editor::open(project).unwrap();
        editor.auto_build = false;
        editor.scene.actors.clear();
        editor.select_actor(None);
        editor.set_scene_view_mode(crate::scene_view_mode::SceneViewMode::ThreeD);

        fn frame(ctx: &mut imgui::Context, e: &mut Editor) {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            let ui = ctx.frame();
            hierarchy(ui, e);
            ctx.render();
        }
        fn hover(ctx: &mut imgui::Context, e: &mut Editor, point: [f32; 2]) {
            ctx.io_mut().add_mouse_pos_event(point);
            for _ in 0..10 {
                frame(ctx, e);
            }
        }
        fn click_at(
            ctx: &mut imgui::Context,
            e: &mut Editor,
            point: [f32; 2],
            button: imgui::MouseButton,
        ) {
            hover(ctx, e, point);
            ctx.io_mut().add_mouse_button_event(button, true);
            frame(ctx, e);
            ctx.io_mut().add_mouse_button_event(button, false);
            frame(ctx, e);
            frame(ctx, e);
        }
        let point = |label: &str| {
            SCRIPT_BUTTONS
                .with(|buttons| buttons.borrow().get(label).copied())
                .unwrap_or_else(|| {
                    panic!(
                        "{label} was not drawn; drawn: {:?}",
                        script_control_labels()
                    )
                })
        };
        let left = imgui::MouseButton::Left;
        let right = imgui::MouseButton::Right;
        let empty_space = [180., 500.];
        for _ in 0..3 {
            frame(&mut context, &mut editor);
        }

        // Every group is offered in the 3D view, not only the 3D ones.
        click_at(&mut context, &mut editor, empty_space, right);
        for menu in [
            "3D Object",
            "2D Object",
            "Light",
            "Audio",
            "Effects",
            "Physics",
            "UI",
        ] {
            point(&format!("Create {menu} menu"));
        }
        point("create-3d-empty");
        point("create-3d-camera");
        hover(&mut context, &mut editor, point("Create Light menu"));
        let point_light = point("create-3d-point-light");
        click_at(&mut context, &mut editor, point_light, left);
        assert!(editor.last_error.is_none(), "{:?}", editor.last_error);
        let light = editor.selected_actor.expect("the new light is selected");
        let index = editor.scene.actor_index(light).unwrap();
        assert_eq!(editor.scene.actors[index].name, "Point Light");
        assert_eq!(
            editor.scene.actors[index].light.as_ref().unwrap().kind,
            crate::lighting::LightType::Point
        );

        // The same items on an actor's menu create its children.
        click_at(
            &mut context,
            &mut editor,
            point(&format!("Hierarchy actor {light}")),
            right,
        );
        hover(&mut context, &mut editor, point("Create 3D Object menu"));
        let cube = point("create-3d-cube");
        click_at(&mut context, &mut editor, cube, left);
        assert!(editor.last_error.is_none(), "{:?}", editor.last_error);
        let child = editor.selected_actor.unwrap();
        assert_ne!(child, light);
        let index = editor.scene.actor_index(child).unwrap();
        assert_eq!(editor.scene.actors[index].logical_parent, Some(light));
        assert_eq!(editor.scene.actors[index].kind, "Mesh");

        // A UI widget picked in the 3D view switches the Scene window to UI.
        click_at(&mut context, &mut editor, empty_space, right);
        hover(&mut context, &mut editor, point("Create UI menu"));
        let button = point("ui-button");
        click_at(&mut context, &mut editor, button, left);
        assert_eq!(
            editor.scene_view_mode,
            crate::scene_view_mode::SceneViewMode::UI
        );
        assert!(editor.scene.actors.iter().any(|a| a.name == "Button"));
        drop(editor);
        if root.exists() {
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn build_menu_runs_lighting_in_background_and_clears_the_stale_warning() {
        let mut context = crate::gui::tests::imgui_context();
        context.set_ini_filename(None);
        context.io_mut().display_size = [1000., 700.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        let root = crate::workspace::tests::temp("build-lighting-menu");
        let mut editor = Editor::new(root.clone());
        editor.auto_build = false;
        editor.scene = crate::lighting::tests::shadow_scene();
        editor.changed();
        assert!(!crate::lighting_editor::needs_rebuild(&editor));
        let saved = editor.scene.bake.clone();
        editor.scene.actors[1].lighting.static_geometry = false;
        editor.scene.actors[1].lighting.receive = crate::lighting::Receive::Realtime;
        editor.changed();
        assert!(crate::lighting_editor::needs_rebuild(&editor));
        assert!(editor.bake_job.is_none());

        fn frame(context: &mut imgui::Context, editor: &mut Editor) {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            let ui = context.frame();
            ui.main_menu_bar(|| build_menu(ui, editor));
            ui.window("Scene lighting status")
                .position([10., 80.], Condition::Always)
                .size([700., 200.], Condition::Always)
                .build(|| {
                    crate::lighting_editor::preview_status(ui, editor);
                });
            context.render();
        }
        fn click(context: &mut imgui::Context, editor: &mut Editor, label: &str) {
            frame(context, editor);
            frame(context, editor);
            let point = SCRIPT_BUTTONS.with(|buttons| buttons.borrow()[label]);
            context.io_mut().add_mouse_pos_event(point);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, true);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, false);
            frame(context, editor);
        }
        fn finish_bake(editor: &mut Editor) {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while editor.bake_job.is_some() {
                assert!(
                    std::time::Instant::now() < deadline,
                    "Lighting worker timed out"
                );
                crate::lighting_editor::poll(editor);
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
        frame(&mut context, &mut editor);
        SCRIPT_BUTTONS
            .with(|buttons| assert!(buttons.borrow().contains_key("Lighting needs rebuilding")));
        click(&mut context, &mut editor, "Build menu");
        click(&mut context, &mut editor, "Build Lighting");
        assert!(editor.bake_job.is_some());
        assert_eq!(
            editor.scene.bake, saved,
            "The menu must only start the worker"
        );
        assert!(!crate::lighting_editor::can_start_bake(&editor));
        finish_bake(&mut editor);
        assert!(editor.bake_current && editor.view_dirty);
        assert!(!crate::lighting_editor::needs_rebuild(&editor));
        frame(&mut context, &mut editor);
        SCRIPT_BUTTONS
            .with(|buttons| assert!(!buttons.borrow().contains_key("Lighting needs rebuilding")));

        let rebuilt = editor.scene.bake.clone();
        crate::lighting_editor::start_bake(&mut editor);
        editor.scene.actors[2].position[0] += 1.;
        editor.changed();
        finish_bake(&mut editor);
        assert_eq!(
            editor.scene.bake, rebuilt,
            "Edits made while baking must discard outdated results"
        );
        assert!(crate::lighting_editor::needs_rebuild(&editor));
        assert!(
            editor
                .logs
                .iter()
                .any(|log| log.contains("Result discarded"))
        );
        drop(editor);
        if root.exists() {
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn inspector_header_class_editing_and_mesh_selection_follow_actor_ownership() {
        let mut context = crate::gui::tests::imgui_context();
        context.io_mut().display_size = [1000., 1500.];
        context.io_mut().delta_time = 1. / 60.;
        theme(context.style_mut());
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][Inspector]\nPos=0,0\nSize=380,1400\nCollapsed=0\n");
        let root = crate::workspace::tests::temp("inspector-ownership");
        std::fs::create_dir_all(root.join("assets/scripts")).unwrap();
        std::fs::create_dir_all(root.join("assets/Meshes")).unwrap();
        let source = root.join("assets/scripts/Actors.hpp");
        std::fs::write(&source, "// Project Actor declaration\n").unwrap();
        let mut editor = Editor::new(root.clone());
        editor.auto_build = false;
        editor.scene.actors.clear();
        editor.class_registry = crate::actor_document::tests::registry();
        let mut class = crate::actor_document::tests::class(
            "project-actor",
            "ProjectActor",
            Some(crate::object_model::ACTOR3D_ID),
        );
        class.source.file = source;
        editor
            .class_registry
            .classes
            .insert(class.id.clone(), class);
        editor.registry_revision += 1;
        editor.create_actor("epok::Actor3D");
        editor.add_actor_component(editor.selected_actor.unwrap(), "epok::Mesh3DComponent");
        let asset = crate::mesh::create(
            &root,
            "assets/Meshes/Ramp.epokasset",
            &crate::mesh::tests::shape("Ramp"),
        )
        .unwrap();
        let index = crate::assets::scan(&root, &mut Default::default());
        editor.assets.adopt(index, Default::default());
        fn frame(context: &mut imgui::Context, editor: &mut Editor) {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            inspector(context.frame(), editor);
            context.render();
        }
        fn click(context: &mut imgui::Context, editor: &mut Editor, label: &str) {
            frame(context, editor);
            frame(context, editor);
            let point = SCRIPT_BUTTONS.with(|buttons| {
                *buttons
                    .borrow()
                    .get(label)
                    .unwrap_or_else(|| panic!("Missing control {label}"))
            });
            context.io_mut().add_mouse_pos_event(point);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, true);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, false);
            frame(context, editor);
            frame(context, editor);
        }
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        SCRIPT_BUTTONS.with(|buttons| {
            let buttons = buttons.borrow();
            assert!(!buttons.contains_key("Edit C++ Class"));
            let [active, static_flag, name] =
                ["Active", "Static", "Actor name"].map(|key| buttons[key]);
            assert!(active[0] < static_flag[0] && static_flag[0] < name[0]);
            assert!((active[1] - name[1]).abs() < 2. && (static_flag[1] - name[1]).abs() < 2.);
        });
        let active = editor.scene.actors[0].active;
        click(&mut context, &mut editor, "Active");
        assert_eq!(editor.scene.actors[0].active, !active);
        let static_flag = editor.scene.actors[0].lighting.static_geometry;
        click(&mut context, &mut editor, "Static");
        assert_eq!(
            editor.scene.actors[0].lighting.static_geometry,
            !static_flag
        );
        click(&mut context, &mut editor, "Mesh");
        click(&mut context, &mut editor, "assets/Meshes/Ramp.epokasset");
        assert_eq!(
            editor.scene.actors[0].editable_mesh.as_ref().unwrap().asset,
            asset
        );
        click(&mut context, &mut editor, "Mesh");
        click(&mut context, &mut editor, "Engine / Cube");
        assert!(editor.scene.actors[0].editable_mesh.is_none());
        assert_eq!(editor.scene.actors[0].kind, "Mesh");
        editor.scene.actors[0].class =
            crate::actor_document::ClassReference::new("ProjectActor", "project-actor");
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        SCRIPT_BUTTONS.with(|buttons| assert!(buttons.borrow().contains_key("Edit C++ Class")));
        drop(editor);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn add_component_cpp_dialog_hides_actor_and_wrong_domain_parents() {
        let mut context = crate::gui::tests::imgui_context();
        context.io_mut().display_size = [1600., 2000.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][Inspector]\nPos=0,0\nSize=1000,1800\nCollapsed=0\n");
        let root = crate::workspace::tests::temp("component-parent-dialog");
        let mut editor = Editor::new(root.clone());
        editor.auto_build = false;
        editor.scene.actors.clear();
        editor.class_registry = crate::actor_document::tests::registry();
        editor.registry_revision += 1;
        editor.create_actor("epok::Actor3D");
        fn frame(context: &mut imgui::Context, editor: &mut Editor) {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            let ui = context.frame();
            inspector(ui, editor);
            script_creation_dialog(ui, editor);
            crate::blueprint_workflow::draw(ui, editor);
            context.render();
        }
        fn click(context: &mut imgui::Context, editor: &mut Editor, label: &str) {
            frame(context, editor);
            frame(context, editor);
            let point = SCRIPT_BUTTONS.with(|buttons| buttons.borrow()[label]);
            context.io_mut().add_mouse_pos_event(point);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, true);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, false);
            frame(context, editor);
            frame(context, editor);
        }
        click(&mut context, &mut editor, "Add Component");
        SCRIPT_BUTTONS.with(|buttons| {
            let buttons = buttons.borrow();
            assert!(buttons.contains_key("epok::AudioComponent"));
            assert!(buttons.contains_key("Create Blueprint ActorComponent..."));
            assert!(!buttons.contains_key("epok::SceneComponent3D"));
            assert!(!buttons.contains_key("epok::Actor3D"));
        });
        click(&mut context, &mut editor, "Create C++ ActorComponent...");
        let assert_component_parents = || {
            SCRIPT_BUTTONS.with(|buttons| {
                let buttons = buttons.borrow();
                assert!(buttons.contains_key("epok::ActorComponent"));
                assert!(buttons.contains_key("epok::AudioComponent"));
                for hidden in [
                    "epok::Actor",
                    "epok::Actor3D",
                    "epok::Actor2D",
                    "epok::UIActor",
                    "epok::SceneComponent2D",
                    "epok::UIComponent",
                    "epok::SceneScriptActor",
                ] {
                    assert!(!buttons.contains_key(hidden), "unexpected parent {hidden}");
                }
            })
        };
        assert_component_parents();
        click(&mut context, &mut editor, "Cancel");
        editor.action("new-script");
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        SCRIPT_BUTTONS.with(|buttons| assert!(buttons.borrow().contains_key("epok::Actor3D")));
        click(&mut context, &mut editor, "Cancel");
        // Render the Blueprint selector against the same reflection fixture.
        editor.blueprint_creation = crate::blueprint_workflow::Creation {
            requested: true,
            context: crate::actor_scripts::CreationContext::Component(
                editor.selected_actor.unwrap(),
            ),
            parent: crate::object_model::ACTOR_COMPONENT_ID.into(),
            owner_domain: 1,
            ..Default::default()
        };
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        assert_component_parents();
        editor.blueprint_creation.search = "Actor3D".into();
        frame(&mut context, &mut editor);
        SCRIPT_BUTTONS.with(|buttons| assert!(!buttons.borrow().contains_key("epok::Actor3D")));
        editor.blueprint_creation.context = crate::actor_scripts::CreationContext::Project;
        frame(&mut context, &mut editor);
        SCRIPT_BUTTONS.with(|buttons| assert!(buttons.borrow().contains_key("epok::Actor3D")));
        drop(editor);
        if root.exists() {
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    /// The Lua dialog offers exactly the registry's Lua parents and honours the
    /// component context, like its C++ and Blueprint siblings.
    #[test]
    fn lua_creation_dialog_lists_lua_parents_and_respects_the_component_context() {
        let mut context = crate::gui::tests::imgui_context();
        context.set_ini_filename(None);
        context.io_mut().display_size = [1600., 2000.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        let root = crate::workspace::tests::temp("lua-parent-dialog");
        let mut editor = Editor::new(root.clone());
        editor.auto_build = false;
        editor.scene.actors.clear();
        editor.class_registry = crate::actor_document::tests::registry();
        editor.registry_revision += 1;
        editor.create_actor("epok::Actor3D");
        fn frame(context: &mut imgui::Context, editor: &mut Editor) {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            lua_creation_dialog(context.frame(), editor);
            context.render();
        }
        editor.action("new-lua");
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        SCRIPT_BUTTONS.with(|buttons| {
            let buttons = buttons.borrow();
            for expected in [
                "epok::Actor3D",
                "epok::ActorComponent",
                "epok::AudioComponent",
            ] {
                assert!(buttons.contains_key(expected), "missing parent {expected}");
            }
            // `epok::Object` is not blueprintable, so no provider may derive from it.
            assert!(!buttons.contains_key("epok::Object"));
        });
        editor.action("new-lua");
        editor.lua_creation_context =
            crate::actor_scripts::CreationContext::Component(editor.selected_actor.unwrap());
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        SCRIPT_BUTTONS.with(|buttons| {
            let buttons = buttons.borrow();
            assert!(buttons.contains_key("epok::ActorComponent"));
            for hidden in ["epok::Actor3D", "epok::Actor2D", "epok::UIActor"] {
                assert!(!buttons.contains_key(hidden), "unexpected parent {hidden}");
            }
        });
        drop(editor);
        if root.exists() {
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    /// The authoring round trip: the dialog writes the `.lua` asset, the catalog
    /// republishes it as a Lua class, the Inspector sees the declared defaults and
    /// the source action opens the authored file rather than generated C++.
    #[test]
    #[ignore = "Requires pinned libclang/MIPS SDK and built epok-header-tool; run explicitly after cargo build --bins"]
    fn lua_creation_dialog_creates_attaches_and_reports_rejections() {
        let mut context = crate::gui::tests::imgui_context();
        context.set_ini_filename(None);
        context.io_mut().display_size = [1280., 720.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        let root = crate::workspace::tests::temp("lua-creation-ui");
        let project =
            crate::workspace::create(&root, "Lua acceptance", crate::workspace::Template::Basic)
                .unwrap();
        let mut editor = Editor::open(project).unwrap();
        editor.auto_build = false;
        editor.selected = Some(0);
        let frame = |context: &mut imgui::Context, editor: &mut Editor| {
            SCRIPT_BUTTONS.with(|buttons| buttons.borrow_mut().clear());
            lua_creation_dialog(context.frame(), editor);
            context.render();
        };
        let click = |context: &mut imgui::Context, editor: &mut Editor, label: &str| {
            let point = SCRIPT_BUTTONS.with(|buttons| buttons.borrow()[label]);
            context.io_mut().add_mouse_pos_event(point);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, true);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, false);
            frame(context, editor);
        };
        editor.action("new-lua");
        editor.lua_name = "Guard".into();
        editor.lua_folder = "Enemies".into();
        editor.lua_parent = "epok::ActorComponent".into();
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        click(&mut context, &mut editor, "Create and Attach");
        let created = root.join("assets/scripts/Enemies/Guard.lua");
        assert!(created.is_file(), "{:?}", editor.lua_error);
        // The template's own property line, replaced by the one this test
        // reads back out of the Inspector.
        let declared = std::fs::read_to_string(&created).unwrap().replace(
            "Guard.speed = 1.0",
            "---@id 0f1d2c3b-4a59-4687-9b0c-1d2e3f405162\nGuard.health = 100.0",
        );
        std::fs::write(&created, declared).unwrap();
        editor.refresh_scripts();
        let script = editor
            .catalog
            .iter()
            .find(|s| s.name == "Guard")
            .expect("the catalog publishes the Lua class");
        assert_eq!(script.classes[0].provider, crate::lua_asset::provider());
        assert!(script.attachable(), "a component parent stays attachable");
        let properties = editor.class_registry.properties("Guard");
        let health = properties
            .iter()
            .find(|p| p.name == "health")
            .expect("declared property");
        assert_eq!(health.value_type, crate::reflection_schema::Type::Fixed);
        assert_eq!(health.default, serde_json::json!(100.0));
        // The source action opens the authored `.lua`, never the generated C++.
        let class = editor.class_registry.named("Guard").unwrap().clone();
        assert_eq!(
            crate::blueprint_workflow::class_source(&editor.root, &class),
            Some(std::fs::canonicalize(&created).unwrap())
        );
        assert!(crate::scripts::editable_class_source(&editor.root, &class).is_none());
        let engine = editor.class_registry.named("epok::ActorComponent").unwrap();
        assert!(crate::lua_asset::editable_class_source(&editor.root, engine).is_none());
        assert_eq!(editor.scene.actors[0].class.name, "epok::Actor3D");
        assert!(
            editor.scene.actors[0]
                .components
                .iter()
                .any(|c| c.class.name == "Guard"),
            "Create and Attach must attach the new component"
        );
        // A Lua diagnostic reaches the console with its source position, the way
        // a Blueprint compilation failure reports its own diagnostics.
        let valid = std::fs::read_to_string(&created).unwrap();
        std::fs::write(
            &created,
            valid.replace(
                "function Guard:begin_play()\nend",
                "function Guard:begin_play()\n    local t = {}\nend",
            ),
        )
        .unwrap();
        editor.refresh_scripts();
        let reported = editor
            .logs
            .iter()
            .rev()
            .find(|line| line.contains("Guard.lua:"))
            .expect("the Lua diagnostic reaches the console");
        let position = reported.split("Guard.lua:").nth(1).unwrap();
        let (line, rest) = position.split_once(':').unwrap();
        let (column, message) = rest.split_once(':').unwrap();
        assert!(line.parse::<u32>().unwrap() >= 1, "{reported}");
        assert!(column.parse::<u32>().unwrap() >= 1, "{reported}");
        assert!(!message.trim().is_empty(), "{reported}");
        std::fs::write(&created, &valid).unwrap();
        editor.refresh_scripts();
        assert!(editor.catalog.iter().any(|s| s.name == "Guard"));

        // A duplicate name and an ineligible parent are refused with the same
        // style of message the Blueprint and C++ flows produce.
        editor.action("new-lua");
        editor.lua_name = "Guard".into();
        editor.lua_folder = "ShouldNotExist".into();
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        click(&mut context, &mut editor, "Create");
        assert!(
            editor
                .lua_error
                .as_ref()
                .unwrap()
                .contains("already exists"),
            "{:?}",
            editor.lua_error
        );
        assert!(!root.join("assets/scripts/ShouldNotExist").exists());
        assert_eq!(
            crate::lua_asset::create_in(&root, "Orphan", "", "epok::Object"),
            Err("epok::Object is not an eligible parent".into())
        );
        assert!(!root.join("assets/scripts/Orphan.lua").exists());
        drop(editor);
        if root.exists() {
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    #[ignore = "Requires pinned reflection toolchain; exercises the real ImGui Inspector and Blueprint creation dialog"]
    fn actor_blueprint_create_attach_and_add_component_show_the_assignment() {
        let mut context = crate::gui::tests::imgui_context();
        context.set_ini_filename(None);
        context.io_mut().display_size = [1600., 2000.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        context.load_ini_settings("[Window][Inspector]\nPos=0,0\nSize=1000,1800\nCollapsed=0\n");
        let root = crate::workspace::tests::temp("actor-blueprint-inspector");
        let project =
            crate::workspace::create(&root, "Actor Inspector", crate::workspace::Template::Basic)
                .unwrap();
        let mut editor = Editor::open(project).unwrap();
        editor.auto_build = false;
        editor
            .scene
            .actors
            .push(crate::scene::Actor::cube("Blue Cube".into()));
        editor.scene.sync_actor_components();
        editor.select_actor(Some(editor.scene.actors[1].id));
        let original = editor.scene.actors[1].clone();
        fn frame(context: &mut imgui::Context, editor: &mut Editor, wizard: bool) {
            let ui = context.frame();
            if wizard {
                crate::blueprint_workflow::draw(ui, editor);
            } else {
                unsafe {
                    imgui::sys::igSetNextWindowSize(
                        imgui::sys::ImVec2 { x: 1000., y: 1800. },
                        imgui::sys::ImGuiCond_Always as i32,
                    );
                }
                inspector(ui, editor);
            }
            context.render();
        }
        fn click(context: &mut imgui::Context, editor: &mut Editor, label: &str, wizard: bool) {
            frame(context, editor, wizard);
            frame(context, editor, wizard);
            let point = SCRIPT_BUTTONS.with(|buttons| {
                *buttons.borrow().get(label).unwrap_or_else(|| {
                    panic!(
                        "Missing control {label}; have {:?}",
                        buttons.borrow().keys().collect::<Vec<_>>()
                    )
                })
            });
            context.io_mut().add_mouse_pos_event(point);
            frame(context, editor, wizard);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, true);
            frame(context, editor, wizard);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, false);
            frame(context, editor, wizard);
        }
        click(&mut context, &mut editor, "Add Component", false);
        click(
            &mut context,
            &mut editor,
            "Create Blueprint ActorComponent...",
            false,
        );
        assert!(
            matches!(editor.blueprint_creation.context, crate::actor_scripts::CreationContext::Component(actor) if actor == original.id)
        );
        editor.blueprint_creation.name = "BP_Box".into();
        editor.blueprint_creation.owner_domain = 1;
        click(&mut context, &mut editor, "Create and Attach", true);
        assert!(
            editor.blueprint_creation.error.is_none(),
            "{:?}",
            editor.blueprint_creation.error
        );
        let actor = editor.scene.actors[1].clone();
        let added = actor
            .components
            .iter()
            .find(|c| c.class.name == "BP_Box")
            .expect("Created Blueprint must be attached");
        assert_eq!(actor.id, original.id);
        assert_eq!(actor.class, original.class);
        assert_eq!(actor.components.len(), original.components.len() + 1);
        let first_id = added.id;
        editor.undo_attachment(false).unwrap();
        assert_eq!(editor.scene.actors[1], original);
        editor.undo_attachment(true).unwrap();
        assert_eq!(editor.scene.actors[1], actor);
        editor.blueprint_editor = Default::default();
        click(&mut context, &mut editor, "Open Blueprint", false);
        assert_eq!(
            editor.blueprint_editor.asset.as_ref().unwrap().name,
            "BP_Box"
        );
        // The component's commands live in its section menu, not in its body.
        click(
            &mut context,
            &mut editor,
            &format!("{CODE} BP_Box (Actor Component) menu"),
            false,
        );
        click(&mut context, &mut editor, "Remove Component", false);
        assert!(
            !editor.scene.actors[1]
                .components
                .iter()
                .any(|c| c.id == first_id)
        );
        click(&mut context, &mut editor, "Add Component", false);
        click(&mut context, &mut editor, "BP_Box", false);
        assert!(editor.last_error.is_none(), "{:?}", editor.last_error);
        assert!(
            editor.scene.actors[1]
                .components
                .iter()
                .any(|c| c.class.name == "BP_Box" && c.id != first_id)
        );
        crate::blueprint_workflow::begin(
            &mut editor,
            Some(crate::object_model::ACTOR_COMPONENT_ID.into()),
        );
        editor.blueprint_creation.name = "BP_Rotate".into();
        click(&mut context, &mut editor, "Create and Attach", true);
        assert!(
            editor.blueprint_creation.error.is_none(),
            "{:?}",
            editor.blueprint_creation.error
        );
        assert!(
            editor.scene.actors[1]
                .components
                .iter()
                .any(|c| c.class.name == "BP_Rotate")
        );
        assert_eq!(editor.scene.actors[1].id, original.id);
        crate::scripts::create_in(
            &editor.root,
            "NativeCollider",
            "",
            "epok::Collider3DComponent",
            true,
        )
        .unwrap();
        editor.refresh_scripts();
        editor.attach("NativeCollider");
        assert!(editor.last_error.is_none(), "{:?}", editor.last_error);
        assert!(
            editor.scene.actors[1]
                .components
                .iter()
                .any(|c| c.class.name == "NativeCollider")
        );
        assert!(editor.save());
        let restored = crate::scene::Scene::load(&editor.scene_path()).unwrap();
        assert_eq!(restored.actors, editor.scene.actors);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    #[ignore = "Requires pinned libclang/MIPS SDK and built epok-header-tool; run explicitly after cargo build --bins"]
    fn blueprint_creation_dialog_reflects_inherits_attaches_and_undoes() {
        let mut context = crate::gui::tests::imgui_context();
        context.set_ini_filename(None);
        context.io_mut().display_size = [1280., 720.];
        context.io_mut().delta_time = 1. / 60.;
        context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        let root = crate::workspace::tests::temp("blueprint-ui");
        let project =
            crate::workspace::create(&root, "UI acceptance", crate::workspace::Template::Basic)
                .unwrap();
        let mut editor = Editor::open(project).unwrap();
        editor.auto_build = false;
        editor.selected = Some(0);
        let frame = |context: &mut imgui::Context, editor: &mut Editor| {
            script_creation_dialog(context.frame(), editor);
            context.render();
        };
        let click = |context: &mut imgui::Context, editor: &mut Editor, label: &str| {
            let point = SCRIPT_BUTTONS.with(|buttons| buttons.borrow()[label]);
            context.io_mut().add_mouse_pos_event(point);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, true);
            frame(context, editor);
            context
                .io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, false);
            frame(context, editor);
        };
        frame(&mut context, &mut editor);
        editor.action("new-script");
        editor.script_name = "Enemy".into();
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        click(&mut context, &mut editor, "Create");
        assert!(
            root.join("assets/scripts/Enemy.hpp").exists(),
            "{:?}",
            editor.script_error
        );
        let header = root.join("assets/scripts/Enemy.hpp");
        let text=std::fs::read_to_string(&header).unwrap().replace("public:","public:\n EPOK_PROPERTY(EditAnywhere) epok::Fixed health=100.0;\n EPOK_FUNCTION(BlueprintEvent) virtual void damaged(epok::Fixed amount) {health-=amount;}\n");
        std::fs::write(&header, text).unwrap();
        editor.refresh_scripts();
        editor.action("new-script");
        editor.script_name = "Boss".into();
        editor.script_folder = "Enemies/Bosses".into();
        editor.script_parent = "Enemy".into();
        editor.script_search = "enemy".into();
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        click(&mut context, &mut editor, "Create and Attach");
        assert!(
            root.join("assets/scripts/Enemies/Bosses/Boss.hpp").exists(),
            "{:?}",
            editor.script_error
        );
        assert_eq!(editor.scene.actors[0].class.name, "Boss");
        assert!(editor.scene.actors[0].class.class_id.is_some());
        assert_eq!(editor.class_registry.properties("Boss")[0].name, "health");
        assert!(editor.class_registry.ancestry("Boss").iter().any(|c| {
            c.functions
                .iter()
                .any(|f| f.name == "damaged" && f.parameters.len() == 1)
        }));
        assert!(
            !std::fs::read_to_string(root.join("assets/scripts/Enemies/Bosses/Boss.hpp"))
                .unwrap()
                .contains("override")
        );
        editor.undo_attachment(false).unwrap();
        assert!(editor.scene.actors[0].components.iter().all(|c| {
            c.class
                .class_id
                .as_deref()
                .is_some_and(crate::actor_components::native)
        }));
        editor.undo_attachment(true).unwrap();
        assert!(editor.save());
        assert_eq!(
            crate::scene::Scene::load(&editor.scene_path())
                .unwrap()
                .actors[0]
                .components,
            editor.scene.actors[0].components
        );
        // Rejected transactions leave neither half-created files nor new folders.
        editor.action("new-script");
        editor.script_name = "Boss".into();
        editor.script_folder = "ShouldNotExist".into();
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        click(&mut context, &mut editor, "Create");
        assert!(
            editor
                .script_error
                .as_ref()
                .unwrap()
                .contains("already exists")
        );
        assert!(!root.join("assets/scripts/ShouldNotExist").exists());
        click(&mut context, &mut editor, "Cancel");
        // A user abstract base is creatable, but attaching a still-abstract child
        // rolls the transaction back instead of generating suppressing overrides.
        let text = std::fs::read_to_string(&header).unwrap().replace(
            "public:",
            "public:\n EPOK_FUNCTION(BlueprintEvent) virtual void required_event() = 0;\n",
        );
        std::fs::write(&header, text).unwrap();
        editor.refresh_scripts();
        editor.action("new-script");
        editor.script_name = "AbstractChild".into();
        editor.script_parent = "Enemy".into();
        editor.script_folder = "AbstractCases".into();
        frame(&mut context, &mut editor);
        frame(&mut context, &mut editor);
        click(&mut context, &mut editor, "Create and Attach");
        assert!(
            editor
                .script_error
                .as_ref()
                .unwrap()
                .contains("pure virtual")
        );
        assert!(!root.join("assets/scripts/AbstractCases").exists());
        click(&mut context, &mut editor, "Create");
        assert!(
            editor
                .catalog
                .iter()
                .any(|s| s.name == "AbstractChild" && !s.instantiable())
        );
        drop(editor);
        std::fs::remove_dir_all(root).unwrap();
    }
    // Exercise actual Dear ImGui events and the normal editor panels without a window/GPU.
    #[test]
    fn scene_clicks_and_hierarchy_context_menu_use_real_imgui_events() {
        let mut context = crate::gui::tests::imgui_context();
        configure_input(context.io_mut());
        context.set_ini_filename(None);
        context.io_mut().display_size = [1440., 900.];
        context.io_mut().delta_time = 1. / 60.;
        context.io_mut().config_flags |=
            imgui::ConfigFlags::DOCKING_ENABLE | imgui::ConfigFlags::NAV_ENABLE_KEYBOARD;
        let font = context
            .fonts()
            .add_font(&[imgui::FontSource::DefaultFontData { config: None }]);
        context.fonts().build_rgba32_texture();
        theme(context.style_mut());
        // Render the actual Game panel without a GPU. Its image draw command
        // must fill one axis in Fit, both in Stretch, and stay integral in Integer.
        {
            let mut game = Editor::new(crate::workspace::tests::temp("game-scale-ui"));
            game.game_frame = Some(std::sync::Arc::new(crate::bridge::Frame {
                width: 640,
                height: 480,
                sequence: 1,
                buttons: 0,
                cycles: 0,
                vsyncs: 0,
                rgba: vec![],
            }));
            let texture = imgui::TextureId::new(913);
            context
                .load_ini_settings("[Window][###Game]\nPos=10,10\nSize=1000,760\nCollapsed=0\n\n");
            let mut sizes = vec![];
            for mode in crate::settings::GameScale::ALL {
                game.preferences.game_scale = mode;
                for _ in 0..2 {
                    game_view(context.frame(), &mut game, Some(texture), None);
                    context.render();
                }
                game_view(context.frame(), &mut game, Some(texture), None);
                let data = context.render();
                let mut min = [f32::MAX; 2];
                let mut max = [f32::MIN; 2];
                for list in data.draw_lists() {
                    for command in list.commands() {
                        if let imgui::DrawCmd::Elements { count, cmd_params } = command
                            && cmd_params.texture_id == texture
                        {
                            for &index in &list.idx_buffer()
                                [cmd_params.idx_offset..cmd_params.idx_offset + count]
                            {
                                let p =
                                    list.vtx_buffer()[index as usize + cmd_params.vtx_offset].pos;
                                for axis in 0..2 {
                                    min[axis] = min[axis].min(p[axis]);
                                    max[axis] = max[axis].max(p[axis]);
                                }
                            }
                        }
                    }
                }
                assert!(min[0].is_finite() && max[0] > min[0], "Game image missing");
                sizes.push([max[0] - min[0], max[1] - min[1]]);
            }
            let (fit, stretch, integer) = (sizes[0], sizes[1], sizes[2]);
            assert!((fit[0] / fit[1] - 4. / 3.).abs() < 0.001);
            assert!((fit[0] - stretch[0]).abs() < 0.01 || (fit[1] - stretch[1]).abs() < 0.01);
            assert!(stretch[0] >= fit[0] - 0.01 && stretch[1] >= fit[1] - 0.01);
            assert_eq!(integer, [640., 480.]);
        }
        crate::asset_inspector::verify_interactions(&mut context);
        verify_numeric_entry(&mut context);
        crate::console::verify_interactions(&mut context);
        let mut editor = Editor::new(std::env::temp_dir().join("epok-ui-interactions"));
        // Exercise dependency warnings separately, without covering scene controls.
        editor.dependencies.warning = false;
        editor.auto_build = false;
        editor.selected = None;
        editor.dirty = false;
        editor.catalog = crate::mcp_tests::actor_catalog();
        editor.class_registry =
            crate::blueprint::registry_from_catalog(&editor.root, &editor.catalog);
        editor.registry_revision += 1;
        let mut initial = true;
        let frame = |ctx: &mut imgui::Context, e: &mut Editor, initial: &mut bool| {
            draw(
                ctx.frame(),
                e,
                [
                    imgui::TextureId::new(999),
                    imgui::TextureId::new(1000),
                    imgui::TextureId::new(1001),
                ],
                None,
                None,
                font,
                [960., 600.],
                initial,
            );
            let data = ctx.render();
            let mut bounds = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
            for list in data.draw_lists() {
                for command in list.commands() {
                    if let imgui::DrawCmd::Elements { count, cmd_params } = command
                        && [imgui::TextureId::new(999), imgui::TextureId::new(1000)]
                            .contains(&cmd_params.texture_id)
                    {
                        for index in
                            &list.idx_buffer()[cmd_params.idx_offset..cmd_params.idx_offset + count]
                        {
                            let p = list.vtx_buffer()[*index as usize + cmd_params.vtx_offset].pos;
                            for (axis, value) in p.into_iter().enumerate() {
                                bounds.0[axis] = bounds.0[axis].min(value);
                                bounds.1[axis] = bounds.1[axis].max(value);
                            }
                        }
                    }
                }
            }
            bounds
        };
        frame(&mut context, &mut editor, &mut initial);
        let (origin, end) = frame(&mut context, &mut editor, &mut initial);
        assert!(origin[0].is_finite());
        // A restored layout may have Game selected. Project entry selects Scene
        // once, while subsequent user tab selections remain under user control.
        unsafe {
            imgui::sys::igSetWindowFocus_Str(c"\u{ec17} Game###Game".as_ptr());
        }
        frame(&mut context, &mut editor, &mut initial);
        editor.focus_scene = true;
        frame(&mut context, &mut editor, &mut initial);
        let (restored, _) = frame(&mut context, &mut editor, &mut initial);
        assert!(
            restored[0].is_finite(),
            "Scene should be visible after reopening a project"
        );
        assert!(!editor.focus_scene);
        // Stop selects the real docked Scene tab and releases Game input, even
        // when Game had a pending focus request from the emulator startup.
        editor.focus_game = true;
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        let (job, events, controls) = crate::pipeline::Job::test_channels();
        editor.job = Some(job);
        editor.playing = true;
        editor.game_capture = true;
        editor.focus_game = true;
        editor.action("play");
        assert!(matches!(
            controls.try_recv(),
            Ok(crate::pipeline::Control::Stop)
        ));
        frame(&mut context, &mut editor, &mut initial);
        let (stopped, _) = frame(&mut context, &mut editor, &mut initial);
        assert!(stopped[0].is_finite(), "Stop must select the Scene tab");
        assert!(!editor.game_capture && !editor.focus_game);
        events
            .send(crate::pipeline::Event::Finished(Ok(())))
            .unwrap();
        editor.tick();
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        editor.focus_game = true;
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        unsafe {
            assert!(
                (*imgui::sys::igFindWindowByName(c"\u{ec17} Game###Game".as_ptr()))
                    .DockTabIsVisible(),
                "Stop focus must not override later manual tab selection"
            );
        }
        editor.focus_scene = true;
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        // A saved Console panel must yield to Project once, then remain selectable.
        // Console and Project sit in separate dock nodes, so both tabs stay
        // visible: selection is the panel that actually holds focus.
        let selected = || unsafe {
            let window = (*imgui::sys::igGetCurrentContext()).NavWindow;
            assert!(!window.is_null(), "A panel must always keep focus");
            assert!(
                (*window).DockTabIsVisible(),
                "The focused panel must be the selected tab"
            );
            std::ffi::CStr::from_ptr((*window).Name)
                .to_string_lossy()
                .into_owned()
        };
        let (project, console) = ("\u{eb30} Project###Project", "\u{eb9b} Console###Console");
        editor.focus_console = true;
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        assert_eq!(selected(), console, "User can select Console");
        let mut saved = String::new();
        context.save_ini_settings(&mut saved);
        context.load_ini_settings(&saved);
        editor.focus_project = true;
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        assert_eq!(
            selected(),
            project,
            "Project is active after restoring a Console layout"
        );
        assert!(!editor.focus_project);
        editor.focus_console = true;
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        assert_eq!(
            selected(),
            console,
            "Startup focus must not steal later tab selection"
        );
        let size = [end[0] - origin[0], end[1] - origin[1]];
        let factor = (size[0] / 960.).max(size[1] / 600.);
        let uv = [size[0] / (960. * factor), size[1] / (600. * factor)];
        let p = crate::viewport::project(&editor.view, editor.scene.world_matrix(1).point([0.; 3]));
        let mouse = [
            origin[0] + (p[0] - (1. - uv[0]) * 480.) * factor,
            origin[1] + (p[1] - (1. - uv[1]) * 300.) * factor,
        ];
        context.io_mut().add_mouse_pos_event(mouse);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        frame(&mut context, &mut editor, &mut initial);
        assert_eq!(editor.selected, Some(1));
        assert!(!editor.dirty, "Selecting must not edit the scene");
        // Same click now hits the transform handle. Releasing it must not clear selection.
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(&mut context, &mut editor, &mut initial);
        assert!(editor.drag_axis.is_some());
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        frame(&mut context, &mut editor, &mut initial);
        assert_eq!(editor.selected, Some(1));
        context
            .io_mut()
            .add_mouse_pos_event([origin[0] + size[0] * 0.5, origin[1] + 40.]);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        frame(&mut context, &mut editor, &mut initial);
        assert_eq!(editor.selected, None);
        // Right-click empty Hierarchy space, then click Instantiate Actor... in its popup.
        context.io_mut().add_mouse_pos_event([80., 400.]);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Right, true);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Right, false);
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        let count = editor.scene.actors.len();
        let instantiate_item = SCRIPT_BUTTONS
            .with(|b| b.borrow().get("instantiate-actor").copied())
            .expect("The empty-space menu offers Instantiate Actor...");
        context.io_mut().add_mouse_pos_event(instantiate_item);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        let instantiate = SCRIPT_BUTTONS
            .with(|b| b.borrow().get("Instantiate").copied())
            .expect("Actor class selection modal");
        assert_eq!(
            editor.scene.actors.len(),
            count,
            "Opening the chooser does not place an Actor"
        );
        context.io_mut().add_mouse_pos_event(instantiate);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        frame(&mut context, &mut editor, &mut initial);
        assert_eq!(
            editor.scene.actors.len(),
            count + 1,
            "Context menu should create an entity"
        );
        let created = &editor.scene.actors[editor.selected.unwrap()];
        assert_eq!(created.kind, "Empty");
        assert_eq!(created.parent, None);
        // F2 editing goes through the actual text input, including keyboard focus.
        unsafe {
            imgui::sys::igSetWindowFocus_Str(c"\u{eb86} Hierarchy###Hierarchy".as_ptr());
        }
        frame(&mut context, &mut editor, &mut initial);
        context.io_mut().add_key_event(imgui::Key::F2, true);
        frame(&mut context, &mut editor, &mut initial);
        let focus = unsafe {
            let c = imgui::sys::igGetCurrentContext();
            let w = (*c).NavWindow;
            if w.is_null() {
                "none".into()
            } else {
                std::ffi::CStr::from_ptr((*w).Name)
                    .to_string_lossy()
                    .into_owned()
            }
        };
        assert!(
            editor.actor_rename.is_some(),
            "F2 should start rename; focus={focus}, text={}",
            context.io().want_text_input
        );
        context.io_mut().add_key_event(imgui::Key::F2, false);
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        for c in "Player HUD".chars() {
            context.io_mut().add_input_character(c);
        }
        frame(&mut context, &mut editor, &mut initial);
        context.io_mut().add_key_event(imgui::Key::Enter, true);
        frame(&mut context, &mut editor, &mut initial);
        context.io_mut().add_key_event(imgui::Key::Enter, false);
        frame(&mut context, &mut editor, &mut initial);
        assert_eq!(
            editor.scene.actors[editor.selected.unwrap()].name,
            "Player HUD"
        );
        // Middle-button pan and right-button WASD move the camera, not the entity.
        let center = editor.view.center;
        let selected = editor.selected;
        let point = [origin[0] + size[0] * 0.5, origin[1] + 60.];
        context.io_mut().add_mouse_pos_event(point);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Middle, true);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_pos_event([point[0] + 40., point[1] + 20.]);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Middle, false);
        frame(&mut context, &mut editor, &mut initial);
        assert_ne!(center, editor.view.center);
        assert_eq!(editor.selected, selected);
        let center = editor.view.center;
        let tool = editor.tool;
        // Navigation must take keyboard ownership even if a rename field is active.
        editor.begin_actor_rename(editor.scene.actors[editor.selected.unwrap()].id);
        unsafe {
            imgui::sys::igSetWindowFocus_Str(c"\u{eb86} Hierarchy###Hierarchy".as_ptr());
        }
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        frame(&mut context, &mut editor, &mut initial);
        assert!(
            context.io().want_text_input,
            "rename={:?}, focus={}",
            editor.actor_rename,
            editor.actor_rename_focus
        );
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Right, true);
        frame(&mut context, &mut editor, &mut initial);
        assert!(
            editor.scene_look,
            "RMB must release the active text field and enter free look"
        );
        context.io_mut().add_key_event(imgui::Key::W, true);
        frame(&mut context, &mut editor, &mut initial);
        context.io_mut().add_key_event(imgui::Key::W, false);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Right, false);
        frame(&mut context, &mut editor, &mut initial);
        assert_ne!(center, editor.view.center);
        assert_eq!(tool, editor.tool);
        // A HUD Image is the same selectable entity; dragging edits RectTransform.
        editor.create_hud("panel");
        let panel = editor.selected.unwrap();
        frame(&mut context, &mut editor, &mut initial);
        let (a, b) = frame(&mut context, &mut editor, &mut initial);
        let p = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let original = editor.scene.actors[panel].rect.clone();
        context.io_mut().add_mouse_pos_event(p);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_pos_event([p[0] + 20., p[1] - 10.]);
        frame(&mut context, &mut editor, &mut initial);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        frame(&mut context, &mut editor, &mut initial);
        assert_eq!(editor.selected, Some(panel));
        assert_ne!(original, editor.scene.actors[panel].rect);
        crate::hub::verify_interactions(&mut context);
        crate::asset_ui::interaction::verify(&mut context);
        crate::project_browser::verify_interactions(&mut context, font);
        crate::mesh_editor::verify_interactions(&mut context);
        crate::terrain_editor::verify_interactions(&mut context);
        crate::settings_ui::verify_interactions(&mut context);
        crate::dependencies::verify_interactions(&mut context);
        crate::busy_ui::verify_interactions(&mut context);
        crate::platform::verify_modal_indices(&mut context);
        verify_floating_scene_drag(&mut context);
    }

    fn verify_numeric_entry(ctx: &mut imgui::Context) {
        let mut value = 1.25f32;
        let mut integer = 3i32;
        fn frame(ctx: &mut imgui::Context, value: &mut f32, integer: &mut i32) -> [[f32; 2]; 2] {
            let mut points = [[0.; 2]; 2];
            let ui = ctx.frame();
            ui.window("Numeric entry regression")
                .position([450., 20.], Condition::Always)
                .size([400., 220.], Condition::Always)
                .build(|| {
                    crate::gui::Drag::new("Decimal").speed(0.1).build(ui, value);
                    points[0] = [
                        (ui.item_rect_min()[0] + ui.item_rect_max()[0]) * 0.5,
                        (ui.item_rect_min()[1] + ui.item_rect_max()[1]) * 0.5,
                    ];
                    crate::gui::Drag::new("Integer")
                        .speed(1.)
                        .build(ui, integer);
                    points[1] = [
                        (ui.item_rect_min()[0] + ui.item_rect_max()[0]) * 0.5,
                        (ui.item_rect_min()[1] + ui.item_rect_max()[1]) * 0.5,
                    ];
                });
            ctx.render();
            points
        }
        frame(ctx, &mut value, &mut integer);
        let points = frame(ctx, &mut value, &mut integer);
        for (i, text) in [(0, "12.5"), (1, "42")] {
            ctx.io_mut().add_mouse_pos_event(points[i]);
            frame(ctx, &mut value, &mut integer);
            ctx.io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, true);
            frame(ctx, &mut value, &mut integer);
            ctx.io_mut()
                .add_mouse_button_event(imgui::MouseButton::Left, false);
            frame(ctx, &mut value, &mut integer);
            frame(ctx, &mut value, &mut integer);
            assert!(ctx.io().want_text_input, "A short click enters text mode");
            assert_ne!(ctx.mouse_cursor(), Some(imgui::MouseCursor::ResizeEW));
            for c in text.chars() {
                ctx.io_mut().add_input_character(c);
            }
            frame(ctx, &mut value, &mut integer);
            ctx.io_mut().add_key_event(imgui::Key::Enter, true);
            frame(ctx, &mut value, &mut integer);
            ctx.io_mut().add_key_event(imgui::Key::Enter, false);
            frame(ctx, &mut value, &mut integer);
        }
        assert_eq!(value, 12.5);
        assert_eq!(integer, 42);
        for _ in 0..25 {
            frame(ctx, &mut value, &mut integer);
        }
        ctx.io_mut().add_mouse_pos_event(points[0]);
        frame(ctx, &mut value, &mut integer);
        ctx.io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(ctx, &mut value, &mut integer);
        ctx.io_mut()
            .add_mouse_pos_event([points[0][0] + 50., points[0][1]]);
        frame(ctx, &mut value, &mut integer);
        assert_eq!(ctx.mouse_cursor(), Some(imgui::MouseCursor::ResizeEW));
        frame(ctx, &mut value, &mut integer);
        assert_eq!(
            ctx.mouse_cursor(),
            Some(imgui::MouseCursor::ResizeEW),
            "Keep the cursor while holding still"
        );
        ctx.io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        frame(ctx, &mut value, &mut integer);
        assert!(value > 12.5);
        assert_ne!(ctx.mouse_cursor(), Some(imgui::MouseCursor::ResizeEW));
        assert!(
            !ctx.io().want_text_input,
            "Dragging never switches to text editing on release"
        );
        let mut vector = [1f32, 2., 3.];
        let vector_frame = |ctx: &mut imgui::Context, vector: &mut [f32; 3]| {
            let ui = ctx.frame();
            let mut point = [0.; 2];
            ui.window("Numeric vector regression")
                .position([450., 20.], Condition::Always)
                .size([400., 220.], Condition::Always)
                .build(|| {
                    crate::gui::Drag::new("Vector")
                        .speed(0.1)
                        .build_array(ui, vector);
                    point = [
                        ui.item_rect_min()[0] + 20.,
                        (ui.item_rect_min()[1] + ui.item_rect_max()[1]) * 0.5,
                    ];
                });
            ctx.render();
            point
        };
        vector_frame(ctx, &mut vector);
        let point = vector_frame(ctx, &mut vector);
        ctx.io_mut().add_mouse_pos_event(point);
        vector_frame(ctx, &mut vector);
        ctx.io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        vector_frame(ctx, &mut vector);
        ctx.io_mut().add_mouse_pos_event([point[0] + 30., point[1]]);
        vector_frame(ctx, &mut vector);
        assert!(vector[0] > 1.);
        assert_eq!(ctx.mouse_cursor(), Some(imgui::MouseCursor::ResizeEW));
        ctx.io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        vector_frame(ctx, &mut vector);
        assert_ne!(ctx.mouse_cursor(), Some(imgui::MouseCursor::ResizeEW));
    }
    fn verify_floating_scene_drag(context: &mut imgui::Context) {
        let mut editor = Editor::new(std::env::temp_dir().join("epok-floating-scene-test"));
        editor.selected = Some(1);
        editor.tool = 1;
        let frame = |context: &mut imgui::Context, editor: &mut Editor, reset: bool| {
            let ui = context.frame();
            if reset {
                unsafe {
                    imgui::sys::igSetNextWindowDockID(0, imgui::sys::ImGuiCond_Always as i32);
                    imgui::sys::igSetNextWindowPos(
                        imgui::sys::ImVec2 { x: 180., y: 160. },
                        imgui::sys::ImGuiCond_Always as i32,
                        imgui::sys::ImVec2 { x: 0., y: 0. },
                    );
                    imgui::sys::igSetNextWindowSize(
                        imgui::sys::ImVec2 { x: 850., y: 620. },
                        imgui::sys::ImGuiCond_Always as i32,
                    );
                }
            }
            scene_view(
                ui,
                editor,
                imgui::TextureId::new(999),
                imgui::TextureId::new(1000),
                [960., 600.],
            );
            let window_pos = unsafe {
                let window = imgui::sys::igFindWindowByName(c"\u{eb29} Scene###Scene".as_ptr());
                [(*window).Pos.x, (*window).Pos.y]
            };
            let data = context.render();
            let mut bounds = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
            for list in data.draw_lists() {
                for command in list.commands() {
                    if let imgui::DrawCmd::Elements { count, cmd_params } = command
                        && cmd_params.texture_id == imgui::TextureId::new(999)
                    {
                        for index in
                            &list.idx_buffer()[cmd_params.idx_offset..cmd_params.idx_offset + count]
                        {
                            let pos =
                                list.vtx_buffer()[*index as usize + cmd_params.vtx_offset].pos;
                            for (axis, value) in pos.iter().enumerate() {
                                bounds.0[axis] = bounds.0[axis].min(*value);
                                bounds.1[axis] = bounds.1[axis].max(*value);
                            }
                        }
                    }
                }
            }
            (window_pos, bounds)
        };
        frame(context, &mut editor, true);
        let (position, (origin, end)) = frame(context, &mut editor, false);
        let size = [end[0] - origin[0], end[1] - origin[1]];
        let factor = (size[0] / 960.).max(size[1] / 600.);
        let uv = [size[0] / (960. * factor), size[1] / (600. * factor)];
        let mut point = editor.scene.world_matrix(1).point([0.; 3]);
        point[0] += 0.75;
        let projected = crate::viewport::project(&editor.view, point);
        let mouse = [
            origin[0] + (projected[0] - (1. - uv[0]) * 480.) * factor,
            origin[1] + (projected[1] - (1. - uv[1]) * 300.) * factor,
        ];
        let original = editor.scene.actors[1].position;
        context.io_mut().add_mouse_pos_event(mouse);
        frame(context, &mut editor, false);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(context, &mut editor, false);
        assert_eq!(editor.drag_axis, Some(0));
        context
            .io_mut()
            .add_mouse_pos_event([mouse[0] + 35., mouse[1] + 12.]);
        frame(context, &mut editor, false);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        let (after, _) = frame(context, &mut editor, false);
        assert_ne!(
            editor.scene.actors[1].position, original,
            "The gizmo must move the cube"
        );
        assert_eq!(
            after, position,
            "Dragging a gizmo must not move the floating Scene panel"
        );

        let pivot = editor.view.center;
        let lens = editor.view.zoom;
        let distance = editor.view.distance;
        let forward = editor.view.basis()[2];
        context.io_mut().add_mouse_wheel_event([0., 1.]);
        frame(context, &mut editor, false);
        for i in 0..3 {
            assert!(
                (editor.view.center[i] - pivot[i] - forward[i] * editor.view.fly_speed * 0.2).abs()
                    < 0.0001,
                "Wheel must move the camera along its viewing direction"
            );
        }
        assert_eq!(editor.view.zoom, lens, "Wheel must preserve the FOV");
        assert_eq!(editor.view.distance, distance);
        let yaw = editor.view.yaw;
        let middle = [origin[0] + size[0] * 0.5, origin[1] + size[1] * 0.5];
        context.io_mut().add_mouse_pos_event(middle);
        context.io_mut().add_key_event(imgui::Key::ModAlt, true);
        frame(context, &mut editor, false);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(context, &mut editor, false);
        context
            .io_mut()
            .add_mouse_pos_event([middle[0] + 40., middle[1] + 15.]);
        frame(context, &mut editor, false);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        context.io_mut().add_key_event(imgui::Key::ModAlt, false);
        let (after, _) = frame(context, &mut editor, false);
        assert_ne!(editor.view.yaw, yaw);
        assert_eq!(
            after, position,
            "Camera orbit must not move the Scene panel"
        );

        let title = [position[0] + 180., position[1] + 10.];
        context.io_mut().add_mouse_pos_event(title);
        frame(context, &mut editor, false);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, true);
        frame(context, &mut editor, false);
        context
            .io_mut()
            .add_mouse_pos_event([title[0] + 45., title[1] + 25.]);
        frame(context, &mut editor, false);
        context
            .io_mut()
            .add_mouse_button_event(imgui::MouseButton::Left, false);
        let (after, _) = frame(context, &mut editor, false);
        assert_ne!(after, position, "Title-bar dragging must remain available");
        context.io_mut().add_key_event(imgui::Key::F, true);
        frame(context, &mut editor, false);
        context.io_mut().add_key_event(imgui::Key::F, false);
        frame(context, &mut editor, false);
        assert_eq!(
            editor.view.zoom, lens,
            "Frame Selected must preserve the FOV"
        );
        for (a, b) in editor
            .view
            .center
            .into_iter()
            .zip(editor.scene.world_matrix(1).point([0.; 3]))
        {
            assert!((a - b).abs() < 0.0001);
        }
        assert!(editor.view.distance < distance);
    }
}

/// Serialised ownership of the process-global Dear ImGui context.
///
/// `igCreateContext` asserts that no other context is active, so every test
/// that owns a context must hold this guard for as long as it uses ImGui.
/// The guard also pins the keyboard shortcut scheme: Dear ImGui enables
/// `ConfigMacOSXBehaviors` on `__APPLE__`, which moves copy/paste and
/// line-navigation from Ctrl to Super and would otherwise make simulated
/// Ctrl-key input behave differently on macOS than on CI hosts.
#[cfg(test)]
pub mod tests {
    use std::sync::{Mutex, MutexGuard};

    static ACTIVE: Mutex<()> = Mutex::new(());

    pub struct ImguiContext {
        // Declaration order is the drop order: destroy the context first, then
        // release the lock, so a panicking test never leaks the global context.
        context: imgui::Context,
        _active: MutexGuard<'static, ()>,
    }

    impl std::ops::Deref for ImguiContext {
        type Target = imgui::Context;
        fn deref(&self) -> &imgui::Context {
            &self.context
        }
    }
    impl std::ops::DerefMut for ImguiContext {
        fn deref_mut(&mut self) -> &mut imgui::Context {
            &mut self.context
        }
    }

    /// Create the one ImGui context, waiting for any other test to release it.
    pub fn imgui_context() -> ImguiContext {
        // A test that panicked while holding the guard poisons the lock; the
        // context it owned was already destroyed while unwinding.
        let active = ACTIVE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut context = imgui::Context::create();
        context.set_ini_filename(None);
        context.io_mut().config_mac_os_behaviors = false;
        ImguiContext {
            context,
            _active: active,
        }
    }
}
