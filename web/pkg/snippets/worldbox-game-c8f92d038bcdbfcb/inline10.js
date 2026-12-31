
export function wb_open_bar_menu() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenBarMenu === 'function') window.__wbOpenBarMenu();
}
export function wb_open_gun_shop() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenGunShop === 'function') window.__wbOpenGunShop();
}
export function wb_open_bank() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenBank === 'function') window.__wbOpenBank();
}
export function wb_open_cars() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenCars === 'function') window.__wbOpenCars();
}
export function wb_open_cafe() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenGrocer === 'function') window.__wbOpenGrocer(true);
}
export function wb_open_grocer() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenGrocer === 'function') window.__wbOpenGrocer();
}
export function wb_open_auction() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenAuction === 'function') window.__wbOpenAuction();
}
export function wb_open_storage() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenStorage === 'function') window.__wbOpenStorage();
}
export function wb_open_pets() {
  if (typeof window !== 'undefined' && typeof window.__wbOpenPets === 'function') window.__wbOpenPets();
}
export function wb_open_land(code) {
  if (typeof window !== 'undefined' && typeof window.__wbOpenLand === 'function') window.__wbOpenLand(code);
}
export function wb_open_home(what, house) {
  if (typeof window !== 'undefined' && typeof window.__wbOpenHome === 'function') window.__wbOpenHome(what, house);
}
export function wb_open_music(on) {
  if (typeof window !== 'undefined' && typeof window.__wbOpenMusic === 'function') window.__wbOpenMusic(on);
}
export function wb_played_name() {
  const who = typeof window !== 'undefined' && typeof window.__wbTraveller === 'function' ? window.__wbTraveller() : null;
  return (who && who.name) || '';
}
export function wb_toast(text) {
  if (typeof window !== 'undefined' && typeof window.__wbToast === 'function') window.__wbToast(text);
}
export function wb_go(what, x, y) {
  if (typeof window !== 'undefined' && typeof window.__wbGo === 'function') window.__wbGo(what, x, y);
}
export function wb_open_casino(game) {
  if (typeof window !== 'undefined' && typeof window.__wbOpenCasino === 'function') window.__wbOpenCasino(game);
}
