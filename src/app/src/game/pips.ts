// The suit signs of the cards, for the adviser's card grid (spec 029). They
// are read from the king's index mark, so the grid and the cards agree.
import srce from '../../../assets/cards/svg/29-srce-kralj.svg?raw'
import karo from '../../../assets/cards/svg/37-karo-kralj.svg?raw'
import pik from '../../../assets/cards/svg/45-pik-kralj.svg?raw'
import kriz from '../../../assets/cards/svg/53-kriz-kralj.svg?raw'

const pip = (svg: string): string => /data-part="index-pip"[^>]* d="([^"]+)"/.exec(svg)?.[1] ?? ''

/** The outline of each suit's sign: srce, karo, pik, križ. */
export const PIPS: readonly string[] = [srce, karo, pik, kriz].map(pip)
/** Where the sign lies on the card. */
export const PIP_BOX = '10 63 36 36'
