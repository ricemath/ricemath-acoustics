# Language coverage

This table names each C function that a language does not call, with the reason. A language page and its
test read this table. A function that is not in the table must have a call in the language.
A function that a language does not have yet is in `tools/language_gaps/LANGUAGE.txt`; each list only becomes shorter.
Change only the file of your language, with `python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

| Language | Function | Reason |
| --- | --- | --- |
| csharp | level_sum_and_distance | It gives a record of several results; the single functions that it joins are in this language (csharp/README.md). |
| excel-xll | level_sum_and_distance | It gives a record of several results; the worksheet calls expose the single functions that it joins (excel-xll/tests/replay.h). |
| Kotlin | rm_acoustics_note_text | The Java layer turns a note into the text of a warning in the result; Kotlin has no call of its own. |
| matlab | level_sum_and_distance | It gives a record of several results; the single functions that it joins are in this language (docs/matlab.md). |
| perl | level_sum_and_distance | It gives a record of several results; the single functions that it joins are in this language (perl/t/05-recording.t). |
| PHP | rm_acoustics_level_sum_and_distance | It gives a record of several results; the single functions that it joins are in this language. |
| PHP | rm_acoustics_level_sum_and_distance_f32 | It gives a record of several results; the single functions that it joins are in this language. |
| Swift | rm_acoustics_level_sum_and_distance | It gives a record of several results; the single functions that it joins are in this language. |
| Swift | rm_acoustics_level_sum_and_distance_f32 | It gives a record of several results; the single functions that it joins are in this language. |
