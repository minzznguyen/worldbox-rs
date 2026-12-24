
export function wb_pop_restore_payload() {
  if (typeof window !== 'undefined' && Array.isArray(window.__wbRestoreQueue) && window.__wbRestoreQueue.length > 0) {
    return String(window.__wbRestoreQueue.shift() || '');
  }
  return '';
}

export function wb_pop_agent_sync_payload() {
  if (typeof window !== 'undefined' && Array.isArray(window.__wbAgentSyncQueue) && window.__wbAgentSyncQueue.length > 0) {
    return String(window.__wbAgentSyncQueue.shift() || '');
  }
  return '';
}

export function wb_take_flush_request() {
  if (typeof window !== 'undefined' && window.__wbFlushSnapshotRequested) {
    window.__wbFlushSnapshotRequested = false;
    return true;
  }
  return false;
}

export function wb_push_snapshot(stateB64, themeLine, tickCount, force) {
  if (typeof window !== 'undefined' && typeof window.__wbOnWorldSnapshot === 'function') {
    window.__wbOnWorldSnapshot(stateB64, themeLine, Math.floor(tickCount), !!force);
  }
}

export function wb_pop_focus_unit() {
  if (typeof window !== 'undefined' && Array.isArray(window.__wbFocusUnitQueue) && window.__wbFocusUnitQueue.length > 0) {
    return String(window.__wbFocusUnitQueue.shift() || '');
  }
  return '';
}

export function wb_is_authoritative_mode() {
  return typeof window !== 'undefined' && !!window.__wbAuthoritativeMode;
}

export function wb_pop_auth_frame() {
  if (typeof window !== 'undefined' && typeof window.__wbLatestAuthFrame === 'string' && window.__wbLatestAuthFrame.length > 0) {
    const frame = window.__wbLatestAuthFrame;
    window.__wbLatestAuthFrame = '';
    return frame;
  }
  return '';
}

export function wb_pop_unit_deltas() {
  if (typeof window !== 'undefined') {
    if (Array.isArray(window.__wbUnitDeltaQueue) && window.__wbUnitDeltaQueue.length > 0) {
      const frames = window.__wbUnitDeltaQueue.splice(0, window.__wbUnitDeltaQueue.length);
      window.__wbLatestUnitDeltas = '';
      return frames.join('\n---\n');
    }
    if (typeof window.__wbLatestUnitDeltas === 'string' && window.__wbLatestUnitDeltas.length > 0) {
      const frame = window.__wbLatestUnitDeltas;
      window.__wbLatestUnitDeltas = '';
      return frame;
    }
  }
  return '';
}

export function wb_send_auth_speed(speed) {
  if (typeof window !== 'undefined' && typeof window.__wbSendAuthSpeed === 'function') {
    window.__wbSendAuthSpeed(speed);
  }
}

export function wb_send_auth_equip(unitId, itemName) {
  if (typeof window !== 'undefined' && typeof window.__wbSendAuthEquip === 'function') {
    window.__wbSendAuthEquip(unitId, itemName);
  }
}

export function wb_send_auth_toggle_home(unitId, enter, hx, hy) {
  if (typeof window !== 'undefined' && typeof window.__wbSendAuthToggleHome === 'function') {
    window.__wbSendAuthToggleHome(unitId, enter, hx, hy);
  }
}
