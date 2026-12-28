# CalcioM 2.3.0 – Calcio Management

**Club pages, coaches with a mind of their own and a lot of your reports.** Thank you to everyone posting on Discord! Earlier versions: [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Highlights
- **Club pages with eight tabs:** Overview, Squad, Youth, Fixtures, Team report, Transfers, Stadium and History for every club, reached by Country, Competition and Team or a click in any table. What your scouts do not know stays an estimate.
- **The CalcioM overall uses the whole scale** and is the standard in new careers: the best of the world at 90 and more, a sixth-tier player around 29. It asks what the position needs, and positions a player has learned count. Display only; older careers keep their numbers until you switch.
- **Player types:** 29 types from Sweeper Keeper to Mezzala and False Nine. Every player shows the one to three that fit him best, and you can sort and filter by type.
- **Smarter coaches:** they read the table, use half-time, rotate by the calendar and play bolder and in different ways.
- **Transfers for later:** agree a move for a coming window, or buy a player and leave him at his club on loan.
- **Transfers make more sense:** players are more open to a clearly stronger team, and rumours only name clubs whose level fits the player.
- **Today's form in the abilities** on the line-up page.
- **Not for sale:** mark your own players in their profile and no club bids for them, asks to borrow them on deadline day or pays their release clause (thanks: mysteini).
- **Decline job offers automatically:** Manager › Private life has a new Job offers tab; while you have a club, only offers from the leagues, clubs and wages you set reach you (thanks: mysteini).
- **Derby rivals respect each other:** they no longer offer you players or bid for yours unless the player is listed, and players are much less willing to join a rival (thanks: gianito9; a player in an older save who already dreams of the rival may still get an offer).
- **Top scorers in every league**, also in those played as results only.
- **Live tactics on Windows:** the opponent's coach now reacts during your FL27 match on Windows too (on by default; Settings > Features > "Opponent changes his plan during the FL27 match"). Not tried on real Windows yet: testers wanted.
- **Scouting matters in FL27 too:** with CalcioM ratings in FL27's game plan, opponents your scouts do not know well show only the middle of their range.
- **Player profiles start with what matters:** agreed moves, injuries, loans and offers at the top, player values in colours and a career table with one line per club.

## Fixes (a selection)
- Two-legged ties and the Carabao Cup semi-final that are level go to extra time and penalties, in FL27 too.
- Conference League and other European cups: real clubs come first, free places are spread across countries (new careers and live starts; thanks: plocluk). The pack "Real rankings and groups 26/27" 1.0.3 fixes four clubs.
- Goals in FL27 stand at the minute of the game's own clock (thanks: Kai).
- A match whose end CalcioM did not see is no longer booked as 0-0 by itself, and "Undo the match" leads back to right before it (thanks: kuka205).
- The opponent's kick-off plan goes into FL27 as soon as the match starts, not a quarter of an hour late (not confirmed in a full FL27 match yet).
- Where 15 substitutes are allowed (Serie A, Italian cup), FL27 gets at most 12: your own picks first, and a goalkeeper is always there (thanks: lucalan).
- Friendlies and tours in FL27 no longer carry the look of the national cup.
- Your own cup ties against clubs that are not in FL27 are now in the calendar, marked as simulated, with the result there and in your inbox (thanks: Dagorxaw).
- The inbox list of next month's matches no longer crashes with such a tie in it, also when loading older careers.
- Opening an opponent report no longer crashes when the opponent had played a cup tie against an amateur club (thanks: jondebeton).
- Clubs check their squad rules before they bid for your players (thanks: gianito9).
- Your staff no longer suggest loaning out your backup keeper or thinning out a short squad (thanks: jaynozbrie).
- Goalkeeping abilities only develop for goalkeepers (thanks: Kai, peterbparker).
- A day of rest between a club's matches, also in running careers (thanks: Lurchi).
- European semi-finals are no longer put off until the day before the final, and in leagues with Apertura and Clausura a league match makes room for a cup match.
- The controller works in CalcioM whenever it is the active window, even while FL27 is running, now on Linux too (not tried with a real controller next to a running match yet).
- Windows: Kit Studio takes typing and opens file windows (thanks: kuka205).
- Windows: if "FL 2027 start.exe" closes without starting the game, CalcioM now starts Sider and FL27 itself, and a new setting skips the launcher.
- Imported Master League saves: a league match stuck before the save's date no longer shows as "next match in 4294967288 days"; affected careers are repaired on loading.
- A crashing day no longer throws you into the start menu, and an old copy of a rule file no longer causes a crash.
- Many smaller things around sponsors, the week in review, team talks, contracts and the TV money forecast.
- The complete list is in the [CHANGELOG](https://github.com/FabianZettl/calciom/blob/main/CHANGELOG.md).

## Good to know
- **Kit Studio** started as a contribution by dcMario83; we are now extending it and making it work everywhere.
- **Little tested:** the Windows fixes have not been tried on real Windows by us, and the fixes for reading FL27 matches not in every kind of match. Also not tried in a real FL27 match: the 12-player bench limit and the opponent's kick-off plan. The new "not for sale" button and Job offers tab are covered by automated tests only.

## Updating
Unpack over your old CalcioM folder and start `calciom` / `calciom.exe`. Your careers carry on. On Linux run `sudo setcap cap_sys_ptrace+ep <folder>/calciom-speicher` once after unpacking (needed again with this version). Each package has a `.sha256` file next to it. Questions and bugs: [Discord](https://discord.gg/UcPWyG4cTc).
