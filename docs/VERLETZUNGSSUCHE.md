# Where does FL27 keep an injury?

FL27 injures players in its own matches, CalcioM cannot see it yet: it draws the injuries after the match (`verletzungen.rs`).
This is the search for the place in memory. Read only, nothing is written into FL27.

## Recording (`src/verletzungssuche.rs`, Settings › Features › "Record FL27 data for injury research (test)", off by default)
- Needs "Read the match live" and on Linux the memory helper with its right, like the live view. No new right, no new helper command.
- Once a second, only through FL27's match pointer with the checks of `fl27taktik.rs`:

| Area | Where |
|---|---|
| live squad of each side | match + 0x1960 + side × 0x28, buffer + 8, 0x2eec bytes |
| live tactic with the substitution list | the copy the menus write (+0xC148), 0xB8A8 bytes |
| each player's place in the statistics block | +0x18EC to +0x1938 and +0x1B68 to the end of the record |

- The last 60 readings with a change are kept. While the match is paused nothing changes, so nothing is lost on the way to CalcioM.
- "Injury just happened" (then the player), "Compare: no injury" and every substitution write them to
  `fl27-verletzungssuche/fl27-<ms>-<kind>.json.gz` in the data folder, at most 200 MB, the oldest go first.

## Comparing
`calciom --verletzung-auswerten [<folder>]` lists what changed for the injured player and nobody else in his recording, without
what changes in a comparison too. A place seen in several injuries at different squad places is a candidate. Places
that also change at substitutions are marked, not dropped: an injured player is usually taken off.

## Hints in FL_2027.exe 1.00 (strings, 26.12.; offsets in the file)
FL27 has a match class of its own for it, so an object per match (or per player) is likely:
- `.?AVInjury@match@@` (0x3614478), `.?AVInjury@constant@@` and `InjuryBase` (0x36b6318), numbers in `DevelopData/common/match/constant/match/injury.json`.
- The log lines of the injury action (0x25ec600 on): `injuryLevel=%d`, `injuryOuch=%d`, `BoutofplayReason=%d`, `INJURY_LOOP timer=%d`, `memberInfo is not valid. pno=%d`.
- Body parts `INJURY_PART_NOTHING`, `…_LEFT_THIGH / LEG / FOOT`, `…_RIGHT_…` (0x2b41de8 on); reasons `PLAY_DATA_INJURY_CONTACT`,
  `…_FATIGUE`, `…_FATIGUE_WARN` (0x2b3ffa0 on): FL27 itself tells contact from fatigue.
- For the menus: `injury_pid`, `injury_side`, `injury_gameplayer_id`, `injury_data` (0x2b0cc18 on), `injury_player_list` (0x2ad8858), `switch_injury`.

If the recordings show nothing, the next way is the code around these strings (who writes `injuryLevel`).
