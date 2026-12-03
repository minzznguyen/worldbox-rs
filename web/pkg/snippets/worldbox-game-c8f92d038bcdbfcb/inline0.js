
const _wbChatResults = [];
let _wbChatInFlight = false;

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
