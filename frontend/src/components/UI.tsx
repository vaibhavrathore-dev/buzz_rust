import { Link } from "react-router-dom";
import { ArrowRight, Radio } from "lucide-react";
import { motion } from "motion/react";
import { enter } from "../animations";
import { useSession } from "../auth/session";
import type { ReactNode } from "react";

export function Logo() {
  return (
    <Link
      to="/#home"
      onClick={() => window.scrollTo({ top: 0 })}
      aria-label="BUZZ home"
      className="logo"
    >
      <img src="/buzz.webp" alt="Buzz" />
    </Link>
  );
}
export function Start() {
  const active = useSession();
  return (
    <Link className="btn" to={active ? "/dashboard" : "/register"}>
      {active ? "Dashboard" : "Get Started"} <ArrowRight size={18} />
    </Link>
  );
}
export function Label({ children }: { children: ReactNode }) {
  return (
    <div className="eyebrow">
      <Radio size={21} />
      {children}
    </div>
  );
}
export function ErrorText({ error }: { error?: Error | string | null }) {
  return error ? (
    <motion.p {...enter} role="alert" className="error">
      {typeof error === "string" ? error : error.message}
    </motion.p>
  ) : null;
}
export function Skeleton() {
  return (
    <div
      role="status"
      aria-label="Loading"
      className="grid gap-3 animate-pulse"
    >
      {[1, 2, 3].map((n) => (
        <div key={n} className="h-16 bg-stone-100 rounded-xl" />
      ))}
    </div>
  );
}
