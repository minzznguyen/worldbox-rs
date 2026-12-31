
export function wb_look(what) {
  if (typeof window === 'undefined') return;
  window.__wbLook = what;
  if (typeof window.__wbLookNew === 'function') window.__wbLookNew();
}
export function wb_look_face(id, url) {
  if (typeof window === 'undefined') return;
  window.__wbLookFace = { id, url };
  if (typeof window.__wbLookNew === 'function') window.__wbLookNew();
}
export function wb_pop_look() {
  const q = typeof window !== 'undefined' && window.__wbLookQueue;
  return Array.isArray(q) && q.length ? String(q.shift() || '') : '';
}
