//! The icons of an installed app: "An imported square PNG `ImageAsset`, at least 512 × 512" (API reference → 15.6
//! Installing the app → `app { … }`, the setting). How large one is, only a build sees.

use super::assert_files;

/// Another file has no quick fix: it has to be made first.
#[test]
fn an_icon_is_an_imported_png() {
    let imported = |file: &str| {
        format!(
            "== {file}\nimport picture from \"./{file}\"\nconfig {{\n  app {{ name: \"Shop\", icon: «picture» }}\n}}\n\
             ! G003.no-png  file: {file}, name: icon\n\n"
        )
    };
    let others: String = ["app-icon.svg", "photo.jpg", "clip.mp4"]
        .map(imported)
        .concat();
    assert_files(&others);
    assert_files(
        r##"
== of the two, the one that isn't one
import appIcon from "./app-icon.png"
import roundIcon from "./app-icon.svg"
config {
  app { name: "Shop", icon: appIcon, maskableIcon: «roundIcon» }
}
! G003.no-png  file: app-icon.svg, name: maskableIcon

== a function
import { address } from "~/lib/hosts"
config {
  app { name: "Shop", icon: «address» }
}
! G003.value  example: app { name: "Asha's Shop", icon: appIcon }, name: icon, takes: an imported image, like `import appIcon from "./app-icon.png"`

== a file that isn't there, which is the one mistake
import appIcon from «"./nothing.png"»
config {
  app { name: "Shop", icon: appIcon }
}
! F002.unknown  file: nothing.png, found: ./nothing.png

== a PNG each, whose ending may be in capital letters
import appIcon from "./app-icon.png"
import roundIcon from "./round-icon.PNG"
config {
  app { name: "Shop", icon: appIcon, maskableIcon: roundIcon }
}

== no icon for Android's own shape
import appIcon from "./app-icon.png"
config {
  app { name: "Shop", icon: appIcon, maskableIcon: null }
}
"##,
    );
}
