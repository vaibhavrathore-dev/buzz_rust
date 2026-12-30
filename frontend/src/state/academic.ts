import { useState } from "react";
import type { Academic } from "../types";
const key = "buzz.academic";
export function useAcademic(id: string) {
  const [record, setRecord] = useState<Academic>(() => {
    const saved = JSON.parse(sessionStorage.getItem(key) || "null");
    return saved?.id === id ? saved.record : {};
  });
  function update(next: Academic) {
    sessionStorage.setItem(key, JSON.stringify({ id, record: next }));
    setRecord(next);
  }
  return { record, update };
}
