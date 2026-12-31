//! `track` and `index` are names like any other, also in a loop and its `key`, though Angular's loops have
//! them as words of their own (Language specification → Statements, the rules of `for`).

use crate::assert_no_errors;

#[test]
fn loops_with_a_key_and_names_like_track_and_index_have_no_error() {
    let loops = concat!(
        "record Track { string id; string name }\n",
        "function string idOf(Track track) { return track.id }\n",
        "component A(List<Track> tracks, number index) {\n",
        "  Track track = tracks[index]\n",
        "  <p>@{track.name}</p>\n",
        "  <ul>@for (Track t of tracks; key t.id) { <li>@{t.name}</li> }</ul>\n",
        "  <ul>@for (number i of List.range(0, tracks.length); key i) { <li>@{tracks[i].name}</li> }</ul>\n",
        "  <ul>@for (number i of List.range(0, 3); key tracks[i].id) { <li>@{i}</li> }</ul>\n",
        "}\n",
        "component B(List<Track> tracks) {\n",
        "  <ul>@for (Track track of tracks; key track.id) { <li>@{track.name}</li> }</ul>\n",
        "  <ul>@for (Track track of tracks; key idOf(track)) { <li>@{track.name}</li> }</ul>\n",
        "  <ul>@for (number index of List.range(0, 3); key index) { <li>@{index}</li> }</ul>\n",
        "}\n",
        "function void f(List<Track> tracks) {\n",
        "  for (Track track of tracks) { log.info(idOf(track)) }\n",
        "  number index = 0\n",
        "  log.info(idOf(tracks[index]))\n",
        "}\n",
    );
    let called = concat!(
        "function string track(string id) { return id }\n",
        "component A(List<string> ids) {\n",
        "  <ul>@for (string id of ids; key track(id)) { <li>@{track(id)}</li> }</ul>\n",
        "}\n",
    );
    assert_no_errors(&[
        ("components/a.component.lr", loops),
        ("components/b.component.lr", called),
    ]);
}
