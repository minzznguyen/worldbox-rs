
export function wb_pop_world_theme() {
  if (typeof window !== 'undefined' && Array.isArray(window.__wbThemeQueue) && window.__wbThemeQueue.length > 0) {
    return String(window.__wbThemeQueue.shift() || '');
  }
  return '';
}

export function wb_open_world_creator() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenWorldCreator === 'function') {
    window.__wbOpenWorldCreator();
  }
}
export function wb_world_chat(messages) {
  if (typeof window === 'undefined') return;
  window.__wbWorldChat = messages;
  if (typeof window.__wbWorldChatNew === 'function') window.__wbWorldChatNew();
}
export function wb_pop_pinch_zoom() {
  if (typeof window === 'undefined' || !Array.isArray(window.__wbPinchQueue) || window.__wbPinchQueue.length === 0) {
    return "";
  }
  return String(window.__wbPinchQueue.shift() || "");
}
