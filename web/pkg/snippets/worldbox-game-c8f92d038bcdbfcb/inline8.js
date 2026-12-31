
export function wb_quest_step() {
  const n = (typeof window !== 'undefined') ? window.__wbQuestStep : null;
  return typeof n === 'number' ? n : -1;
}
export function wb_pop_face() {
  const q = (typeof window !== 'undefined') && window.__wbFaceAsk;
  return Array.isArray(q) && q.length ? String(q.shift() || '') : '';
}
export function wb_put_face(name, url) {
  if (typeof window !== 'undefined' && typeof window.__wbFaceGot === 'function') window.__wbFaceGot(name, url);
}
