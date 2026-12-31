//! How many links a body has whose names are each made from the one before. A `Uses` link goes from "a node → a node that
//! reads its value" (The graph → 21. Links → The eight kinds), and a name stands for the nodes that its value is made from.

use laros_db::graph::body::body_graph;
use laros_db::{ItemId, file_items};

use crate::apps::errors_of;
use crate::routes::{path, project};

/// The number of links in the body of the function `code`.
fn links(code: &str) -> usize {
    const FILE: &str = "lib/a.lr";
    let db = project(&[(FILE, code)]);
    assert_eq!(errors_of(&db), Vec::<String>::new(), "{code}");
    let items = file_items(&db, db.laros_file(&path(FILE)).expect("a Laros file"));
    let function = items.all_items().next().expect("a function").key.clone();
    let graph = body_graph(&db, ItemId::new(&db, function));
    graph.bodies.iter().map(|body| body.links.len()).sum()
}

/// `depth` times `open`, one in the other. In each, `#` is its own number, and `<` the one of the name before it.
fn nested(depth: usize, [before, open, inside, close, after]: [&str; 5]) -> String {
    let mut code = before.to_owned();
    for n in 1..=depth {
        code += &open
            .replace('#', &n.to_string())
            .replace('<', &(n - 1).to_string());
    }
    code += &inside.replace('#', &depth.to_string());
    code += &close.repeat(depth);
    code + after
}

/// A name for a value that reads another name twice, like `a0 + a0`, stands for what that one is made from, and not for
/// it twice. Else 18 of them, one in the other, would make 786,430 links.
#[test]
fn each_name_made_from_the_one_before_adds_the_same_number_of_links() {
    let rows = [
        [
            "function number f(number a0) {\n  return ",
            "match (a< + a<) { number a# => ",
            "a#",
            " }",
            "\n}\n",
        ],
        [
            "function number f(number a0) {\n  mut number n = 0\n  ",
            "for (number a# of [a<, a<]) { ",
            "n = a#",
            " }",
            "\n  return n\n}\n",
        ],
    ];
    for row in rows {
        let links: Vec<usize> = (1..=10).map(|depth| links(&nested(depth, row))).collect();
        let more: Vec<usize> = links.windows(2).map(|two| two[1] - two[0]).collect();
        assert_eq!(more, vec![more[0]; more.len()], "{links:?} of {}", row[1]);
    }
}
