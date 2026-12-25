//! What the words of the table are about. All words of a topic share its explanation, its example and
//! its page of the documentation (`docs/errors.md`, "What a row holds").

macro_rules! topics {
    ($( $topic:ident $name:literal: $explanation:literal, $example:literal; )*) => {
        /// What a word of the table is about.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Topic {
            $($topic,)*
        }

        impl Topic {
            /// Every topic, by name.
            pub const ALL: &'static [Self] = &[$(Self::$topic,)*];

            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$topic => $name,)*
                }
            }

            /// How Laros does it, for someone who knows another language.
            #[must_use]
            pub const fn explanation(self) -> &'static str {
                match self {
                    $(Self::$topic => $explanation,)*
                }
            }

            /// Laros code that shows it.
            #[must_use]
            pub const fn example(self) -> &'static str {
                match self {
                    $(Self::$topic => $example,)*
                }
            }
        }
    };
}

topics! {
    Addresses "addresses":
        "A web address is a `Url` in Laros. `Url.parse` reads one from a text and gives you `null` if it isn't an address. After that you can ask for its parts, like `url.query`. To put a text of your own into an address, write it with `@{ }`, and it's encoded by itself. You need `Url.encode` only when you put an address together as a plain text, and `Url.decode` to get such a text back.",
        "Url? url = Url.parse(\"https://example.com/search?q=tea\")\nstring part = Url.encode(\"a b\")";
    Attributes "attributes":
        "Attributes have the same names as in HTML, so it's `class` and not `className`. To use a value from your code, write `@{ }` without quotes around it. If it's only a part of a text, it goes in the quotes, like `class=\"card @{size}\"`. For an event, write `on:` and its name. For a class that comes and goes, write `class:` and its name, and for a single style, `style:` and its name.",
        "<button class=\"big\" class:empty=@{count == 0} on:click=@{() => save()}>Save</button>";
    Browser "browser":
        "Everything that only a browser has starts with `dom.`, like `dom.window` and `dom.document`. That way you can see at once which code needs a browser. It works in an `effect`, in a `mount` and when someone clicks or types, but not in code that runs on the server.",
        "effect { dom.document.title = \"Todos\" }";
    Comments "comments":
        "There's just one kind of comment: `<!-- … -->`. It works everywhere, in code and between tags, and it can go over several lines.",
        "number count = 0 <!-- what's in the cart -->";
    Components "components":
        "A component looks like a function: it has a name and parameters. In its braces you write its variables, and then the tags it shows. You use each parameter by its name, so there's no `props` and no `this`. You don't have to import anything for this, because it's all part of the language.",
        "component Card(string title, Markup children) {\n  <section>\n    <h2>@{title}</h2>\n    @{children}\n  </section>\n}";
    Conditions "conditions":
        "With `if`, you put the test in parentheses and the code in braces. For more tests, go on with `else if`. Use `&&` when both have to be true, `||` when one is enough, and `!(…)` for the opposite. An `if` with an `else` can also give you a value, so you don't need `? :`. Right inside of a tag, put an `@` in front of the `if`.",
        "string size = if (count > 10) \"many\" else \"few\"\nif (count == 0) {\n  log.info(\"empty\")\n} else if (!(count == 1)) {\n  log.info(\"more than one\")\n}";
    Config "config":
        "All settings of your app are in the file `app.config.lr`, inside of `config { … }`. If your app needs a key or another value from outside, list it in the `env` block with its type. Then you can read it with `env.` and its name. The name `apiKey` stands for the variable `API_KEY`. Put `@masked` in front of a secret, and `public` in front of what the browser may see.",
        "config {\n  env {\n    @masked string apiKey\n  }\n}";
    Dates "dates":
        "Laros has a type for each kind of date. An `Instant` is a moment, and `time.now()` gives you the current one. A `PlainDate` is a day, a `PlainTime` is a time on the clock, and a `ZonedDateTime` is a moment together with its time zone. To measure how long something takes, call `time.elapsed()` before and after it, and subtract. That gives you a `Duration`.",
        "Instant now = time.now()\nPlainDate launch = \"2026-10-03\"";
    Effects "effects":
        "An `effect` runs in the browser as soon as the component is on the page. It runs again whenever something it uses changes, and you don't have to list what that is. If there's something to clean up, put that in a `cleanup` after it. To make something only once, like a chart, use `mount` instead.",
        "effect {\n  dom.document.title = title\n} cleanup {\n  dom.document.title = \"\"\n}";
    Elements "elements":
        "To get hold of an element on the page, make a `ref` with the element's type, and give it to the tag as its `ref`. The types of all elements start with `dom.`, like `dom.HTMLInputElement`. If you only want to remember a value, you don't need a `ref`. Use a normal variable with `mut` in front.",
        "ref dom.HTMLInputElement box\n<input ref=@{box} aria-label=\"Name\" />";
    Errors "errors":
        "Laros doesn't throw errors. If a function can fail, it gives back a `Result`, which is either `Ok(…)` with the value or `Err(…)` with what went wrong. You list what can go wrong in a `union`. When you call such a function, handle both with a `match`, or put a `?` after the call to pass the error on.",
        "union LoadError = NotFound | Offline\nfunction Result<string, LoadError> load(boolean online) {\n  if (!online) {\n    return Err(Offline)\n  }\n  return Ok(\"done\")\n}";
    Formatting "formatting":
        "`format` shows numbers, dates and money in your app's language, which you set with `locales` in `app.config.lr`. To sort text the way people expect it in that language, use `text.compare`. To split a text into the characters that people see, use `text.graphemes`, which counts an emoji as one.",
        "string price = format.money(Money(19999, Inr))";
    Forms "forms":
        "To connect an input with a variable, write `field=` and the variable. The input shows the value, and when someone types, the variable changes. For a whole form that goes to the server, make it with `formFor`. It checks the fields and tells you what's wrong.",
        "mut string title = \"\"\n<input field=@{title} aria-label=\"Title\" />";
    Functions "functions":
        "A function starts with `function`. Then comes the type of what it gives back, its name, and its parameters, each with its type in front. If it gives nothing back, write `void`. You can also write a function inside a component, and you don't need to wrap it in anything.",
        "function number add(number a, number b) {\n  return a + b\n}";
    Http "http":
        "To call another service from the server, use `http`. From the browser, use `http.browser`. For your own server you need neither: put `@public expose` in front of a function there, and you can call it like any other. If only some people may call it, use `expose` with `requires` instead.",
        "http.get<string>(\"https://example.com\")";
    Javascript "javascript":
        "A few things from JavaScript aren't in Laros, because you don't need them. It knows the type of every value, a value can't change behind your back, and code never comes out of a text.",
        "record Todo { string title }";
    Json "json":
        "`json.parse` reads a text and checks that it has the type you expect. That can fail, so you get a `Result`. `json.stringify` goes the other way and turns a value into text. If you don't know what the JSON looks like, use the type `Json`.",
        "record Todo { string title }\nfunction string write(Todo todo) {\n  return json.stringify(todo)\n}";
    Lambdas "lambdas":
        "A function without a name is just its parameters, an arrow and the result. The parameters go in parentheses, each with its type in front. After the arrow, you can write a value, or braces with more code. The type of such a function looks the same without the names, like `(number) => boolean`.",
        "(number) => number next = (number v) => v + 1";
    Lists "lists":
        "You write a list in square brackets, and its type is `List` with the type of its items. `length` tells you how many there are, and `has` if something is in it. `append` adds to a list that has `mut` in front, and `appended` gives you a new list instead. If you want each value only once, use a `Set`. To count, use `List.range`.",
        "List<number> scores = [1, 2, 3]\nnumber count = scores.length";
    Logging "logging":
        "To print something, use `log.info`, `log.warn` or `log.error`. The text comes first. After it, you can add values, each with a name, so that you can find them in the log again.",
        "log.info(\"saved\", id: 3)";
    Loops "loops":
        "A `for` goes through a list, and you write the type of the items in front of the name. To count, use `List.range`. A `while` goes on as long as its test is true, and `break` gets you out early. To show a list on the page, give each item a `key`. If the list is right inside of a tag, put an `@` in front of the `for`, too.",
        "for (number n of List.range(0, 10)) {\n  log.info(\"at\", n: n)\n}";
    Maps "maps":
        "A map remembers a value for each key. You write it in braces, and its type is `Map` with the types of the keys and the values. You can ask it for its `keys`, `values` and `entries`. `set` changes a map that has `mut` in front, and `with` gives you a new map instead. If you already know all the keys, make a `record`.",
        "Map<string, number> prices = { \"tea\": 3, \"milk\": 2 }\nList<string> names = prices.keys";
    Markup "markup":
        "You can write tags right in a component, as many as you like under each other. Between two tags you're writing text, so everything from your code needs an `@` there: `@{ }` for a value, `@if` to show something only sometimes, and `@for` for a list.",
        "<h1>Todos</h1>\n<main>\n  @if (count > 0) {\n    <p>@{count} left</p>\n  }\n</main>";
    Match "match":
        "A `match` looks at a value and picks the first case that fits. After each case comes an arrow and then the result. You don't need `break`, because only one case ever runs. If you forget a case, Laros tells you. With `_` you handle all the others at once.",
        "string label = match (count) {\n  0 => \"none\"\n  1 => \"one\"\n  _ => \"many\"\n}";
    Methods "methods":
        "To give a record functions of its own, write them in an `impl` with the record's name. In there, `self` is the value that the function was called on, and you don't have to write it as a parameter. If several types can do the same thing, describe it once in an `interface`.",
        "record Customer { string name }\nimpl Customer {\n  function string greeting() {\n    return \"Hi @{self.name}\"\n  }\n}";
    Null "null":
        "`null` is the only empty value there is. If something can be `null`, put a `?` after its type, like `string?`. You check for it with `== null`. In a handler, copy a value of the component into a variable first, and check the copy, because the value itself can change. With `??` you can say what to use instead, and `?.` reads a field only when there's a value.",
        "string? nickname = null\nstring name = nickname ?? \"friend\"";
    Numbers "numbers":
        "There's just one type for numbers, and it's `number`. Functions like `math.max` and `math.pow` are in `math`. To turn a text into a number, use `number.parse`, which gives you `null` if it isn't one. For money, use `Money`, because that's always exact.",
        "number big = math.max(3, 4)\nnumber? typed = number.parse(\"12\")";
    OtherLanguages "other languages":
        "Laros has only a few keywords, so some words you know from other languages aren't there. Code that belongs together goes in braces, and the braces can also be empty.",
        "if (count == 0) {}";
    Pages "pages":
        "Every page is a file with the name `page.lr` in the folder `routes`, and the folders it's in become its address. So `routes/blog/page.lr` is at `/blog`. For a part of the address that changes, put the folder's name in brackets, like `routes/blog/[slug]/page.lr`, and give the page a parameter with that name. The title and everything else for the page's `<head>` go in a `head` block.",
        "page About() {\n  head { title: \"About us\" }\n  <h1>About us</h1>\n}";
    Records "records":
        "A `record` keeps data together. You list its fields, each with its type in front. To make one, write its name and the fields, without `new`. To change a field, put `mut` in front of the variable and set it, like `user.name = \"Asha\"`. To get a changed copy instead, use `with`. Records can't inherit from each other, but you can put one inside another as a field.",
        "record Todo { string title, boolean done = false }\nTodo milk = Todo { title: \"Buy milk\" }\nTodo bought = milk.with(done: true)";
    Server "server":
        "You don't have to say for each part of a page where it runs, because Laros works that out by itself. Only files whose name ends in `.server.lr` and the files in `db/` always stay on the server. If the browser should be able to call a function in a server file, put `@public expose` in front. If only some people may call it, use `expose` with `requires` instead.",
        "@public expose function string greeting() {\n  return \"Hello\"\n}";
    Sharing "sharing":
        "To use something from another file, import it by its name at the top. In most files, everything can be imported. In a server, client or worker file, types can be imported, and of the functions only those with `export` in front. A function in a server file that the browser may call gets an `expose` instead.",
        "import { Card } from \"~/components/card.component\"";
    State "state":
        "If a value changes, put `mut` in front of its type. Then you can set it with a normal `=`, and the page updates by itself. If a value depends on others, put `derived` in front, and it's always up to date. With `local mut`, the browser even remembers the value for the next visit. A parameter changes when whoever uses the component passes something else. A variable without any of these words never changes.",
        "mut number count = 0\nderived number double = count * 2";
    Stores "stores":
        "If several components need the same data, put it in a `store`. Then put the store around them like a tag, for example `<Theme>`, and write `uses Theme` after the parameters of each component that needs it. To use it in the whole app, put the tag in `routes/layout.lr`.",
        "store Theme {\n  local mut string name = \"light\"\n}";
    Tests "tests":
        "A test is the word `test`, a name in quotes and a block of code. In it, you use `assert` to say what has to be true. You can write it right next to the code it checks, or in a file of its own whose name ends in `.test.lr`.",
        "test \"adds\" {\n  assert 1 + 1 == 2\n}";
    Texts "texts":
        "Text goes in double quotes. To put a value into it, write `@{ }` around the value. If you're looking for a pattern, use `regex`. To turn a text into bytes, use `Bytes.from`, and `string.from` turns them back into text.",
        "string name = \"Ana\"\nstring greeting = \"Hi @{name}\"";
    Timers "timers":
        "In the browser, `after` runs code once after some time, and `every` runs it again and again. `everyFrame` runs it before each new frame, and tells you how much time has passed. They all stop by themselves when the component goes away. In server code, use `sleep` to wait.",
        "after(3s) { log.info(\"three seconds later\") }\nevery(5s) { log.info(\"again\") }";
    Types "types":
        "The types you'll need most are `string`, `number` and `boolean`. A type always comes in front of the name. To check which type a value has, use `is`. Inside of that `if`, Laros knows it, too, as long as the value can't change in between. There's no type for just anything, so write the one the value really has.",
        "string name = \"Ana\"\nnumber age = 30";
    Unions "unions":
        "If a value is always one of a few, make a `union` and list them with a `|` between them. Their names start with a capital letter, and each one can have fields of its own. If one is called something else in your JSON, put that name in front of it with `@named`.",
        "union Plan = Free | Paid(number seats)";
    Values "values":
        "To make a variable, write its type, its name and its value. It can't change later, unless you put `mut` in front of the type. Each one gets a line of its own, so you don't need a `;` at the end.",
        "string name = \"Ana\"\nmut number count = 0";
    Waiting "waiting":
        "You don't need a special word to wait for something. In server code, each line starts when the one above it is done. In a component, a call to the server gives you an `Async`, and with a `match` you say what to show while it's loading, when it's there and when it failed. A click never waits: to save something, make an `action` and run it, and it tells you if it's still on its way or has failed. To start several calls at the same time in server code, use `Async.all`.",
        "function string load(string name) {\n  return \"page @{name}\"\n}\nfunction List<string> both() {\n  return Async.all(load(\"a\"), load(\"b\"))\n}";
}
