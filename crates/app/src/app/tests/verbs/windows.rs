//! The app's windows over its main one: their sizes, and opening those no command opens.

use super::super::*;
use powerwhittle_core::geometry::Point;

impl Harness {
    /// Options ▸ Appearance ▸ Text size at `percent`, with the app's own look.
    pub(in super::super) fn given_text_size(&mut self, percent: f32) {
        crate::app::readable(&self.ctx, percent / 100.0);
    }

    /// Every dialog drawn inside the main window, as the help's pictures take them: there a
    /// window is as big as what is in it, so contents that widen show.
    pub(in super::super) fn given_dialogs_inside_the_window(&mut self) {
        self.ctx.set_embed_viewports(true);
    }

    /// The size the window `id` was last drawn at, if it is showing.
    pub(in super::super) fn window_size(&self, id: egui::Id) -> Option<egui::Vec2> {
        self.ctx.memory(|m| {
            let showing = m.areas().visible_layer_ids().iter().any(|l| l.id == id);
            m.area_rect(id).filter(|_| showing).map(|r| r.size())
        })
    }

    /// Turns on the window a form's button opens, whose open state egui keeps under `key`.
    pub(in super::super) fn given_form_window_open(&mut self, key: &'static str) {
        self.ctx
            .data_mut(|d| d.insert_temp(egui::Id::unique(key), true));
    }

    /// Clicks the button that says `text`: the last drawn, so one in a window or menu over
    /// the rest.
    pub(in super::super) fn press_button(&mut self, text: &str) {
        for _ in 0..4 {
            self.frame(vec![]);
        }
        let last = self.texts_at(text).last().copied();
        let at = last.unwrap_or_else(|| panic!("no {text}: {:?}", self.texts()));
        self.click(at, Modifiers::NONE);
    }

    /// Asks whether a toolpath `depth` mm deep, past the bottom of the material, is meant.
    pub(in super::super) fn ask_deep_cut(&mut self, depth: f64) {
        self.app.deep_cut = Some(crate::app::depth::DeepCut {
            id: "profile_toolpath",
            params: Value::Null,
            depth,
            key: "depth",
        });
    }

    /// Asks which units an imported drawing that does not say is in.
    pub(in super::super) fn ask_units(&mut self) {
        let mut c = Change::builder(&self.app.doc);
        c.add(Path::circle(Point::new(50.0, 50.0), 10.0));
        let mut change = c.finish();
        change.unit_guess = Some(powerwhittle_core::UnitGuess {
            taken: powerwhittle_core::document::Units::Mm,
            size: Point::new(20.0, 20.0),
        });
        self.app.record_import(Ok(change), "Imported", Point::ZERO);
    }

    /// Asks what becomes of an earlier save's G-code at `earlier`.
    pub(in super::super) fn ask_earlier_gcode(&mut self, earlier: Vec<std::path::PathBuf>) {
        let form = self.app.default_save_form();
        self.app.earlier_ask = Some(crate::app::EarlierAsk {
            post: self.app.form_post(&form).expect("a post"),
            form,
            path: earlier[0].clone(),
            earlier,
            remember: false,
            sending: false,
        });
    }

    /// Asks about a new order that left the toolpaths `names` out of date.
    pub(in super::super) fn ask_reorder(&mut self, names: &[&str]) {
        self.app.reorder_ask = Some(names.iter().map(|n| (*n).to_owned()).collect());
    }

    /// Every toolpath is out of date, and PowerWhittle asks whether to calculate them again.
    pub(in super::super) fn ask_recalculate(&mut self) {
        for toolpath in self.app.doc.toolpaths.values_mut() {
            toolpath.stale = true;
        }
        self.app.recalculate_ask = Some((self.app.doc.toolpaths.len(), false));
    }

    /// Names toolbar 0, as its menu's Rename does.
    pub(in super::super) fn rename_toolbar(&mut self, name: &str) {
        self.app.toolbars.rename = Some((0, name.to_owned()));
    }

    /// Opens Machine Files on `folder`.
    pub(in super::super) fn open_machine_files(&mut self, folder: &std::path::Path) {
        let store = Box::new(powerwhittle_machines::send::Folder::new(folder));
        self.app.machine_files = Some(crate::app::send::MachineFiles::new("Router", store, false));
    }

    /// Opens the settings of the first 3D component, as its gear in the 3D view does.
    pub(in super::super) fn open_3d_settings(&mut self) {
        let (&id, component) = self.app.doc.components.iter().next().expect("a component");
        let params = cmd_component_properties::Params::of(id, component);
        let at = egui::pos2(400.0, 300.0);
        self.app.settings_3d = Some(crate::app::Settings3d::open(id, params, at));
    }

    /// Opens the Cut List Optimizer's Photo & Areas on the stock `id`.
    pub(in super::super) fn open_cut_list_areas(&mut self, id: &str) {
        self.app.clo.open_areas(id);
    }

    /// Opens Updates with its answer already in, without asking GitHub.
    pub(in super::super) fn open_updates(&mut self) {
        let said = "GitHub could not be reached: check the internet connection, then try again";
        self.app
            .updates
            .show(crate::update::Phase::Failed(said.into()));
    }

    /// Opens Add-ons without asking GitHub what is offered.
    pub(in super::super) fn open_add_ons(&mut self) {
        self.app.addons.open = true;
    }

    /// Opens Edit Capabilities on the first post, from Post-Processor Management.
    pub(in super::super) fn edit_post_capabilities(&mut self) {
        let name = self.app.posts.entries()[0].name.clone();
        let window = self.app.post_window.as_mut().expect("the posts are open");
        window.edit_capabilities(&self.app.posts, &name);
    }

    /// Snapping Options closed with changes waiting: it asks what becomes of them.
    pub(in super::super) fn ask_unapplied_snapping(&mut self) {
        let applied = self.app.options.snapping.clone();
        let mut edited = applied.clone();
        edited.snap_to_grid = !applied.snap_to_grid;
        self.app.snap.open = true;
        self.app.snap.edited(&applied, edited);
        self.app.snap.closing = true;
    }
}

/// What a window of its own was last like: the size asked for, and where its words were drawn.
pub(in super::super) type OwnWindow = (egui::Vec2, Vec<(String, Pos2)>);

/// Dialogs as windows of their own, as on a desktop: what each was last like, by title.
pub(in super::super) type OwnWindows =
    std::rc::Rc<std::cell::RefCell<std::collections::BTreeMap<String, OwnWindow>>>;

impl Harness {
    /// Every dialog opens as a window of its own beside the main one, as on a desktop, each as
    /// big as it asks to be.
    pub(in super::super) fn given_dialogs_beside_the_window(&mut self) -> OwnWindows {
        let seen = OwnWindows::default();
        let shown = seen.clone();
        self.ctx.set_embed_viewports(false);
        egui::Context::set_immediate_viewport_renderer(move |ctx, mut window| {
            let size = window
                .builder
                .inner_size
                .expect("a dialog asks for its size");
            let mut input = egui::RawInput {
                viewport_id: window.ids.this,
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
                ..Default::default()
            };
            input.viewports.entry(window.ids.this).or_default();
            let mut out = ctx.run_ui(input, |ui| (window.viewport_ui_cb)(ui));
            out.textures_delta.clear();
            let words = (out.shapes.iter())
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some((t.galley.text().to_owned(), t.pos)),
                    _ => None,
                })
                .collect();
            let title = window.builder.title.unwrap_or_default();
            shown.borrow_mut().insert(title, (size, words));
        });
        seen
    }
}
