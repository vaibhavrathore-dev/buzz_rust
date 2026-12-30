import { useSyncExternalStore } from "react";
const events = new EventTarget();
export const token = () => sessionStorage.getItem("buzz.session");
export function changeSession(value?: string) {
  if (value) sessionStorage.setItem("buzz.session", value);
  else {
    sessionStorage.removeItem("buzz.session");
    sessionStorage.removeItem("buzz.academic");
  }
  events.dispatchEvent(new Event("change"));
}
function subscribe(fn: () => void) {
  events.addEventListener("change", fn);
  return () => events.removeEventListener("change", fn);
}
export const useSession = () =>
  useSyncExternalStore(subscribe, () => !!token());
