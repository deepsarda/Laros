//! The names of the elements and the events that browsers have (Language specification → Markup → Tags, rule 1).

/// Whether HTML has the element `name`. `svg` counts as one of SVG's.
#[must_use]
pub fn is_html_element(name: &str) -> bool {
    HTML.binary_search(&name).is_ok()
}

/// Whether SVG has the element `name`. A few, like `<a>` and `<title>`, are in both.
#[must_use]
pub fn is_svg_element(name: &str) -> bool {
    SVG.binary_search(&name).is_ok()
}

/// Whether HTML, SVG or MathML has the element `name`.
pub(crate) fn is_element(name: &str) -> bool {
    let lists = [HTML, SVG, MATH];
    lists.iter().any(|list| list.binary_search(&name).is_ok())
}

/// The name of every element that markup may hold beside those with a `-`, which a script defines.
pub(crate) fn element_names() -> impl Iterator<Item = &'static str> {
    [HTML, SVG, MATH].into_iter().flatten().copied()
}

/// The events that a browser sends by itself.
pub(crate) fn event_names() -> impl Iterator<Item = &'static str> {
    EVENTS.iter().copied()
}

/// Whether browsers send the event `name` by themselves.
#[must_use]
pub fn is_browser_event(name: &str) -> bool {
    EVENTS.binary_search(&name).is_ok()
}

/// Whether the event `name` comes with a click, a key press or a submit.
#[must_use]
pub fn comes_with_a_click(name: &str) -> bool {
    BY_A_CLICK.binary_search(&name).is_ok()
}

/// Whether `name` is the attribute in which HTML writes the code of an event, like `onclick`.
#[must_use]
pub fn is_handler_attribute(name: &str) -> bool {
    name.strip_prefix("on").is_some_and(is_browser_event)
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

/// The elements inside a `<math>`, as MathML Core lists them, sorted.
#[rustfmt::skip]
const MATH: &[&str] = &[
    "annotation", "annotation-xml", "maction", "merror", "mfrac", "mi", "mmultiscripts", "mn",
    "mo", "mover", "mpadded", "mphantom", "mprescripts", "mroot", "mrow", "ms", "mspace", "msqrt",
    "mstyle", "msub", "msubsup", "msup", "mtable", "mtd", "mtext", "mtr", "munder", "munderover",
    "none", "semantics",
];

/// The events of a click, a key press or a submit, sorted: a browser lets the code that one of them runs ask the visitor
/// something.
#[rustfmt::skip]
const BY_A_CLICK: &[&str] = &[
    "auxclick", "click", "dblclick", "keydown", "keypress", "keyup", "mousedown", "mouseup",
    "pointerdown", "pointerup", "submit", "touchend",
];

/// The events of a browser's elements, of its window and of its document, sorted. A script may send others.
#[rustfmt::skip]
const EVENTS: &[&str] = &[
    "DOMContentLoaded", "abort", "afterprint", "animationcancel", "animationend",
    "animationiteration", "animationstart", "appinstalled", "auxclick", "beforeinput",
    "beforeinstallprompt", "beforematch", "beforeprint", "beforetoggle", "beforeunload", "begin",
    "blur", "cancel", "canplay", "canplaythrough", "change", "click", "close", "command",
    "compositionend", "compositionstart", "compositionupdate", "contextlost", "contextmenu",
    "contextrestored", "copy", "cuechange", "cut", "dblclick", "devicemotion", "deviceorientation",
    "deviceorientationabsolute", "drag", "dragend", "dragenter", "dragleave", "dragover",
    "dragstart", "drop", "durationchange", "emptied", "encrypted", "end", "ended",
    "enterpictureinpicture", "error", "focus", "focusin", "focusout", "formdata", "freeze",
    "fullscreenchange", "fullscreenerror", "gamepadconnected", "gamepaddisconnected",
    "gotpointercapture", "hashchange", "input", "invalid", "keydown", "keypress", "keyup",
    "languagechange", "leavepictureinpicture", "load", "loadeddata", "loadedmetadata", "loadstart",
    "lostpointercapture", "message", "messageerror", "mousedown", "mouseenter", "mouseleave",
    "mousemove", "mouseout", "mouseover", "mouseup", "offline", "online", "orientationchange",
    "pagehide", "pagereveal", "pageshow", "pageswap", "paste", "pause", "play", "playing",
    "pointercancel", "pointerdown", "pointerenter", "pointerleave", "pointerlockchange",
    "pointerlockerror", "pointermove", "pointerout", "pointerover", "pointerrawupdate", "pointerup",
    "popstate", "prerenderingchange", "progress", "ratechange", "readystatechange",
    "rejectionhandled", "repeat", "reset", "resize", "resume", "scroll", "scrollend",
    "scrollsnapchange", "scrollsnapchanging", "securitypolicyviolation", "seeked", "seeking",
    "select", "selectionchange", "selectstart", "slotchange", "stalled", "storage", "submit",
    "suspend", "timeupdate", "toggle", "touchcancel", "touchend", "touchmove", "touchstart",
    "transitioncancel", "transitionend", "transitionrun", "transitionstart", "unhandledrejection",
    "unload", "visibilitychange", "volumechange", "waiting", "waitingforkey", "wheel",
];
