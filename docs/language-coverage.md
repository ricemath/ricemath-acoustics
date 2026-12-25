# Language coverage

This table names each C function that a language does not call, with the reason. A language page and its
test read this table. A function that is not in the table must have a call in the language.

| Language | Function | Reason |
| --- | --- | --- |
| Kotlin | rm_acoustics_note_text | The Java layer turns a note into the text of a warning in the result; Kotlin has no call of its own. |
