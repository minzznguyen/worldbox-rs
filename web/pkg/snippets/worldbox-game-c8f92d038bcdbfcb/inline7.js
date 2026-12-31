
export function wb_town_ms() {
  return typeof window.__wbNowMs === 'function' ? window.__wbNowMs() : Date.now();
}
