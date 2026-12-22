//! The Borders add-on, seen from the app: whether it is installed, how the person's Google
//! AI key (`crate::google_ai`) reaches it, where generated borders are saved, and Generate Border's Generate, which runs
//! the add-on in the background and saves what comes back to the Library under
//! Generated ▸ Borders as a depth map, its photo and its recipe
//! (`powerwhittle_border_tile`).

use cmd_generate_border::{DepthFrom, Params};
use powerwhittle_border_tile as tile;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc;

/// The add-on's id: its folder under the add-ons folder.
pub const ADDON_ID: &str = "borders";
/// The environment variable the add-on reads the key from (never its command line, where
/// other programs could read it). Add-ons made before the rename read it under its old names
/// (`powerwhittle_env::names`), so it is handed over under every one.
pub const KEY_VARIABLE: &str = "POWERWHITTLE_GOOGLE_API_KEY";

/// The add-on's program file name on this system.
pub fn program_name() -> String {
    format!("powerwhittle-borders{}", std::env::consts::EXE_SUFFIX)
}

/// The program's name in releases from before the rename, still found where it is installed.
fn old_program_name() -> String {
    format!("cutcraft-borders{}", std::env::consts::EXE_SUFFIX)
}

/// The installed add-on's program in `addons` (the add-ons folder), if it is there: under its
/// PowerWhittle name, or its old one.
pub fn find(addons: &Path) -> Option<PathBuf> {
    let dir = addons.join(ADDON_ID);
    [program_name(), old_program_name()]
        .into_iter()
        .map(|name| dir.join(name))
        .find(|program| program.is_file())
}

/// The folder added to the Library for what PowerWhittle makes: Documents/PowerWhittle,
/// whose Generated ▸ Borders holds the borders ([`crate::generated`]).
pub fn library_root() -> Option<PathBuf> {
    crate::generated::library_root()
}

/// Where generated borders are saved, under `root` ([`library_root`]).
pub fn folder(root: &Path) -> PathBuf {
    tile::FOLDER
        .iter()
        .fold(root.to_path_buf(), |p, f| p.join(f))
}

/// What a generation needs, gathered before it starts.
#[derive(Clone, Debug)]
pub struct Job {
    pub program: PathBuf,
    pub key: String,
    /// The Depth add-on, for depth worked out on this computer.
    pub depth: Option<crate::depth::Installed>,
    pub params: Params,
    /// Where it is saved ([`folder`]).
    pub folder: PathBuf,
}

/// How far a generation has got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Picture,
    Depth,
    Saving,
}

impl Stage {
    fn from_u8(n: u8) -> Self {
        match n {
            0 => Self::Picture,
            1 => Self::Depth,
            _ => Self::Saving,
        }
    }

    /// Its words' key (`locales/en/app.ftl`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Picture => "border-asking-picture",
            Self::Depth => "border-asking-depth",
            Self::Saving => "border-saving",
        }
    }
}

/// A program run with these arguments and, when given, the key in the environment.
pub type Run<'a> = dyn Fn(&Path, &[OsString], Option<&str>) -> Result<(), String> + 'a;

/// Makes the border `job` asks for, telling `stage` how far it has got: the picture from
/// the add-on, its depth (from the add-on, or the Depth add-on), shaped and saved.
pub fn make(job: &Job, run: &Run<'_>, stage: &dyn Fn(Stage)) -> Result<tile::Files, String> {
    let p = &job.params;
    p.check().map_err(|e| e.to_string())?;
    let scratch = Scratch::new()?;
    let picture = scratch.path("picture.img");
    let depth_out = scratch.path("depth.png");
    let ratio = p.shape.ratio();
    stage(Stage::Picture);
    run(
        &job.program,
        &[
            "picture".into(),
            p.style.id().into(),
            ratio.into(),
            p.details.trim().into(),
            picture.clone().into(),
        ],
        Some(&job.key),
    )?;
    let picture_bytes =
        std::fs::read(&picture).map_err(|e| format!("the add-on gave no picture: {e}"))?;
    stage(Stage::Depth);
    match p.depth_from {
        DepthFrom::Google => run(
            &job.program,
            &[
                "depth".into(),
                picture.clone().into(),
                ratio.into(),
                depth_out.clone().into(),
            ],
            Some(&job.key),
        )?,
        DepthFrom::DepthAddOn => {
            let depth = job.depth.as_ref().ok_or(
                "the Depth add-on is not installed: install it (Gadgets ▸ Add-ons), or set \
                 Depth from to Google",
            )?;
            // the Depth add-on reads a PNG
            let png = scratch.path("picture.png");
            image::load_from_memory(&picture_bytes)
                .and_then(|i| i.save(&png))
                .map_err(|e| format!("the add-on's picture does not read: {e}"))?;
            run(
                &depth.program,
                &[
                    depth.weights.clone().into(),
                    png.into(),
                    depth_out.clone().into(),
                ],
                None,
            )?;
        }
    }
    let depth_bytes =
        std::fs::read(&depth_out).map_err(|e| format!("the add-on gave no depth map: {e}"))?;
    stage(Stage::Saving);
    let (greys, w, h) = tile::greys(&depth_bytes)?;
    let shaping = tile::Shaping {
        curve: p.depth_curve,
        smooth: p.smoothing / 100.0,
        seam: p.seam_blend / 100.0,
    };
    let shaped = tile::shape(&greys, w, h, &shaping);
    let mut recipe = tile::Recipe::new(p.style.id(), ratio, p.length, p.height(), p.depth);
    p.details.trim().clone_into(&mut recipe.details);
    recipe.shaping = shaping;
    recipe.depth_from = p.depth_from.id().into();
    recipe.made = chrono::Local::now().to_rfc3339();
    let base = if p.name.trim().is_empty() {
        "Border"
    } else {
        p.name.trim()
    };
    let name = tile::free_name(&job.folder, base);
    tile::save(&job.folder, &name, &shaped, w, h, &picture_bytes, &recipe)
}

/// A folder of its own in the temporary folder, removed with everything in it when done.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, String> {
        let stem = format!(
            "cutcraft-border-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        )
        .replace(['(', ')'], "");
        let dir = std::env::temp_dir().join(stem);
        std::fs::create_dir_all(&dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
        Ok(Self(dir))
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Puts the key in `command`'s environment under every name an add-on may read it by, or,
/// with no key, takes away any it would have inherited.
fn pass_key(command: &mut std::process::Command, key: Option<&str>) {
    for name in powerwhittle_env::names(KEY_VARIABLE) {
        match key {
            Some(key) => command.env(name, key),
            None => command.env_remove(name),
        };
    }
}

/// Runs `program` with `args`, the key (if any) in its environment only, with no console
/// window flashing up; what it said on failure is the error.
pub fn run_program(program: &Path, args: &[OsString], key: Option<&str>) -> Result<(), String> {
    let mut command = std::process::Command::new(program);
    command.args(args);
    pass_key(&mut command, key);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let name = program
        .file_stem()
        .map_or_else(|| "the add-on".into(), |s| s.to_string_lossy().into_owned());
    let finished = command
        .output()
        .map_err(|e| format!("cannot run {name} ({}): {e}", program.display()))?;
    if finished.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&finished.stderr);
    let said = said.trim();
    Err(if said.is_empty() {
        format!("{name} stopped without saying why ({})", finished.status)
    } else {
        said.to_owned()
    })
}

/// A generation running in the background.
pub struct Generating {
    stage: Arc<AtomicU8>,
    answer: mpsc::Receiver<Result<tile::Files, String>>,
}

impl Generating {
    /// Starts `job`; `ctx` is woken as it goes.
    pub fn start(job: Job, ctx: &eframe::egui::Context) -> Result<Self, String> {
        let stage = Arc::new(AtomicU8::new(0));
        let (send, answer) = mpsc::channel();
        let (shared, ctx) = (stage.clone(), ctx.clone());
        powerwhittle_core::work::background("generate border", move || {
            // the add-on's own program does the calculating; this thread only waits on it
            let waited = |program: &Path, args: &[OsString], key: Option<&str>| {
                powerwhittle_core::work::waiting(|| run_program(program, args, key))
            };
            let made = make(&job, &waited, &|s| {
                shared.store(s as u8, Ordering::Relaxed);
                ctx.request_repaint();
            });
            let _ = send.send(made);
            ctx.request_repaint();
        })
        .map_err(|e| e.to_string())?;
        Ok(Self { stage, answer })
    }

    /// How far it has got.
    pub fn stage(&self) -> Stage {
        Stage::from_u8(self.stage.load(Ordering::Relaxed))
    }

    /// The answer once there is one.
    pub fn answer(&self) -> Option<Result<tile::Files, String>> {
        match self.answer.try_recv() {
            Ok(answer) => Some(answer),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err("generating the border stopped unexpectedly".into()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn environment(command: &std::process::Command) -> Vec<(String, Option<String>)> {
        command
            .get_envs()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect()
    }

    #[test]
    fn the_program_is_found_under_its_powerwhittle_name_or_its_cutcraft_one() {
        assert_eq!(
            program_name(),
            format!("powerwhittle-borders{}", std::env::consts::EXE_SUFFIX)
        );
        let addons =
            std::env::temp_dir().join(format!("powerwhittle-borders-old-{}", std::process::id()));
        let dir = addons.join(ADDON_ID);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(find(&addons), None);
        let old = dir.join(format!("cutcraft-borders{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&old, b"").unwrap();
        assert_eq!(find(&addons), Some(old));
        std::fs::write(dir.join(program_name()), b"").unwrap();
        assert_eq!(find(&addons), Some(dir.join(program_name())));
        std::fs::remove_dir_all(addons).unwrap();
    }

    #[test]
    fn the_key_goes_to_new_and_old_add_ons_alike() {
        let mut command = std::process::Command::new("borders");
        pass_key(&mut command, Some("abc"));
        let env = environment(&command);
        for name in [
            "POWERWHITTLE_GOOGLE_API_KEY",
            "CUT_CRAFT_GOOGLE_API_KEY",
            "CUTCRAFT_GOOGLE_API_KEY",
        ] {
            assert!(
                env.contains(&(name.into(), Some("abc".into()))),
                "{name}: {env:?}"
            );
        }
    }

    #[test]
    fn with_no_key_none_is_inherited_under_any_name() {
        let mut command = std::process::Command::new("borders");
        pass_key(&mut command, None);
        let env = environment(&command);
        assert_eq!(env.len(), 3);
        assert!(env.iter().all(|(_, v)| v.is_none()), "{env:?}");
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "powerwhittle-borders-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn png(w: u32, h: u32, grey: impl Fn(u32, u32) -> u8) -> Vec<u8> {
        let image = image::GrayImage::from_fn(w, h, |x, y| image::Luma([grey(x, y)]));
        let mut bytes = Vec::new();
        image
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .unwrap();
        bytes
    }

    #[test]
    fn the_add_on_is_found_once_its_program_is_there() {
        let addons = temp("find");
        assert_eq!(find(&addons), None);
        std::fs::create_dir_all(addons.join(ADDON_ID)).unwrap();
        std::fs::write(addons.join(ADDON_ID).join(program_name()), b"").unwrap();
        assert_eq!(
            find(&addons),
            Some(addons.join(ADDON_ID).join(program_name()))
        );
        std::fs::remove_dir_all(addons).unwrap();
    }

    #[test]
    fn borders_go_under_generated_borders() {
        let root = Path::new("/home/me/Documents/PowerWhittle");
        assert_eq!(folder(root), root.join("Generated").join("Borders"));
    }

    fn job(folder: &Path, depth_from: DepthFrom) -> Job {
        Job {
            program: PathBuf::from("powerwhittle-borders"),
            key: "secret".into(),
            depth: Some(crate::depth::Installed {
                program: PathBuf::from("powerwhittle-depth"),
                weights: PathBuf::from("weights.safetensors"),
                detailed: None,
            }),
            params: Params {
                name: "Baroque".into(),
                details: "laurel leaves".into(),
                length: 160.0,
                depth_from,
                ..Params::default()
            },
            folder: folder.to_path_buf(),
        }
    }

    /// A stand-in for both add-ons: writes a picture or a depth map to the last argument,
    /// and notes what it was asked and whether it was given the key.
    fn fake(
        asked: &RefCell<Vec<(String, Vec<String>, bool)>>,
    ) -> impl Fn(&Path, &[OsString], Option<&str>) -> Result<(), String> + '_ {
        move |program, args, key| {
            let args: Vec<String> = args
                .iter()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            let out = args.last().unwrap();
            let bytes = if args[0] == "picture" {
                png(32, 18, |x, _| u8::try_from(x * 8).unwrap())
            } else {
                png(32, 18, |_, y| u8::try_from(y * 14).unwrap())
            };
            std::fs::write(out, bytes).unwrap();
            asked
                .borrow_mut()
                .push((program.display().to_string(), args, key == Some("secret")));
            Ok(())
        }
    }

    #[test]
    fn generate_asks_for_the_picture_then_its_depth_and_saves_all_three() {
        let dir = temp("make");
        let asked = RefCell::new(Vec::new());
        let stages = RefCell::new(Vec::new());
        let files = make(&job(&dir, DepthFrom::Google), &fake(&asked), &|s| {
            stages.borrow_mut().push(s);
        })
        .unwrap();
        let asked = asked.into_inner();
        assert_eq!(asked.len(), 2);
        assert_eq!(
            asked[0].1[..4],
            ["picture", "classical_baroque", "16:9", "laurel leaves"]
        );
        assert_eq!(asked[1].1[0], "depth");
        assert!(
            asked.iter().all(|a| a.2),
            "the key goes to the add-on both times"
        );
        assert_eq!(
            *stages.borrow(),
            [Stage::Picture, Stage::Depth, Stage::Saving]
        );
        assert_eq!(files.depth, dir.join("Baroque.png"));
        assert!(files.picture.is_file() && files.recipe.is_file());
        let recipe = tile::read_recipe(&files.recipe).unwrap();
        assert_eq!((recipe.width, recipe.height), (160.0, 90.0));
        assert_eq!(recipe.details, "laurel leaves");
        let again = make(
            &job(&dir, DepthFrom::Google),
            &fake(&RefCell::default()),
            &|_| {},
        )
        .unwrap();
        assert_eq!(
            again.depth,
            dir.join("Baroque 2.png"),
            "never over one made before"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn depth_on_this_computer_uses_the_depth_add_on_without_the_key() {
        let dir = temp("local");
        let asked = RefCell::new(Vec::new());
        let files = make(&job(&dir, DepthFrom::DepthAddOn), &fake(&asked), &|_| {}).unwrap();
        let asked = asked.into_inner();
        assert_eq!(asked[1].0, "powerwhittle-depth");
        assert_eq!(asked[1].1[0], "weights.safetensors");
        assert!(!asked[1].2, "the key never goes to the Depth add-on");
        assert_eq!(
            tile::read_recipe(&files.recipe).unwrap().depth_from,
            "depth_add_on"
        );
        let mut without = job(&dir, DepthFrom::DepthAddOn);
        without.depth = None;
        let refused = make(&without, &fake(&RefCell::default()), &|_| {}).unwrap_err();
        assert!(refused.contains("Depth add-on"), "{refused}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_the_add_on_said_is_the_error() {
        let dir = temp("refused");
        let refusing = |_: &Path, _: &[OsString], _: Option<&str>| {
            Err("Google turned the key down: check it in the form's Google key box".to_owned())
        };
        let said = make(&job(&dir, DepthFrom::Google), &refusing, &|_| {}).unwrap_err();
        assert!(said.contains("Google key box"), "{said}");
        assert!(
            std::fs::read_dir(&dir).unwrap().next().is_none(),
            "nothing saved"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
