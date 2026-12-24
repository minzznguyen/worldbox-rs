
export function wb_local_pop_world() {
  const q = window.__wbLocalWorldQueue;
  if (Array.isArray(q) && q.length > 0) { const id = String(q[q.length - 1] || ''); q.length = 0; return id; }
  return '';
}
export function wb_local_pop_cmd() {
  const q = window.__wbLocalCmds;
  if (Array.isArray(q) && q.length > 0) return String(q.shift() || '');
  return '';
}
export function wb_local_publish(state) {
  try { window.__wbLocalState = JSON.parse(state); } catch (e) {}
  if (typeof window.__wbOnLocalState === 'function') { try { window.__wbOnLocalState(); } catch (e) {} }
}
export function wb_local_put(kind, key, value) {
  window[kind] = window[kind] || {};
  window[kind][key] = value;
}
export function wb_local_now_ms() { return Date.now(); }
