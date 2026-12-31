//! Whether a link leads somewhere: to a page, a function with `@get`, or a file (Language specification → Markup → Links).

use laros_base::ItemKey;
use laros_diagnostics::{Anchor, Arg, BodyRef, Diagnostic, Message, messages::F066, nearest_name};
use laros_hir::{ExprId, RouteSegment};
use laros_types::{DeclDb, FitSite, ItemSignatureKind, Ty, fits as fits_type, peel_pii, print_ty};

use super::{LinkPlace, LinkSegment, LinkSite};
use crate::body_graph::Origin;
use crate::routes::{Answer, AnswerKind, RouteKind, RouteTable, has_same_shape, written};

/// What Laros answers itself, without a file or a page of the app.
const MADE_BY_LAROS: [&str; 4] = ["sitemap.xml", "robots.txt", "manifest.webmanifest", "sw.js"];

/// The errors of `sites`, the links that `item` writes, in the app whose addresses are in `table`. `target_of` says
/// where the config redirects an address to.
#[must_use]
pub fn link_errors(
    db: &dyn DeclDb,
    item: &ItemKey,
    sites: &[LinkSite],
    table: &RouteTable,
    target_of: &dyn Fn(&[RouteSegment]) -> Option<String>,
) -> Vec<Diagnostic> {
    let error = |site: &LinkSite| {
        let body = BodyRef {
            item: item.clone(),
            part: site.part,
        };
        let (mistake, value) = mistake(db, site, &table.answers, target_of)?;
        let node = value.map_or(site.origin, Origin::Expr).anchor();
        Some(Diagnostic::new(mistake, Anchor::Body { body, node }))
    };
    sites.iter().filter_map(error).collect()
}

/// What's wrong with the link at `site`, and the value in it that's wrong, if it's that.
fn mistake(
    db: &dyn DeclDb,
    site: &LinkSite,
    answers: &[Answer],
    target_of: &dyn Fn(&[RouteSegment]) -> Option<String>,
) -> Option<(Message, Option<ExprId>)> {
    let path = &*site.path;
    if is_made_by_laros(path) {
        return None;
    }
    let fitting = || {
        answers
            .iter()
            .filter(|it| fits(path, &it.address, &it.kind))
    };
    // The first one that's tried decides for its address, whatever fits behind it.
    let Some(first) = fitting().find(|it| shows_something(it)) else {
        return Some((leads_nowhere(path, answers), None));
    };
    if first.kind == AnswerKind::Redirect {
        let (address, place) = (written(&first.address), Arg::At(first.at.clone()));
        let target = target_of(&first.address)?;
        let error = F066::Old {
            address,
            place,
            target,
        };
        return Some((error.into(), None));
    }
    let mut of_address = fitting().filter(|it| has_same_shape(&it.address, &first.address));
    if site.place == LinkPlace::Other || of_address.any(|it| method(it) == Some("get")) {
        return misfit(db, path, first);
    }
    let method = method(first)?.to_uppercase();
    let address = written(path);
    Some((F066::OtherMethod { address, method }.into(), None))
}

/// The first part of `path` that hasn't the type of the parameter which `page` takes from there.
fn misfit(
    db: &dyn DeclDb,
    path: &[LinkSegment],
    page: &Answer,
) -> Option<(Message, Option<ExprId>)> {
    let Anchor::Item { item, .. } = &page.at else {
        return None;
    };
    let signature = db.signature(item);
    let ItemSignatureKind::Page(page_takes) = &signature.kind else {
        return None;
    };
    path.iter().zip(&page.address).find_map(|(part, segment)| {
        let RouteSegment::Param(name) = segment else {
            return None;
        };
        let param = page_takes.params.iter().find(|it| it.is_called(name))?;
        let (address, ty) = (written(&page.address), Arg::Ty(print_ty(&param.ty)));
        let (found, value) = match part {
            LinkSegment::Text(text) => {
                let is_wrong = param.ty == Ty::NUMBER && text.as_str().parse::<f64>().is_err();
                let error = is_wrong.then(|| F066::WrongText {
                    address,
                    ty,
                    text: text.as_str(),
                });
                return error.map(|it| (it.into(), None));
            }
            // That a value may be `null` or is personal data has an error of its own.
            LinkSegment::Value { ty, value } => (peel_pii(ty.behind_null()).0, Some(*value)),
            LinkSegment::Mixed(_) => (&Ty::STRING, None),
            LinkSegment::OfOldAddress(_) => return None,
        };
        if fits_type(db, found, &param.ty, FitSite::Normal).is_ok() {
            return None;
        }
        let found = Arg::Ty(print_ty(found));
        let error = F066::WrongValue {
            address,
            ty,
            found,
            param: name.as_str(),
        };
        Some((error.into(), value))
    })
}

fn is_made_by_laros(path: &[LinkSegment]) -> bool {
    match path {
        [LinkSegment::Text(name)] => MADE_BY_LAROS.contains(&name.as_str()),
        [LinkSegment::Text(first), ..] => first.as_str() == "_laros",
        _ => false,
    }
}

/// Whether `answer` is more than what's shown in place of a page.
fn shows_something(answer: &Answer) -> bool {
    method(answer).is_some()
}

/// The method of the requests that `answer` answers. A redirect answers any, so a `get` too.
fn method(answer: &Answer) -> Option<&str> {
    match &answer.kind {
        AnswerKind::File | AnswerKind::Page(RouteKind::Page) | AnswerKind::Redirect => Some("get"),
        AnswerKind::Function { method, .. } => Some(method.as_str()),
        AnswerKind::Page(RouteKind::NotFound | RouteKind::Forbidden) => None,
    }
}

/// Whether `path` leads to `address`, which something of the `kind` answers.
fn fits(path: &[LinkSegment], address: &[RouteSegment], kind: &AnswerKind) -> bool {
    let mut rest = path.iter();
    for segment in address {
        match (segment, rest.next()) {
            (RouteSegment::TheRest(_), Some(_)) => return true,
            (_, Some(part)) if part_fits(part, segment, kind) => {}
            _ => return false,
        }
    }
    rest.next().is_none()
}

/// Whether `part` of a link fits `segment` of the address of something that's of the `kind`.
fn part_fits(part: &LinkSegment, segment: &RouteSegment, kind: &AnswerKind) -> bool {
    match (part, segment) {
        (_, RouteSegment::Param(_) | RouteSegment::TheRest(_)) => true,
        (LinkSegment::Text(text), RouteSegment::Plain(name)) => text == name,
        // `/flags/@{code}.svg` leads to a file if there's any that it could be. Only a folder in brackets makes a page
        // for every value.
        (_, RouteSegment::Plain(_)) if *kind != AnswerKind::File => false,
        (LinkSegment::Value { .. }, RouteSegment::Plain(_)) => true,
        (LinkSegment::OfOldAddress(_), RouteSegment::Plain(_)) => false,
        (LinkSegment::Mixed(text), RouteSegment::Plain(name)) => {
            let (start, end) = LinkSegment::around_values(text);
            name.as_str().starts_with(start) && name.as_str().ends_with(end)
        }
    }
}

fn leads_nowhere(path: &[LinkSegment], answers: &[Answer]) -> Message {
    let address = written(path);
    if let Some(near) = near(path, answers) {
        return F066::Near { address, near }.into();
    }
    let is_file = path.last().is_some_and(|it| it.to_string().contains('.'));
    if is_file {
        let file = format!("static{address}");
        return F066::File { address, file }.into();
    }
    let mut params = 0;
    let folders = path.iter().map(|part| match part {
        LinkSegment::Text(_) | LinkSegment::OfOldAddress(_) => format!("{part}/"),
        LinkSegment::Value { .. } | LinkSegment::Mixed(_) => {
            params += 1;
            match params {
                1 => "[id]/".to_owned(),
                n => format!("[id{n}]/"),
            }
        }
    });
    let file = format!("routes/{}page.lr", folders.collect::<String>());
    F066::Page { address, file }.into()
}

/// The address that `path` was meant to be, where all of it is right but one misspelled part, or the name of a group
/// that stands in it.
fn near(path: &[LinkSegment], answers: &[Answer]) -> Option<String> {
    let may_be_meant = |it: &&Answer| shows_something(it) && it.kind != AnswerKind::Redirect;
    let meant = || answers.iter().filter(may_be_meant);
    let with_groups = |it: &&Answer| {
        let file = it.at.file().filter(|_| it.kind != AnswerKind::File);
        file.is_some_and(|file| fits(path, &RouteSegment::of_file_with_groups(file), &it.kind))
    };
    if let Some(answer) = meant().find(with_groups) {
        return Some(written(&answer.address));
    }
    let misspelled = |answer: &Answer| {
        let both = path.iter().zip(&answer.address);
        let mut wrong = both.filter(|(part, segment)| !part_fits(part, segment, &answer.kind));
        let (LinkSegment::Text(text), RouteSegment::Plain(name)) = wrong.next()? else {
            return None;
        };
        wrong.next().is_none().then(|| (text.clone(), name.clone()))
    };
    let one_off: Vec<_> = meant()
        .filter(|it| it.address.len() == path.len())
        .filter_map(|it| Some((misspelled(it)?, &it.address)))
        .collect();
    one_off.iter().find_map(|((text, name), address)| {
        let of_text = one_off.iter().filter(|((it, _), _)| it == text);
        let names = of_text.map(|((_, name), _)| name.as_str());
        let is_nearest = nearest_name(text.as_str(), names) == Some(name.as_str());
        is_nearest.then(|| written(address))
    })
}
