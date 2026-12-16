"""Block LiveMesh for Maya: preview rigged and static mesh edits live in
Block Viewer, without saving or uploading. Maya 2022 and later (Python 3).

Open the window with:

    import block_live_maya
    block_live_maya.show()
"""

VERSION = "0.5.1"


def show():
    from . import ui
    return ui.show()
