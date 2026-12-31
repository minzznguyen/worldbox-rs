
export function wb_music(what) {
  if (typeof window !== 'undefined') { window.__wbMusicNow = what; if (typeof window.__wbMusic === 'function') window.__wbMusic(what); }
}
