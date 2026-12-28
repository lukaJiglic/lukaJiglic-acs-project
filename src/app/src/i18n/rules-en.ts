// The rules screen in English (spec 053): the texts of lib/rules.ts by the
// toggle's id and the option's letter. tests/unit/english.test.ts checks that
// none is missing and none is left over.

export interface RowText {
  name: string
  line: string
  options: Record<string, string>
}

export const GROUPS_EN: Record<string, string> = {
  dealing: 'Dealing',
  bidding: 'Bidding and contracts',
  talon: 'King and talon',
  announcements: 'Announcements and kontra',
  play: 'Play',
  scoring: 'Scoring',
  session: 'Session and radelci',
}

export const PRESETS_EN: Record<string, string> = {
  default: 'Default',
  pagat: 'pagat.com',
  majority: 'Most sources',
  taroknet: 'Tarok.net',
  custom: 'Custom',
}

/** Why S33 cannot be changed under S32 c (D48). */
export const NO_RADELCI_EN = 'Without radelci this rule does not apply.'

export const ROWS_EN: Record<string, RowText> = {
  S1: { name: 'Compulsory klop', line: 'When klop is played instead of bidding.', options: { a: 'after a deal without taroks and at a sum of 0', b: 'never', c: 'also at every 500' } },
  S2: { name: 'Players at the table', line: 'Whether five players sit at the table and the dealer rests.', options: { a: 'four', b: 'five, the dealer rests' } },
  S3: { name: 'Higher contract', line: 'Whether the winner of the bidding may play a higher contract.', options: { a: 'yes', b: 'no, only the one bid' } },
  S4: { name: 'Klop', line: 'Whether klop is played when everybody passes.', options: { a: 'yes', b: 'no' } },
  S5: { name: 'Pikolo', line: 'A contract in which the declarer takes exactly one trick.', options: { a: 'no', b: 'yes, 70', c: 'yes, 35' } },
  S6: { name: 'Odprti berač and barvni valat', line: 'Berač with open cards, and a valat in which suits beat taroks.', options: { a: 'on', b: 'off' } },
  S8: { name: 'Value of barvni valat', line: 'How much barvni valat is worth.', options: { a: '125', b: 'by contract: 125, 150, 175, 250' } },
  S9: { name: 'Barvni valat with a partner', line: 'Whether a contract with a partner can be raised to barvni valat.', options: { a: 'no', b: 'yes' } },
  S10: { name: 'Suits before taroks', line: 'Whether the declarer must play suits first in barvni valat.', options: { a: 'no', b: 'yes' } },
  S11: { name: 'Value of valat', line: 'How much valat is worth.', options: { a: '500, silent 250', b: 'by contract' } },
  S12: { name: 'Called king in the talon', line: 'What holds when the called king lies in the talon.', options: { a: 'the declarer plays alone', b: 'as a, plus 5 points', c: 'must take the packet with the king' } },
  S13: { name: 'Calling with four kings', line: 'Which card a declarer with all four kings calls.', options: { a: 'one of their own kings', b: 'a card of the trula', c: 'the fourth king' } },
  S14: { name: 'Taroks among the discards', line: 'Whether you may discard taroks.', options: { a: 'allowed, shown', b: 'only when there is no other way' } },
  S15: { name: 'Kralj ultimo', line: 'The bonus for the last trick with the called king.', options: { a: '10 / 20', b: '10 / 20, declarer 25 / 50' } },
  S41: { name: 'Who writes pagat ultimo', line: 'Who writes the points for pagat ultimo, made or lost, silent or announced.', options: { a: 'the whole side', b: 'only the player who played it' } },
  S16: { name: 'Lost silent pagat ultimo', line: 'Who pays when the pagat falls in the last trick without an announcement.', options: { a: 'the whole side, 25', b: 'only the holder of the pagat', c: 'counts only as a loss' } },
  S17: { name: 'Bonuses in solo brez', line: 'Whether trula, kralji and ultimo count in solo brez.', options: { a: 'no', b: 'yes' } },
  S18: { name: 'Levels of kontra', line: 'How far doubling goes.', options: { a: 'four, to ×16', b: 'two, to ×4' } },
  S19: { name: 'Kontra in klop', line: 'Whether klop can be doubled.', options: { a: 'no', b: 'one level', c: 'the loser pays 140', d: 'kontra and re' } },
  S20: { name: 'Failed kontra', line: 'Who pays for a kontra that fails.', options: { a: 'the whole side', b: 'the player who said kontra', c: 'the others get the difference' } },
  S21: { name: 'Silent bonuses under kontra', line: 'Whether a kontra on the game also multiplies silent bonuses.', options: { a: 'no', b: 'silent valat yes' } },
  S22: { name: 'Mond in the trick with the trula', line: 'Whether the mond pays when the pagat takes the trick with the trula.', options: { a: 'mondfang holds', b: 'no mondfang' } },
  S40: { name: 'Trula in one trick', line: 'When the pagat takes the trick with škis and mond.', options: { a: 'only when it falls last', b: 'in any order' } },
  S23: { name: 'Leading the mond in klop', line: 'Whether a player may lead the mond before the škis in klop.', options: { a: 'yes', b: 'no' } },
  S24: { name: 'Points needed to win', line: "How many points the declarer's side needs.", options: { a: '36 points', b: '35 points and one card' } },
  S25: { name: 'Rounding', line: 'Whether the difference is rounded to 5.', options: { a: 'to 5, also in klop', b: 'exact' } },
  S26: { name: "Partner's share", line: 'How much the partner writes.', options: { a: 'the same as the declarer', b: 'half' } },
  S27: { name: 'Way of scoring', line: 'How the results are written.', options: { a: 'on paper', b: 'for money', c: 'against the average of the table' } },
  S28: { name: 'Full in klop', line: 'When a player is full in klop.', options: { a: 'more than 35 points', b: '35 points or more' } },
  S29: { name: 'Mondfang', line: 'The penalty for a lost mond.', options: { a: '−20', b: '−21' } },
  S30: { name: 'Mond caught by the partner', line: "Who pays when the partner's škis catches the mond.", options: { a: 'its holder', b: 'both' } },
  S31: { name: 'Solo brez', line: 'Whether solo brez counts the difference.', options: { a: '80', b: '80 and the difference' } },
  S32: { name: 'Radelci', line: 'When everybody gets a radelc.', options: { a: 'klop, berač and higher, every valat', b: 'only klop', c: 'no radelci' } },
  S33: { name: 'Cancelling a radelc', line: 'How a radelc is used up.', options: { a: 'only by a win', b: 'after the next deal' } },
  S34: { name: 'Unused radelci', line: 'What each radelc left at the end of the session costs.', options: { a: '−100', b: 'nothing', c: '−40', d: '−70' } },
  S35: { name: 'End of the session', line: 'When the session ends.', options: { a: 'the round of the škis', b: 'a fixed number of deals', c: 'when you end it' } },
}
