//! The names of HTML and SVG elements (Language specification → Markup → Tags, rule 1). They
//! only tell which of the two an element is meant to be, never where one may stand.

/// Which of the two lists an element's name is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NameClass {
    Html,
    Svg,
    /// On both, like `<a>` and `<title>`, or on neither. What it becomes depends on what's around
    /// it, so the check takes it as the parser reads it. A name on neither has its error already.
    Either,
}

impl NameClass {
    pub(crate) fn of(name: &str) -> Self {
        // The name of an element that a script defines holds a `-`, and only HTML has those.
        let is_html = HTML.binary_search(&name).is_ok() || name.contains('-');
        match (is_html, SVG.binary_search(&name).is_ok()) {
            (true, false) => Self::Html,
            (false, true) => Self::Svg,
            (true, true) | (false, false) => Self::Either,
        }
    }
}

/// The elements of the HTML standard's index, sorted. `svg` isn't here, though the index has it:
/// an `<svg>` is an SVG element wherever it stands.
#[rustfmt::skip]
const HTML: &[&str] = &[
    "a", "abbr", "address", "area", "article", "aside", "audio", "b", "base", "bdi", "bdo",
    "blockquote", "body", "br", "button", "canvas", "caption", "cite", "code", "col", "colgroup",
    "data", "datalist", "dd", "del", "details", "dfn", "dialog", "div", "dl", "dt", "em", "embed",
    "fieldset", "figcaption", "figure", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6",
    "head", "header", "hgroup", "hr", "html", "i", "iframe", "img", "input", "ins", "kbd", "label",
    "legend", "li", "link", "main", "map", "mark", "math", "menu", "meta", "meter", "nav",
    "noscript", "object", "ol", "optgroup", "option", "output", "p", "picture", "pre", "progress",
    "q", "rp", "rt", "ruby", "s", "samp", "script", "search", "section", "select",
    "selectedcontent", "slot", "small", "source", "span", "strong", "style", "sub", "summary",
    "sup", "table", "tbody", "td", "template", "textarea", "tfoot", "th", "thead", "time", "title",
    "tr", "track", "u", "ul", "var", "video", "wbr",
];

/// The elements of SVG 2's index, sorted.
#[rustfmt::skip]
const SVG: &[&str] = &[
    "a", "animate", "animateMotion", "animateTransform", "circle", "clipPath", "defs", "desc",
    "ellipse", "feBlend", "feColorMatrix", "feComponentTransfer", "feComposite",
    "feConvolveMatrix", "feDiffuseLighting", "feDisplacementMap", "feDistantLight", "feDropShadow",
    "feFlood", "feFuncA", "feFuncB", "feFuncG", "feFuncR", "feGaussianBlur", "feImage", "feMerge",
    "feMergeNode", "feMorphology", "feOffset", "fePointLight", "feSpecularLighting", "feSpotLight",
    "feTile", "feTurbulence", "filter", "foreignObject", "g", "image", "line", "linearGradient",
    "marker", "mask", "metadata", "mpath", "path", "pattern", "polygon", "polyline",
    "radialGradient", "rect", "script", "set", "stop", "style", "svg", "switch", "symbol", "text",
    "textPath", "title", "tspan", "use", "view",
];
