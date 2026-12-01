"""Install the native editor entry point into the assembled engine source.
Fail closed if the release source layout changes; do not overwrite main.rs
or frontend/mod.rs with a potentially older full copy.
"""
import argparse
from pathlib import Path


def insert_once(text, anchor, replacement, marker):
    if marker in text:
        if replacement not in text:
            raise ValueError(f"Existing incompatible editor hook: {marker}")
        return text
    if text.count(anchor) != 1:
        raise ValueError(f"Expected exactly one source anchor: {anchor!r}")
    return text.replace(anchor, replacement, 1)


def patch(root):
    frontend = root / "src/frontend/mod.rs"
    main = root / "src/main.rs"
    if not (root / "src/frontend/editor.rs").is_file():
        raise ValueError("Missing DEV01 editor module; apply source overlay first")
    front = frontend.read_text(encoding="utf-8")
    entry = main.read_text(encoding="utf-8")
    front = insert_once(front, "mod scene;", "mod scene;\npub(crate) mod editor;", "pub(crate) mod editor;")
    anchor = "fn run(locations: &Locations, args: &[String]) -> Result<()> {"
    replacement = anchor + '''
    // OpenTzar native editor: do not enter the normal gameplay frontend.
    if args.iter().any(|a| a == "--editor") {
        let map = value(args, "--editor").ok_or("--editor requires a WMP path")?;
        return frontend::editor::run(locations, std::path::Path::new(map));
    }'''
    entry = insert_once(entry, anchor, replacement, "// OpenTzar native editor:")
    # Both files are checked before either is changed.
    frontend.write_text(front, encoding="utf-8")
    main.write_text(entry, encoding="utf-8")
    print("Native editor entry point installed (regular game path unchanged)")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("source", type=Path, help="assembled build19/src directory")
    patch(p.parse_args().source)
