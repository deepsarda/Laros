//! Whole components with the mistakes that are made most, and the same ones mended.

use crate::shown::misfits_in;

/// Checks the misfits of a component, and that the mended one has none.
#[track_caller]
fn assert_component(wrong: &str, expected: &[&str], mended: &str) {
    let path = "components/shown.component.lr";
    assert_eq!(misfits_in(&[(path, wrong)]), expected, "{wrong}");
    assert_eq!(
        misfits_in(&[(path, mended)]),
        Vec::<String>::new(),
        "{mended}"
    );
}

#[test]
fn a_link_in_a_card_that_is_a_link() {
    assert_component(
        r#"record Product { string id; string name; string price }

component ProductCard(Product product) {
  <a href="/products/@{product.id}" class="card">
    <img src="/products/@{product.id}.png" alt="" />
    <div class="text">
      <h2>@{product.name}</h2>
      <p>@{product.price} <a href="/cart">Add to cart</a></p>
    </div>
  </a>
}
"#,
        &[r#"Closed: <a href="/cart">, by <a href="/products/@{product.id}" class="card">"#],
        r#"record Product { string id; string name; string price }

component ProductCard(Product product) {
  <div class="card">
    <img src="/products/@{product.id}.png" alt="" />
    <div class="text">
      <h2><a href="/products/@{product.id}">@{product.name}</a></h2>
      <p>@{product.price} <a href="/cart">Add to cart</a></p>
    </div>
  </div>
}
"#,
    );
}

#[test]
fn a_list_and_a_box_in_a_paragraph() {
    assert_component(
        r#"component Plan(string name, List<string> features) {
  <section>
    <p>
      The <b>@{name}</b> plan has:
      <ul>
        @for (string feature of features; key feature) { <li>@{feature}</li> }
      </ul>
    </p>
    <p class="note"><div class="icon">i</div> Prices are without tax.</p>
  </section>
}
"#,
        &[
            "Closed: <ul>, by <p>",
            r#"Closed: <div class="icon">, by <p class="note">"#,
        ],
        r#"component Plan(string name, List<string> features) {
  <section>
    <p>The <b>@{name}</b> plan has:</p>
    <ul>
      @for (string feature of features; key feature) { <li>@{feature}</li> }
    </ul>
    <p class="note"><span class="icon">i</span> Prices are without tax.</p>
  </section>
}
"#,
    );
}

/// The example `CountTable` of the design, and rows from a loop.
#[test]
fn rows_directly_in_a_table() {
    assert_component(
        "component CountTable(number n) {\n  <table><tr><td>@{n}</td></tr></table>\n}\n",
        &["Added tbody: <tr>, by <table>"],
        "component CountTable(number n) {\n  <table><tbody><tr><td>@{n}</td></tr></tbody></table>\n}\n",
    );
    assert_component(
        r#"record Plan { string id; string name; number monthly }

component PriceTable(List<Plan> plans) {
  <table>
    <caption>Plans</caption>
    <tr><th>Name</th><th>Each month</th></tr>
    @for (Plan p of plans; key p.id) {
      <tr class="plan"><td>@{p.name}</td><td>@{p.monthly}</td></tr>
    }
  </table>
}
"#,
        &[r#"Added tbody: <tr> + <tr class="plan">, by <table>"#],
        r#"record Plan { string id; string name; number monthly }

component PriceTable(List<Plan> plans) {
  <table>
    <caption>Plans</caption>
    <thead>
      <tr><th>Name</th><th>Each month</th></tr>
    </thead>
    <tbody>
      @for (Plan p of plans; key p.id) {
        <tr class="plan"><td>@{p.name}</td><td>@{p.monthly}</td></tr>
      }
    </tbody>
  </table>
}
"#,
    );
}

#[test]
fn a_text_for_an_empty_list_directly_in_a_table() {
    assert_component(
        r#"component Names(List<string> names) {
  <table>
    <tbody>
      @if (names.isEmpty) { <p>Nobody is here yet.</p> }
      @for (string name of names; key name) { <tr><td>@{name}</td></tr> }
    </tbody>
  </table>
}
"#,
        &["Moved: <p>, by <table>"],
        r#"component Names(List<string> names) {
  <table>
    <tbody>
      @if (names.isEmpty) { <tr><td><p>Nobody is here yet.</p></td></tr> }
      @for (string name of names; key name) { <tr><td>@{name}</td></tr> }
    </tbody>
  </table>
}
"#,
    );
}

#[test]
fn a_form_in_a_form() {
    assert_component(
        r#"component Settings(string name) {
  <form class="settings">
    <label>Name <input name="name" value=@{name} /></label>
    <fieldset>
      <legend>Picture</legend>
      <form class="picture"><input type="file" name="picture" /><button>Upload</button></form>
    </fieldset>
    <button>Save</button>
  </form>
}
"#,
        &[r#"Dropped: <form class="picture">, by <form class="settings">"#],
        r#"component Settings(string name) {
  <form class="settings">
    <label>Name <input name="name" value=@{name} /></label>
    <button>Save</button>
  </form>
  <form class="picture"><input type="file" name="picture" /><button>Upload</button></form>
}
"#,
    );
}

#[test]
fn a_button_in_a_button() {
    assert_component(
        r#"component Note(string title, (() => void) onOpen, (() => void) onDelete) {
  <button class="note" on:click=@{onOpen}>
    <span>@{title}</span>
    <button class="delete" on:click=@{onDelete}>Delete</button>
  </button>
}
"#,
        &[
            r#"Closed: <button class="delete" on:click=@{onDelete}>, by <button class="note" on:click=@{onOpen}>"#,
        ],
        r#"component Note(string title, (() => void) onOpen, (() => void) onDelete) {
  <div class="note">
    <button on:click=@{onOpen}><span>@{title}</span></button>
    <button class="delete" on:click=@{onDelete}>Delete</button>
  </div>
}
"#,
    );
}

/// A component often is one part of a list, a table or a drawing, and another one has the rest.
#[test]
fn a_part_alone_fits_in_a_component_of_its_own() {
    for alone in [
        "component Item(string name) {\n  <li>@{name}</li>\n}\n",
        "component Item(string name) {\n  <li>@{name}</li>\n  <li>and more</li>\n}\n",
        "component Term(string name, string text) {\n  <dt>@{name}</dt>\n  <dd>@{text}</dd>\n}\n",
        "component Row(string name) {\n  <tr><td>@{name}</td></tr>\n}\n",
        "component Cell(string name) {\n  <td>@{name}</td>\n}\n",
        "component Choice(string name) {\n  <option value=@{name}>@{name}</option>\n}\n",
        "component Dot(number x, number y) {\n  <circle cx=@{x} cy=@{y} r=\"2\" />\n}\n",
        "component Dots(number x) {\n  <g><circle cx=@{x} r=\"2\" /><path d=\"M0 0\" /></g>\n}\n",
        // In a `<div>` it isn't what HTML's rules ask for, but a browser leaves it there.
        "component Items(string name) {\n  <div><li>@{name}</li></div>\n}\n",
    ] {
        assert_eq!(
            misfits_in(&[("components/alone.component.lr", alone)]),
            Vec::<String>::new(),
            "{alone}"
        );
    }
}

#[test]
fn parts_of_a_drawing_outside_of_an_svg() {
    assert_component(
        r#"component Save(boolean done) {
  <button>
    @if (done) { <path d="M4 12l5 5L20 6" /> } else { <circle cx="12" cy="12" r="9" /> }
    Save
  </button>
}
"#,
        &[
            r#"Kind: <path d="M4 12l5 5L20 6" />, by <button>"#,
            r#"Kind: <circle cx="12" cy="12" r="9" />, by <button>"#,
        ],
        r#"component Save(boolean done) {
  <button>
    <svg viewBox="0 0 24 24">
      @if (done) { <path d="M4 12l5 5L20 6" /> } else { <circle cx="12" cy="12" r="9" /> }
    </svg>
    Save
  </button>
}
"#,
    );
}

#[test]
fn a_label_in_an_svg() {
    assert_component(
        r#"component Chart(string name) {
  <svg viewBox="0 0 100 40">
    <rect width="40" height="20" />
    <p>@{name}</p>
    <label>@{name}</label>
  </svg>
}
"#,
        &[
            "Closed: <p>, by <svg viewBox=\"0 0 100 40\">",
            "Kind: <label>, by <svg viewBox=\"0 0 100 40\">",
        ],
        r#"component Chart(string name) {
  <svg viewBox="0 0 100 40">
    <rect width="40" height="20" />
    <text x="4" y="12">@{name}</text>
    <foreignObject y="20" width="40" height="20"><p>@{name}</p><label>@{name}</label></foreignObject>
  </svg>
}
"#,
    );
}

#[test]
fn a_select_with_its_options() {
    assert_component(
        r#"component Country(List<string> countries) {
  <select name="country">
    <option value="">Choose one</option>
    <input name="filter" />
    @for (string country of countries; key country) { <option>@{country}</option> }
  </select>
}
"#,
        &[r#"Closed: <input name="filter" />, by <select name="country">"#],
        r#"component Country(List<string> countries) {
  <select name="country">
    <option value="">Choose one</option>
    <hr />
    <optgroup label="All">
      @for (string country of countries; key country) { <option>@{country}</option> }
    </optgroup>
  </select>
}
"#,
    );
}

#[test]
fn a_select_that_shows_the_chosen_option() {
    assert_component(
        r#"component Pet(string first) {
  <select name="pet">
    <button><selectedcontent><span>@{first}</span></selectedcontent></button>
    <option><span class="icon">C</span> Cat</option>
    <option><span class="icon">D</span> Dog</option>
  </select>
}
"#,
        &["Filled: <selectedcontent>, by <selectedcontent>"],
        r#"component Pet(string first) {
  <label>@{first}</label>
  <select name="pet">
    <button><selectedcontent></selectedcontent></button>
    <option><span class="icon">C</span> Cat</option>
    <option><span class="icon">D</span> Dog</option>
  </select>
}
"#,
    );
}
