
export function wb_take_way_out(to, from_area) {
  if (typeof window !== 'undefined' && typeof window.__wbTakeWayOut === 'function') {
    return Boolean(window.__wbTakeWayOut(String(to || ''), Boolean(from_area)));
  }
  return false;
}
export function wb_pop_chat_cmd() {
  if (typeof window === 'undefined' || !Array.isArray(window.__wbChatQueue) || window.__wbChatQueue.length === 0) {
    return '';
  }
  return String(window.__wbChatQueue.shift() || '');
}
export function wb_current_world_id() {
  return (typeof window !== 'undefined' && window.__wbCurrentServerId) ? String(window.__wbCurrentServerId) : '';
}
