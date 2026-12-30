import {
  AnimatePresence,
  motion,
  useMotionValueEvent,
  useScroll,
} from "motion/react";
import { useState } from "react";
import { Link } from "react-router-dom";
import { Menu, X } from "lucide-react";
import { Logo, Start } from "../components/UI";
import { useSession } from "../auth/session";

export const links = ["Home", "Features", "How it works", "About"];
export const anchor = (name: string) => name.toLowerCase().replaceAll(" ", "-");
export function Header() {
  const [open, setOpen] = useState(false);
  const [raised, setRaised] = useState(false);
  const [current, setCurrent] = useState("Home");
  const active = useSession();
  const { scrollY } = useScroll();
  useMotionValueEvent(scrollY, "change", (y) => {
    setRaised(y > 12);
    setCurrent(
      links
        .filter(
          (name) =>
            (document.getElementById(anchor(name))?.getBoundingClientRect()
              .top ?? Infinity) < 160,
        )
        .pop() || "Home",
    );
  });
  const items = links.map((name) => (
    <a
      key={name}
      href={"#" + anchor(name)}
      aria-current={current === name ? "location" : undefined}
      onClick={() => setOpen(false)}
    >
      {name}
    </a>
  ));
  return (
    <header
      className={raised || open ? "raised" : ""}
      onKeyDown={(e) => {
        if (e.key === "Escape") {
          setOpen(false);
          document.getElementById("toggle")?.focus();
        }
      }}
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget)) setOpen(false);
      }}
    >
      <div className="wrap bar">
        <Logo />
        <nav>{items}</nav>
        <div className="actions">
          {!active && <Link to="/login">Login</Link>}
          <Start />
          <button
            id="toggle"
            aria-label="Menu"
            aria-expanded={open}
            onClick={() => setOpen(!open)}
          >
            {open ? <X /> : <Menu />}
          </button>
        </div>
      </div>
      <AnimatePresence>
        {open && (
          <motion.nav
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            className="mobile"
          >
            {items}
            {!active && <Link to="/login">Login</Link>}
          </motion.nav>
        )}
      </AnimatePresence>
    </header>
  );
}
