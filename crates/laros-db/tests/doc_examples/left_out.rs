//! The names that the document's whole files use and leave to the reader, beside the example
//! that uses them, each with why it may.
//!
//! **Read the example before you add to this list.** A name belongs here only when the example
//! neither declares it nor imports it, so that a real app's file would have to. An error at any
//! other name is a bug, of name lookup or of the document.

use laros_diagnostics::Code::{F007, F028, F034, F044};

use crate::check::LeftOut;

/// "An example declares what's new to it. A name it uses without declaring, like `Todo` or
/// `getPost`, is a record or a function of an ordinary app. Who is signed in is always the
/// record `Viewer`" (Language specification → How to read this specification → Marks and
/// examples).
const ORDINARY_APP: &str = "an ordinary app's own, which its section uses without declaring";

/// The example says so itself.
const IN_FIRST_LINE: &str = "its first line says whose they are";

/// In the document's order.
pub(crate) const LEFT_OUT: &[LeftOut] = &[
    LeftOut::of(
        "routes/shop/products.server.lr",
        "A first look",
        &[(F044, "all")],
        "the first look calls a database function that it doesn't print",
    ),
    LeftOut::of(
        "routes/api/stats/route.server.lr",
        "Give a function a public URL",
        &[(F034, "Stats")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/api/products/[id]/route.server.lr",
        "Give a function a public URL",
        &[(F034, "Product ProductError ProductId ApiClient")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/invoices/[id]/route.server.lr",
        "Handle raw requests",
        &[(F034, "OrderId Viewer"), (F007, "renderInvoice")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/blog/[slug]/post.server.lr",
        "Handle the function's own errors",
        &[(F034, "Post")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/blog/[slug]/page.lr",
        "Handle the function's own errors",
        &[(F034, "Post PostError"), (F007, "getPost")],
        "`getPost` and `PostError` are the file's printed above it, and `Post` is an ordinary app's",
    ),
    LeftOut::of(
        "routes/product/[id]/summary.server.lr",
        "Server code doesn't await",
        &[(F034, "Stock Review ProductId")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "db/products.lr",
        "Write database functions",
        &[(F034, "ProductId Product")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "shop/checkout.server.lr",
        "A service's own package",
        &[(F034, "CartLine Order")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "db/carts.lr",
        "A service's own package",
        &[(F034, "CartId Cart CartLine ProductId")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "shop/cart.server.lr",
        "A service's own package",
        &[
            (F034, "Cart CartId ProductId Product CartLine"),
            (F007, "cartId"),
        ],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "routes/login/sign-in.server.lr",
        "A service's own package",
        &[
            (
                F034,
                "SignInInput SignInError Cart User SessionId SessionData",
            ),
            (F007, "adoptGuestCart"),
        ],
        "the starter's and the shop's, as its first line says",
    ),
    LeftOut::of(
        "routes/signup/signup.server.lr",
        "A service's own package",
        &[
            (F034, "Viewer SignupError SignupInput Cart SessionData"),
            (F007, "u id adoptGuestCart"),
        ],
        "`u` and `id` are declared where its `...` is, and the rest is the starter's or the shop's",
    ),
    LeftOut::of(
        "db/orders.lr",
        "A service's own package",
        &[(F034, "Order OrderId")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "me.server.lr",
        "Server functions that need a signed-in user",
        &[(F034, "Viewer")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "header.component.lr",
        "Pages for everyone",
        &[(F034, "Viewer")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "shop/pay-button.component.lr",
        "A save sent again",
        &[(F034, "Cart")],
        "a comment beside its import says so: the example app's",
    ),
    LeftOut::of(
        "docs/doc-editor.component.lr",
        "Edit existing data with drafts",
        &[
            (F034, "DocId Doc DocError SaveError"),
            (F007, "getDoc saveDoc"),
        ],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "jobs/reminders.server.lr",
        "Run a function on a schedule",
        &[(F034, "Booking UserId"), (F007, "remind")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "notes.server.lr",
        "Personal data on the device",
        &[(F034, "Note NoteError Viewer")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "reports.server.lr",
        "Report progress",
        &[(F034, "Report ReportError Viewer Order"), (F044, "inMonth")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/blog/page.lr",
        "Use it in a page",
        &[(F034, "BlogPost")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "routes/blog/[slug]/page.lr",
        "Use it in a page",
        &[(F034, "BlogPost")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "reports.test.lr",
        "Fake data, states, time and users",
        &[(F028, "monthlyReport"), (F044, "isAdmin")],
        "another section prints `monthlyReport`, and `isAdmin` is a function you add to db/users.lr",
    ),
    LeftOut::of(
        "privacy.test.lr",
        "Check that nothing personal sits in a shared answer",
        &[(F034, "OrderId")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "greeting.server.lr",
        "Clauses",
        &[(F034, "Viewer")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "todos.server.lr",
        "What a module shares",
        &[(F034, "Viewer UserId")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "orders/receipt.server.lr",
        "4. Sensitive data: `Pii`, `Password` and masked keys",
        &[(F034, "Order"), (F007, "<ReceiptEmail")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/api/orders/[id]/route.server.lr",
        "5. Server functions, endpoints and raw routes",
        &[(F034, "Order OrderId ApiClient"), (F044, "byId")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/reports/[range]/route.server.lr",
        "A raw route's parameters",
        &[(F034, "Range Viewer")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "identity.server.lr",
        "Signing out",
        &[(F034, "UserId")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/webhooks/stripe/route.server.lr",
        "6.4 Webhooks",
        &[(F034, "Order UserId"), (F007, "tellPaid sendPaymentFailed")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/chat/chat.server.lr",
        "10. Actions, saves and streams",
        &[(F034, "Viewer")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/chat/page.lr",
        "10. Actions, saves and streams",
        &[(F034, "Viewer")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "passkeys.lr",
        "`onDone:`: keeping what a run made",
        &[(F034, "PasskeyId PasskeyError")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "passkeys.component.lr",
        "`onDone:`: keeping what a run made",
        &[(F034, "PasskeyId PasskeyError")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "passkey.lr",
        "Browser functions: the `task` context",
        &[
            (F034, "Viewer PasskeyError PasskeyOptions PasskeyAnswer"),
            (F007, "verifyPasskey"),
        ],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "team.server.lr",
        "10.8 Trips: how many times a click waits for the network",
        &[(F034, "UserId Viewer")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/team/page.lr",
        "10.8 Trips: how many times a click waits for the network",
        &[
            (F034, "InviteError Invite Teammate"),
            (F007, "findPerson addToTeam"),
        ],
        "all five are team.server.lr's, printed above it",
    ),
    LeftOut::second(
        "team.server.lr",
        "10.8 Trips: how many times a click waits for the network",
        &[
            (F034, "InviteError Invite Viewer Teammate"),
            (F007, "findPerson addToTeam"),
        ],
        "its first line says it stands beside the declarations above, and `Viewer` is the starter's",
    ),
    LeftOut::of(
        "routes/settings/page.lr",
        "`Upload`",
        &[
            (F034, "Viewer AvatarInput AvatarError"),
            (F007, "setAvatar <FieldNote"),
        ],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "compose.component.lr",
        "`*.client.lr`: code that runs only in the browser",
        &[(F034, "SendError Outgoing"), (F007, "deliver")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "notes.worker.lr",
        "`WorkerValue<T>`: what a worker keeps from the page",
        &[(F034, "NoteDoc Found")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "notes-search.component.lr",
        "`WorkerValue<T>`: what a worker keeps from the page",
        &[(F034, "NoteDoc Found")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "devices.server.lr",
        "15.5 Web push",
        &[(F034, "Viewer")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "orders.server.lr",
        "15.5 Web push",
        &[(F034, "UserId Order")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/product/[id]/product.server.lr",
        "The example",
        &[(
            F034,
            "Product ProductError ProductId Stock Review Viewer Cart",
        )],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/layout.lr",
        "The example",
        &[(F034, "Cart"), (F007, "<Header getMyCart")],
        "`getMyCart` is its section's product.server.lr's, and the rest is the shop's own",
    ),
    LeftOut::of(
        "routes/product/[id]/page.lr",
        "The example",
        &[
            (
                F034,
                "ProductId Product ProductError Stock Review Cart CartAdd CartError",
            ),
            (
                F007,
                "getProduct getStock recentlyViewed getReviews <RecentList <ReviewList getMyCart addToCart withItem",
            ),
        ],
        "the reads are its section's product.server.lr's, and the rest is the shop's own",
    ),
    LeftOut::of(
        "routes/(shop)/search/page.lr",
        "Example: one change moves code to the browser",
        &[(F034, "Hit"), (F007, "search <HitCard")],
        IN_FIRST_LINE,
    ),
    LeftOut::second(
        "routes/(shop)/search/page.lr",
        "Example: one change moves code to the browser",
        &[(F034, "Hit"), (F007, "search <HitCard")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "routes/product/[id]/reviews/page.lr",
        "3. A new route",
        &[(F034, "ProductId Review"), (F007, "getReviews <ReviewList")],
        "the shop's own, as in The graph",
    ),
    LeftOut::of(
        "db/lists.lr",
        "Recursion: bodies that call each other, solved in rounds",
        &[(F034, "ListId TodoList")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "routes/lists/archive.server.lr",
        "Recursion: bodies that call each other, solved in rounds",
        &[(F034, "TodoList")],
        "the first line of the file above it says so: the app's own",
    ),
    LeftOut::of(
        "routes/blog/[slug]/post.server.lr",
        "Worked: two that pass, one that fails",
        &[(F034, "Post"), (F044, "postBySlug")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "email-preview.component.lr",
        "One that fails: an `await` from a stand-in, through a prop",
        &[(F034, "EmailId Email"), (F007, "getEmail")],
        IN_FIRST_LINE,
    ),
    LeftOut::of(
        "routes/inbox/page.lr",
        "One that fails: an `await` from a stand-in, through a prop",
        &[(F034, "Viewer EmailId"), (F007, "<EmailPreview")],
        "the example above declares `EmailPreview` and says whose `EmailId` is",
    ),
    LeftOut::of(
        "routes/product/[id]/product.server.lr",
        "Worked example: one server function, from its schedule to what runs",
        &[
            (F034, "ProductError ProductId Product Stock Review"),
            (F007, "getStock getReviews"),
        ],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "components/toolbar.component.lr",
        "A class passed to a child component",
        &[(F007, "<Button")],
        "the next example declares it",
    ),
    LeftOut::of(
        "identity.server.lr",
        "Providers",
        &[(F034, "UserId SessionId OrgId User")],
        "the starter's, left out at its `...`, and `OrgId` as its first line says",
    ),
    LeftOut::of(
        "roles.server.lr",
        "Providers",
        &[(F034, "OrgId"), (F028, "UserId"), (F044, "isAdmin")],
        "its comments say whose they are, and the identity.server.lr above leaves `UserId` at its `...`",
    ),
    LeftOut::of(
        "reports.server.lr",
        "Every endpoint states its authority",
        &[(F034, "Report ReportError Viewer Admin")],
        ORDINARY_APP,
    ),
    LeftOut::of(
        "todos.server.lr",
        "The check",
        &[(F034, "Todo UserId Viewer")],
        ORDINARY_APP,
    ),
];
