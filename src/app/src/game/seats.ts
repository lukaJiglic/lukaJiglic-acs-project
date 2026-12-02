// Seats on screen (criterion 34; D91): the user (engine seat 0) at the
// bottom, then left, top, right: clockwise in order of play.
export type Position = 'bottom' | 'left' | 'top' | 'right'

export const POSITION: Position[] = ['bottom', 'left', 'top', 'right']

export const positionOf = (seat: number): Position => POSITION[seat]
