//! A collection's entries (API reference → 3.9 `content`; 13.3 Files, folders and routes, `collection Name from "glob" {
//! fields }`): `content.Recipe.all()`, and an entry's own fields beside the three that every entry has.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::T015;

use crate::rows_in_a_project::InProject;

use super::{may_be_null, mismatch, near_member, no_member};

const RECIPES: &str = "\
collection Recipe from \"content/recipes/*.md\" {
  string title
  PlainDate published
  ImageAsset? cover
  boolean draft = false
  List<string> tags = []
}
";

const PAGE: InProject<'static> = InProject {
    path: "routes/recipes/[slug]/page.lr",
    item: "RecipePage",
    before: "import { Recipe } from \"~/recipes.content\"\npage RecipePage(string slug) {",
    after: "}\n",
    beside: &[("recipes.content.lr", RECIPES)],
    without_a_type: &["content", "content.Recipe"],
};

/// A component that's given an entry.
const CARD: InProject<'static> = InProject {
    path: "components/recipe-card.component.lr",
    item: "RecipeCard",
    before: "import { Recipe } from \"~/recipes.content\"\ncomponent RecipeCard(Recipe recipe) {",
    ..PAGE
};

#[test]
fn a_collection_gives_all_of_its_entries() {
    PAGE.assert_types(&[
        (
            "List<Recipe> recipes = content.Recipe.all()",
            &["content.Recipe.all(): List<Recipe>"],
        ),
        // The type has the collection's full name too.
        (
            "List<content.Recipe> recipes = content.Recipe.all()",
            &["content.Recipe.all(): List<Recipe>"],
        ),
        (
            "Recipe recipe = content.Recipe.all().find((Recipe r) => r.slug == slug) ?? notFound",
            &[
                "content.Recipe.all(): List<Recipe>",
                "r: Recipe",
                "r.slug: string",
                "slug: string",
                "r.slug == slug: boolean",
                "(Recipe r) => r.slug == slug: (Recipe) => boolean",
                "content.Recipe.all().find((Recipe r) => r.slug == slug): Recipe?",
                "notFound: never",
                "content.Recipe.all().find((Recipe r) => r.slug == slug) ?? notFound: Recipe",
            ],
        ),
        (
            "<ul>@for (Recipe recipe of content.Recipe.all(); key recipe.slug) { <li>@{recipe.title}</li> }</ul>",
            &[
                "content.Recipe.all(): List<Recipe>",
                "recipe: Recipe",
                "recipe.slug: string",
                "recipe: Recipe",
                "recipe.title: string",
            ],
        ),
    ]);
}

#[test]
fn an_entry_has_its_own_fields() {
    CARD.assert_types(&[
        (
            "derived string title = recipe.title",
            &["recipe: Recipe", "recipe.title: string"],
        ),
        (
            "derived PlainDate published = recipe.published",
            &["recipe: Recipe", "recipe.published: PlainDate"],
        ),
        (
            "derived number? width = recipe.cover?.width",
            &[
                "recipe: Recipe",
                "recipe.cover: ImageAsset?",
                "recipe.cover?.width: number?",
            ],
        ),
        // A default makes no field optional for the one who reads it.
        (
            "derived boolean draft = recipe.draft",
            &["recipe: Recipe", "recipe.draft: boolean"],
        ),
        (
            "derived number many = recipe.tags.length",
            &[
                "recipe: Recipe",
                "recipe.tags: List<string>",
                "recipe.tags.length: number",
            ],
        ),
    ]);
}

#[test]
fn every_entry_has_a_slug_and_a_body() {
    CARD.assert_types(&[
        (
            "derived string slug = recipe.slug",
            &["recipe: Recipe", "recipe.slug: string"],
        ),
        (
            "derived SafeHtml body = recipe.body",
            &["recipe: Recipe", "recipe.body: SafeHtml"],
        ),
        (
            "derived number long = recipe.bodyText.length",
            &[
                "recipe: Recipe",
                "recipe.bodyText: string",
                "recipe.bodyText.length: number",
            ],
        ),
        (
            "<article>@{recipe.body}</article>",
            &["recipe: Recipe", "recipe.body: SafeHtml"],
        ),
    ]);
}

#[test]
fn a_member_that_an_entry_does_not_have() {
    CARD.assert_mistakes(vec![
        (
            "derived string title = «recipe.titel»",
            near_member("Recipe", "titel", "title"),
            "derived string title = recipe.title",
        ),
        (
            "derived string text = «recipe.bodytext»",
            near_member("Recipe", "bodytext", "bodyText"),
            "derived string text = recipe.bodyText",
        ),
        // The front matter has no such field.
        (
            "derived string who = «recipe.author»",
            no_member("Recipe", "author"),
            "derived string who = recipe.title",
        ),
        // `all` belongs to the collection.
        (
            "derived List<Recipe> others = «recipe.all»()",
            no_member("Recipe", "all"),
            "List<Recipe> others = content.Recipe.all()",
        ),
    ]);
}

/// "It's the only function a collection has" (Guide → Content collections).
#[test]
fn a_collection_has_only_all() {
    let one = "Recipe? recipe = content.Recipe.all().find((Recipe r) => r.slug == slug)";
    PAGE.assert_mistakes(vec![
        (
            "Recipe? recipe = «content.Recipe.get»(slug)",
            no_member("content.Recipe", "get"),
            one,
        ),
        (
            "Recipe? recipe = «content.Recipe.find»((Recipe r) => r.slug == slug)",
            no_member("content.Recipe", "find"),
            one,
        ),
        (
            "List<Recipe> recipes = «content.Recipe.al»()",
            near_member("content.Recipe", "al", "all"),
            "List<Recipe> recipes = content.Recipe.all()",
        ),
        // An entry's field.
        (
            "<p>@{«content.Recipe.title»}</p>",
            no_member("content.Recipe", "title"),
            "<p>@{content.Recipe.all().first?.title ?? \"\"}</p>",
        ),
    ]);
}

#[test]
fn a_list_of_entries_is_not_one_entry() {
    PAGE.assert_mistakes(vec![
        (
            "Recipe recipe = «content.Recipe.all()»",
            mismatch("List<Recipe>", "Recipe"),
            "List<Recipe> recipes = content.Recipe.all()",
        ),
        (
            "Recipe recipe = «content.Recipe.all().find((Recipe r) => r.slug == slug)»",
            mismatch("Recipe?", "Recipe"),
            "Recipe? recipe = content.Recipe.all().find((Recipe r) => r.slug == slug)",
        ),
        (
            "List<Recipe> recipes = content.Recipe.all()\n<p>@{«recipes.title»}</p>",
            no_member("List<Recipe>", "title"),
            "List<Recipe> recipes = content.Recipe.all()\n<p>@{recipes.first?.title ?? \"\"}</p>",
        ),
        (
            "List<Recipe> recipes = «content.Recipe.all(slug)»",
            T015::WrongArgCount {
                callee: "all",
                expected: "0 arguments",
                found: Arg::Count(1),
            }
            .into(),
            "List<Recipe> recipes = content.Recipe.all()",
        ),
    ]);
}

#[test]
fn a_field_of_an_entry_used_as_another_type() {
    CARD.assert_mistakes(vec![
        (
            "derived string day = «recipe.published»",
            mismatch("PlainDate", "string"),
            "derived PlainDate day = recipe.published",
        ),
        // The body is HTML, and its text has a field of its own.
        (
            "derived string text = «recipe.body»",
            mismatch("SafeHtml", "string"),
            "derived string text = recipe.bodyText",
        ),
        (
            "derived number width = «recipe.cover.width»",
            may_be_null("ImageAsset", "width"),
            "derived number? width = recipe.cover?.width",
        ),
    ]);
}
