
const _wbChatResults = [];
let _wbChatInFlight = false;
const _wbBuildResults = [];
let _wbBuildInFlight = false;

export function wb_chat_in_flight() {
  return _wbChatInFlight;
}

export function wb_request_chat(speakerId, speakerName, listenerName, payloadJson) {
  if (_wbChatInFlight) return;
  _wbChatInFlight = true;
  fetch('/api/chat', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: payloadJson,
  })
    .then((r) => (r.ok ? r.text() : ''))
    .then((text) => {
      const clean = (text || '').trim();
      if (clean.length > 0) {
        _wbChatResults.push(`${speakerId}\t${speakerName}\t${listenerName}\t${clean}`);
      }
    })
    .catch(() => {})
    .finally(() => {
      _wbChatInFlight = false;
    });
}

export function wb_pop_chat() {
  return _wbChatResults.length > 0 ? _wbChatResults.shift() : '';
}

export function wb_build_in_flight() {
  return _wbBuildInFlight;
}

export function wb_request_build_decision(kingdomId, builderId, builderName, kingdomName, payloadJson) {
  if (_wbBuildInFlight) return;
  _wbBuildInFlight = true;
  fetch('/api/build_decision', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: payloadJson,
  })
    .then((r) => (r.ok ? r.text() : ''))
    .then((text) => {
      const clean = (text || '').trim();
      if (clean.length > 0) {
        const parts = clean.split('\t');
        const bKey = (parts[0] || '').trim();
        const reason = (parts[1] || '').trim();
        if (bKey.length > 0) {
          _wbBuildResults.push(`${kingdomId}\t${builderId}\t${builderName}\t${kingdomName}\t${bKey}\t${reason}`);
        }
      }
    })
    .catch(() => {})
    .finally(() => {
      _wbBuildInFlight = false;
    });
}

export function wb_pop_build_decision() {
  return _wbBuildResults.length > 0 ? _wbBuildResults.shift() : '';
}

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
export function wb_pop_pinch_zoom() {
  if (typeof window === 'undefined' || !Array.isArray(window.__wbPinchQueue) || window.__wbPinchQueue.length === 0) {
    return "";
  }
  return String(window.__wbPinchQueue.shift() || "");
}
