//! Ship both matching Blender package layouts and the Maya plug-in inside the
//! viewer, so the bridge needs no source checkout or Python installation
//! outside Blender or Maya.
use parking_lot::Mutex;
use std::{
    io::{Cursor, Write},
    sync::Arc,
};

const FILES: &[(&str, &[u8])] = &[
    ("__init__.py", include_bytes!("../../../../blender/block_live/__init__.py")),
    ("compat.py", include_bytes!("../../../../blender/block_live/compat.py")),
    ("client.py", include_bytes!("../../../../blender/block_live/client.py")),
    ("exporter.py", include_bytes!("../../../../blender/block_live/exporter.py")),
    ("starter.py", include_bytes!("../../../../blender/block_live/starter.py")),
    ("lods.py", include_bytes!("../../../../blender/block_live/lods.py")),
    ("shape_apply.py", include_bytes!("../../../../blender/block_live/shape_apply.py")),
    (
        "shape_transfer.py",
        include_bytes!("../../../../blender/block_live/shape_transfer.py"),
    ),
    ("weights.py", include_bytes!("../../../../blender/block_live/weights.py")),
    ("materials.py", include_bytes!("../../../../blender/block_live/materials.py")),
    ("tracking.py", include_bytes!("../../../../blender/block_live/tracking.py")),
    ("rigging.py", include_bytes!("../../../../blender/block_live/rigging.py")),
    ("handles.py", include_bytes!("../../../../blender/block_live/handles.py")),
    ("posing.py", include_bytes!("../../../../blender/block_live/posing.py")),
    ("skinning.py", include_bytes!("../../../../blender/block_live/skinning.py")),
    ("tools_ui.py", include_bytes!("../../../../blender/block_live/tools_ui.py")),
    (
        "SKELETON-NOTICE.txt",
        include_bytes!("../../../../blender/block_live/SKELETON-NOTICE.txt"),
    ),
    ("avatar_skeleton.xml", include_bytes!("../../assets/character/avatar_skeleton.xml")),
    (
        "blender_manifest.toml",
        include_bytes!("../../../../blender/block_live/blender_manifest.toml"),
    ),
    ("LICENSE", include_bytes!("../../../../LICENSE")),
];

/// The Maya plug-in: a drag-and-drop installer at the root, the package in
/// `block_live_maya/`. Its transport is the Blender plug-in's `client.py`,
/// which imports nothing from Blender.
const MAYA_FILES: &[(&str, &[u8])] = &[
    ("install.mel", include_bytes!("../../../../maya/install.mel")),
    (
        "block_live_maya_install.py",
        include_bytes!("../../../../maya/block_live_maya_install.py"),
    ),
    (
        "block_live_maya/__init__.py",
        include_bytes!("../../../../maya/block_live_maya/__init__.py"),
    ),
    (
        "block_live_maya/block_live_command.py",
        include_bytes!("../../../../maya/block_live_maya/block_live_command.py"),
    ),
    (
        "block_live_maya/bindinfo.py",
        include_bytes!("../../../../maya/block_live_maya/bindinfo.py"),
    ),
    (
        "block_live_maya/build.py",
        include_bytes!("../../../../maya/block_live_maya/build.py"),
    ),
    (
        "block_live_maya/capture.py",
        include_bytes!("../../../../maya/block_live_maya/capture.py"),
    ),
    (
        "block_live_maya/controls.py",
        include_bytes!("../../../../maya/block_live_maya/controls.py"),
    ),
    (
        "block_live_maya/convert.py",
        include_bytes!("../../../../maya/block_live_maya/convert.py"),
    ),
    (
        "block_live_maya/lods.py",
        include_bytes!("../../../../maya/block_live_maya/lods.py"),
    ),
    (
        "block_live_maya/materials.py",
        include_bytes!("../../../../maya/block_live_maya/materials.py"),
    ),
    (
        "block_live_maya/mayastar.py",
        include_bytes!("../../../../maya/block_live_maya/mayastar.py"),
    ),
    ("block_live_maya/rig.py", include_bytes!("../../../../maya/block_live_maya/rig.py")),
    (
        "block_live_maya/rig_rules.py",
        include_bytes!("../../../../maya/block_live_maya/rig_rules.py"),
    ),
    (
        "block_live_maya/rigs.py",
        include_bytes!("../../../../maya/block_live_maya/rigs.py"),
    ),
    (
        "block_live_maya/session.py",
        include_bytes!("../../../../maya/block_live_maya/session.py"),
    ),
    (
        "block_live_maya/shape.py",
        include_bytes!("../../../../maya/block_live_maya/shape.py"),
    ),
    (
        "block_live_maya/shape_apply.py",
        include_bytes!("../../../../maya/block_live_maya/shape_apply.py"),
    ),
    (
        "block_live_maya/shape_rules.py",
        include_bytes!("../../../../maya/block_live_maya/shape_rules.py"),
    ),
    ("block_live_maya/ui.py", include_bytes!("../../../../maya/block_live_maya/ui.py")),
    (
        "block_live_maya/weights.py",
        include_bytes!("../../../../maya/block_live_maya/weights.py"),
    ),
    (
        "block_live_maya/avatar_skeleton.xml",
        include_bytes!("../../assets/character/avatar_skeleton.xml"),
    ),
    (
        "block_live_maya/SKELETON-NOTICE.txt",
        include_bytes!("../../../../blender/block_live/SKELETON-NOTICE.txt"),
    ),
    (
        "block_live_maya/client.py",
        include_bytes!("../../../../blender/block_live/client.py"),
    ),
    ("LICENSE", include_bytes!("../../../../LICENSE")),
];

pub(super) fn maya_archive() -> Result<Vec<u8>, String> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in MAYA_FILES {
        writer.start_file(*name, options).map_err(|error| error.to_string())?;
        writer.write_all(bytes).map_err(|error| error.to_string())?;
    }
    writer.finish().map(|cursor| cursor.into_inner()).map_err(|error| error.to_string())
}

pub(super) fn maya_version() -> &'static str {
    include_str!("../../../../maya/block_live_maya/__init__.py")
        .lines()
        .find_map(|line| line.strip_prefix("VERSION = \"").and_then(|v| v.strip_suffix('"')))
        .unwrap_or("unknown")
}

pub(super) fn archive(legacy: bool) -> Result<Vec<u8>, String> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in FILES {
        if legacy && *name == "blender_manifest.toml" {
            continue;
        }
        let path = if legacy { format!("block_live/{name}") } else { (*name).to_owned() };
        writer.start_file(path, options).map_err(|error| error.to_string())?;
        writer.write_all(bytes).map_err(|error| error.to_string())?;
    }
    writer.finish().map(|cursor| cursor.into_inner()).map_err(|error| error.to_string())
}

pub(super) fn version() -> &'static str {
    // The extension manifest is authoritative for both bundled layouts.
    include_str!("../../../../blender/block_live/blender_manifest.toml")
        .lines()
        .find_map(|line| line.strip_prefix("version = \"").and_then(|v| v.strip_suffix('"')))
        .unwrap_or("unknown")
}

#[derive(Default)]
pub struct Addon {
    pub legacy: bool,
    /// The Maya plug-in instead of a Blender package.
    pub maya: bool,
    pub busy: bool,
    pub saved: bool,
    pub error: Option<String>,
    result: Arc<Mutex<Option<Result<bool, String>>>>,
}

impl Addon {
    /// The Maya plug-in's save button.
    pub fn maya() -> Self {
        Self {
            maya: true,
            ..Default::default()
        }
    }

    pub fn poll(&mut self) {
        if let Some(result) = self.result.lock().take() {
            self.busy = false;
            match result {
                Ok(saved) => self.saved = saved,
                Err(error) => self.error = Some(error),
            }
        }
    }

    pub fn save(&mut self, jobs: &crate::scene::jobs::Jobs, ctx: &egui::Context) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.saved = false;
        self.error = None;
        let result = self.result.clone();
        let ctx = ctx.clone();
        let legacy = self.legacy;
        let maya = self.maya;
        jobs.execute(move || {
            let saved = (|| {
                let Some(path) = rfd::FileDialog::new()
                    .set_title(if maya {
                        block_i18n::tr!("blender-live-save-maya")
                    } else {
                        block_i18n::tr!("blender-live-save-addon")
                    })
                    .set_file_name(if maya {
                        "block-live-mesh-maya.zip"
                    } else if legacy {
                        "block-live-mesh-legacy.zip"
                    } else {
                        "block-live-mesh.zip"
                    })
                    .add_filter("ZIP", &["zip"])
                    .save_file()
                else {
                    return Ok(false);
                };
                let bytes = if maya { maya_archive()? } else { archive(legacy)? };
                crate::atomic_file::write(&path, &bytes).map_err(|error| error.to_string())?;
                Ok(true)
            })();
            *result.lock() = Some(saved);
            ctx.request_repaint();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn blender_live_bundled_packages_contain_matching_sources_in_both_installable_layouts() {
        for legacy in [false, true] {
            let bytes = archive(legacy).expect("archive");
            let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).expect("valid ZIP");
            assert_eq!(zip.len(), FILES.len() - usize::from(legacy));
            for (name, original) in FILES {
                if legacy && *name == "blender_manifest.toml" {
                    assert!(zip.by_name("block_live/blender_manifest.toml").is_err());
                    continue;
                }
                let path = if legacy { format!("block_live/{name}") } else { (*name).to_owned() };
                let mut file = zip.by_name(&path).expect("entry");
                assert!(file.enclosed_name().is_some());
                let mut contents = Vec::new();
                file.read_to_end(&mut contents).expect("source");
                assert_eq!(contents.as_slice(), *original, "matching {path}");
            }
        }
    }

    #[test]
    fn blender_live_maya_package_carries_its_installer_package_and_the_shared_client() {
        let bytes = maya_archive().expect("archive");
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).expect("valid ZIP");
        assert_eq!(zip.len(), MAYA_FILES.len());
        for (name, original) in MAYA_FILES {
            let mut file = zip.by_name(name).expect("entry");
            assert!(file.enclosed_name().is_some());
            let mut contents = Vec::new();
            file.read_to_end(&mut contents).expect("source");
            assert_eq!(contents.as_slice(), *original, "matching {name}");
        }
        let client = MAYA_FILES
            .iter()
            .find(|(name, _)| *name == "block_live_maya/client.py")
            .expect("client");
        assert_eq!(client.1, include_bytes!("../../../../blender/block_live/client.py"));
        assert!(maya_version().split('.').count() == 3, "{}", maya_version());
    }

    #[test]
    fn blender_live_maya_package_lists_every_plugin_module() {
        // A module added to the plug-in must reach the viewer's ZIP and
        // package.py, or the installed plug-in fails to import it.
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../maya/block_live_maya");
        let package = std::fs::read_to_string(folder.join("../package.py")).expect("package.py");
        for entry in std::fs::read_dir(&folder).expect("plug-in folder") {
            let name = entry.expect("entry").file_name().to_string_lossy().into_owned();
            if !name.ends_with(".py") {
                continue;
            }
            let bundled = format!("block_live_maya/{name}");
            assert!(
                MAYA_FILES.iter().any(|(file, _)| *file == bundled),
                "{bundled} missing from MAYA_FILES"
            );
            assert!(package.contains(&format!("\"{name}\"")), "{name} missing from maya/package.py");
        }
    }
}
