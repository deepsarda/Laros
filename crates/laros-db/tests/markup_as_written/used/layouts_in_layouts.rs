//! A page in many layouts, one in the other (Compiler → 20. The parse-back check → A page inside its layouts:
//! `layout_fit`). What doesn't fit in the elements of the first is asked of the next one, and so on, down to the page.

use std::cell::Cell;
use std::sync::Arc;

use laros_base::{ItemKey, Name};
use laros_parse_back::{Bodies, MarkupShape, Misfit, ShapeKind, Unfit, layout_fit};

use super::{Project, name_of};
use crate::shown::markup_of;

/// A project, and how many times the check has read the markup of one of its bodies.
struct Counted {
    project: Project,
    reads: Cell<usize>,
}

impl Bodies for Counted {
    fn shape(&self, item: &ItemKey) -> Option<Arc<MarkupShape>> {
        self.reads.set(self.reads.get() + 1);
        self.project.shape(item)
    }

    fn misfits(&self, item: &ItemKey) -> Arc<[Misfit]> {
        self.project.misfits(item)
    }

    fn unfit_in(&self, item: &ItemKey, element: &Name) -> Arc<[Unfit]> {
        self.project.unfit_in(item, element)
    }
}

/// What of a page in `depth` layouts doesn't fit in the `<p>` of the first, and how many times the check has read a
/// body for that. Each layout below the first has the markup `below`.
fn check(depth: usize, below: &str) -> (Vec<String>, usize) {
    let mut folder = "routes".to_owned();
    let mut files = vec![];
    for n in 0..depth {
        let markup = if n == 0 { "<p>@{children}</p>" } else { below };
        let layout = format!("layout L{n}(Markup children) {{ {markup} }}");
        files.push((format!("{folder}/layout.lr"), layout));
        folder += &format!("/a{n}");
    }
    let page = "page Home() { <h1>Hi</h1> }".to_owned();
    files.push((format!("{folder}/page.lr"), page));

    let files: Vec<_> = files
        .iter()
        .map(|(path, text)| (&**path, &**text))
        .collect();
    let (written, _) = markup_of(&files);
    let route: Vec<ItemKey> = written.iter().map(|it| it.item.clone()).collect();
    assert_eq!(route.len(), depth + 1);
    let bodies = Counted {
        project: Project::new(written.iter(), false),
        reads: Cell::new(0),
    };
    let found = layout_fit(&route, &bodies)
        .into_iter()
        .map(|(shape, misfit)| {
            let ShapeKind::Use { item, .. } = &shape.nodes[misfit.nodes[0]].kind else {
                panic!("{misfit:?} isn't about what stands in place of `children`")
            };
            let unfit = misfit.unfit.expect("what doesn't fit");
            let ShapeKind::Element { name, .. } = unfit.node else {
                panic!("{:?} is no element", unfit.node)
            };
            assert_eq!(unfit.written_in, None);
            format!("<{name}> of {}, by <{}>", name_of(item), misfit.blamed.name)
        });
    (found.collect(), bodies.reads.get())
}

/// A layout that shows its page twice has an error, and the check of its pages runs as well. Each one more, inside the
/// others, takes as many steps as the one before it, and not twice as many as all of them.
#[test]
fn each_layout_more_takes_the_same_number_of_steps() {
    for below in [
        "<span>@{children}</span>",
        "<span>@{children}</span> <b>@{children}</b>",
        "<span>@{children}</span> <b>@{children}</b> <i>@{children}</i>",
    ] {
        let reads: Vec<usize> = (2..=10)
            .map(|depth| {
                let (found, reads) = check(depth, below);
                assert_eq!(found, ["<h1> of Home, by <p>"], "{depth} times {below}");
                reads
            })
            .collect();
        let more: Vec<usize> = reads.windows(2).map(|two| two[1] - two[0]).collect();
        assert_eq!(more, vec![more[0]; more.len()], "{reads:?} of {below}");
    }
}
