"""Build the Maya plug-in ZIP from the sources (the viewer bundles the same
files: crates/block-viewer/src/blender_live/addon.rs)."""
import argparse
from pathlib import Path
import zipfile

FILES = ("__init__.py", "block_live_command.py", "bindinfo.py", "build.py", "capture.py", "controls.py", "convert.py", "lods.py", "materials.py", "mayastar.py", "rig.py", "rig_rules.py", "rigs.py", "session.py", "shape.py", "shape_apply.py", "shape_rules.py", "ui.py", "weights.py")

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("output", type=Path, help="Destination ZIP file")
args = parser.parse_args()
root = Path(__file__).resolve().parent
args.output.parent.mkdir(parents=True, exist_ok=True)
with zipfile.ZipFile(args.output, "w", zipfile.ZIP_DEFLATED) as archive:
    archive.write(root / "install.mel", "install.mel")
    archive.write(root / "block_live_maya_install.py", "block_live_maya_install.py")
    for name in FILES:
        archive.write(root / "block_live_maya" / name, "block_live_maya/" + name)
    # The transport is shared with the Blender plug-in; it never imports bpy.
    archive.write(root.parent / "blender/block_live/client.py", "block_live_maya/client.py")
    # The SL skeleton of the shape transfer, with its notice (as the Blender ZIP).
    archive.write(root.parent / "crates/block-viewer/assets/character/avatar_skeleton.xml",
                  "block_live_maya/avatar_skeleton.xml")
    archive.write(root.parent / "blender/block_live/SKELETON-NOTICE.txt", "block_live_maya/SKELETON-NOTICE.txt")
    archive.write(root.parent / "LICENSE", "LICENSE")
print(args.output.resolve())
