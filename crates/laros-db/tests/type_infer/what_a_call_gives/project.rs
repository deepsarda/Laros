//! The files beside each row: functions of every kind of file, which read, write, fail, report and stream.

pub(super) const FILES: &[(&str, &str)] = &[
    (
        "lib/note.lr",
        r#"record Note { string id; string text }
union NoteError = Empty | Taken(string by)
record Progress { number percent = 0 }

function string titleOf(Note note) { return note.text.take(20) }

function Result<Note, NoteError> noteOf(string id, string text) {
  if (text == "") { return Err(Empty) }
  return Ok(Note { id: id, text: text })
}
"#,
    ),
    (
        "db/notes.lr",
        r#"import { Note } from "~/lib/note"

tag Notes

@reads(Notes)
function List<Note> all() { return todo() }

@reads(Notes)
function Note? byId(string id) { return todo() }

@writes(Notes)
function Result<Note, Conflict> add(Note note) { return todo() }

@writes(Notes)
function void clear() { todo() }
"#,
    ),
    (
        "routes/notes.server.lr",
        r#"import { Note, NoteError, Progress, noteOf } from "~/lib/note"

@public
expose function List<Note> listNotes() { return db.notes.all()? }

@public
expose function Note? findNote(string id) { return db.notes.byId(id)? }

@public
expose function Result<Note, NoteError> openNote(string id) {
  Note note = db.notes.byId(id).orError(Empty)?
  return Ok(note)
}

@public
expose function Result<Note, NoteError> saveNote(string text) {
  Note note = noteOf(random.uuid(), text)?
  db.notes.add(note).mapError((Conflict c) => Taken("somebody"))?
  return Ok(note)
}

@public
expose function Note newestNote() {
  Note? newest = db.notes.all().first?
  return newest.orBug("there's always one")
}

@public
expose function Result<Note, Conflict> addNote(Note note) { return Ok(db.notes.add(note)?) }

@public
expose function void clearNotes() { db.notes.clear()? }

@public
expose function number countWords() reports Progress {
  report(Progress { percent: 50 })
  List<Note> all = db.notes.all()?
  return all.length
}

@public
expose function Stream<string, NoteError> readAloud(string id) {
  Note? note = db.notes.byId(id)?
  if (note == null) { return Err(Empty) }
  for (string word of note.text.split(" ")) { if (!send(word)) { return } }
}

export function number countNotes() {
  List<Note> all = db.notes.all()?
  return all.length
}
"#,
    ),
    (
        "lib/search.worker.lr",
        r#"import { Note, NoteError, noteOf } from "./note"

export function List<Note> searchNotes(string query) { return [] }

export function Result<Note, NoteError> readNote(string text) { return noteOf("1", text) }
"#,
    ),
    (
        "lib/device.client.lr",
        r#"export function string nickname() { return "guest-@{random.uuid()}" }

export function Result<void, JsError> copyText(string text) {
  dom.navigator.clipboard.writeText(text)?
  return Ok()
}
"#,
    ),
];

/// Where each name comes from that a row can use.
const IMPORTS: &[(&str, &str)] = &[
    ("Note", "~/lib/note"),
    ("NoteError", "~/lib/note"),
    ("Progress", "~/lib/note"),
    ("titleOf", "~/lib/note"),
    ("noteOf", "~/lib/note"),
    ("listNotes", "~/routes/notes.server"),
    ("findNote", "~/routes/notes.server"),
    ("openNote", "~/routes/notes.server"),
    ("saveNote", "~/routes/notes.server"),
    ("newestNote", "~/routes/notes.server"),
    ("addNote", "~/routes/notes.server"),
    ("clearNotes", "~/routes/notes.server"),
    ("countWords", "~/routes/notes.server"),
    ("readAloud", "~/routes/notes.server"),
    ("countNotes", "~/routes/notes.server"),
    ("searchNotes", "~/lib/search.worker"),
    ("readNote", "~/lib/search.worker"),
    ("nickname", "~/lib/device.client"),
    ("copyText", "~/lib/device.client"),
];

/// The imports that `source` needs, one on a line.
pub(super) fn imports_for(source: &str) -> String {
    let uses = |name: &str| {
        let mut words = source.split(|c: char| !c.is_alphanumeric());
        words.any(|word| word == name)
    };
    IMPORTS
        .iter()
        .filter(|(name, _)| uses(name))
        .map(|(name, path)| format!("import {{ {name} }} from \"{path}\"\n"))
        .collect()
}
