/**
 * What matters about when an offer holds. An offer for a single day, such as
 * "TYLKO W NIEDZIELĘ 6.12", is told apart from one that merely starts or ends.
 */
type Validity =
  | { kind: 'today' | 'tomorrow' | 'day'; date: string }
  | { kind: 'from' | 'until'; date: string }
  | { kind: 'ended' };

/**
 * A moment's local day as `2026-12-07`, the form offers are dated in.
 */
const dayOf = (moment: Date): string =>
  [moment.getFullYear(), moment.getMonth() + 1, moment.getDate()].map(part => String(part).padStart(2, '0')).join('-');

const validityOf = (from: string | null, to: string | null, now = new Date()): Validity | null => {
  const today = dayOf(now);
  if (to !== null && to < today) {
    return { kind: 'ended' };
  }
  if (from !== null && from === to) {
    const tomorrow = dayOf(new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1));
    return { kind: from === today ? 'today' : from === tomorrow ? 'tomorrow' : 'day', date: from };
  }
  if (from !== null && from > today) {
    return { kind: 'from', date: from };
  }
  return to === null ? null : { kind: 'until', date: to };
};

/**
 * Whether an offer holds on one day alone.
 */
const isOneDay = (validity: Validity | null): boolean =>
  validity?.kind === 'today' || validity?.kind === 'tomorrow' || validity?.kind === 'day';

export type { Validity };
export { dayOf, isOneDay, validityOf };
