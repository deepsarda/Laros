//! What an import of a file gives, by the file's ending (API reference → 13.3 Files, folders and routes → Imported files,
//! and their types), and where that goes. The errors of the import itself are in `name_errors`.

use laros_diagnostics::messages::{T010, T014, T026};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const FILES: &[(&str, &str)] = &[
    ("ui/hero.png", ""),
    ("ui/team.jpg", ""),
    ("ui/office.jpeg", ""),
    ("ui/plant.webp", ""),
    ("ui/steam.gif", ""),
    ("ui/logo.svg", "<svg></svg>"),
    ("ui/intro.mp4", ""),
    ("ui/tour.webm", ""),
    ("ui/song.mp3", ""),
    ("ui/bell.ogg", ""),
    ("ui/menu.pdf", ""),
    ("ui/engine.wasm", ""),
];

const IN_A_COMPONENT: InProject<'static> = InProject {
    path: "ui/tea.component.lr",
    item: "Tea",
    before: "\
import hero from \"./hero.png\"
import team from \"./team.jpg\"
import office from \"./office.jpeg\"
import plant from \"./plant.webp\"
import steam from \"./steam.gif\"
import Logo from \"./logo.svg\"
import intro from \"./intro.mp4\"
import tour from \"./tour.webm\"
import song from \"./song.mp3\"
import bell from \"./bell.ogg\"
import menu from \"./menu.pdf\"
import engine from \"./engine.wasm\"
component Tea() {",
    after: "  <p>Tea</p>\n}",
    beside: FILES,
    without_a_type: &[],
};

const HEAD: InProject<'static> = InProject {
    path: "routes/page.lr",
    item: "Home",
    before: "\
import hero from \"~/ui/hero.png\"
import intro from \"~/ui/intro.mp4\"
page Home() {
  head {",
    after: "  }\n  <p>Tea</p>\n}",
    ..IN_A_COMPONENT
};

const CONFIG: InProject<'static> = InProject {
    path: "app.config.lr",
    item: "",
    before: "import hero from \"./ui/hero.png\"\nconfig {",
    after: "}",
    ..IN_A_COMPONENT
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    T010::Mismatch { found, expected }.into()
}

#[test]
fn an_image_is_an_image_asset_and_any_other_file_a_file_asset() {
    let images = ["hero", "team", "office", "plant", "steam"].map(|it| (it, "ImageAsset"));
    let others = ["intro", "tour", "song", "bell", "menu", "engine"].map(|it| (it, "FileAsset"));
    for (name, ty) in images.into_iter().chain(others) {
        IN_A_COMPONENT.assert_types(&[(
            &format!("  {ty} file = {name}"),
            &[&format!("{name}: {ty}")],
        )]);
    }
    assert_eq!(FILES.len(), images.len() + others.len() + 1, "and the SVG");
}

/// "`record ImageAsset { string url; number width; number height }`" and "`record FileAsset { string url }`".
#[test]
fn an_image_has_its_size_and_any_other_file_its_address_alone() {
    IN_A_COMPONENT.assert_types(&[
        (
            "  number size = hero.width * hero.height",
            &[
                "hero: ImageAsset",
                "hero.width: number",
                "hero: ImageAsset",
                "hero.height: number",
                "hero.width * hero.height: number",
            ],
        ),
        (
            "  string address = hero.url",
            &["hero: ImageAsset", "hero.url: string"],
        ),
        (
            "  string address = menu.url",
            &["menu: FileAsset", "menu.url: string"],
        ),
    ]);
    let size = "  number size = hero.height";
    IN_A_COMPONENT.assert_mistakes(vec![
        (
            "  number size = «hero.hight»",
            T014::Near {
                ty: "ImageAsset",
                name: "hight",
                near: "height",
            }
            .into(),
            size,
        ),
        (
            "  number size = «intro.height»",
            T014::NoSuchMember {
                ty: "FileAsset",
                name: "height",
            }
            .into(),
            size,
        ),
    ]);
}

#[test]
fn a_file_goes_where_its_kind_is_shown_or_linked() {
    IN_A_COMPONENT.assert_types(&[
        (
            "  <Image src=@{hero} alt=\"A cup of tea\" />",
            &["hero: ImageAsset"],
        ),
        (
            "  <img src=@{hero} alt=\"A cup of tea\" />",
            &["hero: ImageAsset"],
        ),
        ("  <a href=@{menu}>The menu</a>", &["menu: FileAsset"]),
        (
            "  <video src=@{intro} poster=@{hero} controls></video>",
            &["intro: FileAsset", "hero: ImageAsset"],
        ),
        (
            "  <audio src=@{song} controls></audio>",
            &["song: FileAsset"],
        ),
        // An SVG is a component, so its tag has it.
        ("  <Logo alt=\"Tea\" class=\"mark\" />", &[]),
    ]);
    IN_A_COMPONENT.assert_mistakes(vec![
        (
            "  <Image src=@{«intro»} alt=\"A cup of tea\" />",
            mismatch("FileAsset", "ImageAsset"),
            "  <video src=@{intro} controls></video>",
        ),
        // Its width is no address.
        (
            "  <img src=@{«hero.width»} alt=\"A cup of tea\" />",
            T026::NotASource {
                attribute: "src",
                found: "number",
            }
            .into(),
            "  <img src=@{hero} alt=\"A cup of tea\" />",
        ),
        (
            "  ImageAsset picture = «menu»",
            mismatch("FileAsset", "ImageAsset"),
            "  FileAsset picture = menu",
        ),
    ]);
}

#[test]
fn the_head_of_a_page_shows_an_image_and_its_title_is_a_text() {
    HEAD.assert_types(&[("    image: hero", &["hero: ImageAsset"])]);
    HEAD.assert_mistakes(vec![
        (
            "    title: «hero»",
            mismatch("ImageAsset", "string?"),
            "    title: \"Tea\"",
        ),
        (
            "    image: «intro»",
            mismatch("FileAsset", "ImageAsset?"),
            "    image: hero",
        ),
    ]);
}

/// Which file an icon may be is checked where the config is read: `name_errors`.
#[test]
fn an_imported_image_is_the_icon_of_the_app() {
    CONFIG.assert_types(&[(
        "  app { name: \"Tea\", icon: hero }",
        &["\"Tea\": string", "hero: ImageAsset"],
    )]);
}
