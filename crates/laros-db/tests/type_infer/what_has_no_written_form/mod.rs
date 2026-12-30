//! A value that's written down has to have a form there: as JSON, or as one text (Language specification → Types →
//! How a value is written as JSON; API reference → 5.2 The text-form rule). What a declaration writes down, like a
//! cookie, is in `type_decls`.

mod as_json;
mod as_one_text;
mod sent_read_and_logged;

/// Types with a form, and types with a part that has none.
const TYPES: &str = "\
newtype ProductId(string)
record Line { ProductId product; number count; Money<Inr> price }
record Cart {
  List<Line> lines
  Map<ProductId, number> left
  Set<PlainDate> days
  Pii<string>? email
  Size weight
  Percent off
  Url site
  SafeHtml note
  Result<Duration, Full> wait
}
record Full {}
record Tree { string name; List<Tree> below }
record SignIn { string name; Password password }
record Attempt { SignIn by; number count }
record Rule { string name; List<Rule> inside; Regex pattern }
record Kept<T> { T value; Instant at }
union Show = All | Open | Done
union Shape = Circle(number radius) | Dot
union Task = Run(() => void act) | Stop
union Found = type Cart | type SignIn
";
