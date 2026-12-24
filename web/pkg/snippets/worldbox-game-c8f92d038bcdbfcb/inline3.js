
export function wb_quest_target() {
  const q = (typeof window !== 'undefined') ? window.__wbQuest : null;
  if (!q || !q.who) return '';
  const n = (v) => (typeof v === 'number' && isFinite(v)) ? String(v) : '';
  return n(q.tx) + '|' + n(q.ty) + '|' + n(q.top) + '|' + String(q.who);
}
export function wb_take_quest_focus() {
  if (typeof window === 'undefined' || !window.__wbQuestFocus) return false;
  window.__wbQuestFocus = false;
  return true;
}
