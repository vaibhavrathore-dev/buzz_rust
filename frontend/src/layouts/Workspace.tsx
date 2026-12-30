import { useMutation, useQuery } from "@tanstack/react-query";
import { ChevronDown, LayoutDashboard, LogOut, School } from "lucide-react";
import { NavLink, useLocation } from "react-router-dom";
import { motion } from "motion/react";
import { api } from "../api/client";
import { changeSession } from "../auth/session";
import { enter } from "../animations";
import { useAcademic } from "../state/academic";
import { Dashboard } from "../pages/Dashboard";
import { Onboarding } from "../pages/Onboarding";
import { Logo, Skeleton, ErrorText } from "../components/UI";
import type { Profile } from "../types";

function Student({ user }: { user: Profile }) {
  const { pathname } = useLocation();
  const state = useAcademic(user.id);
  return (
    <motion.main className="desk" key={pathname} {...enter}>
      {pathname === "/dashboard" ? (
        <Dashboard user={user} record={state.record} />
      ) : (
        <Onboarding user={user} {...state} />
      )}
    </motion.main>
  );
}
export function Workspace() {
  const profile = useQuery({
    queryKey: ["me"],
    queryFn: ({ signal }) => api.me(signal),
  });
  const logout = useMutation({
    mutationFn: api.logout,
    onSuccess: () => changeSession(),
  });
  const user = profile.data;
  return (
    <div className="workspace">
      <div className="workspaceBar">
        <Logo />
        <details
          onKeyDown={(e) => {
            if (e.key === "Escape") {
              e.currentTarget.open = false;
              e.currentTarget.querySelector("summary")?.focus();
            }
          }}
          onBlur={(e) => {
            if (!e.currentTarget.contains(e.relatedTarget))
              e.currentTarget.open = false;
          }}
        >
          <summary aria-label="Profile">
            <strong>{user?.username.slice(0, 2).toUpperCase() || "…"}</strong>
            <ChevronDown size={17} />
          </summary>
          <div className="popover">
            <b>{user?.username}</b>
            <p>{user?.email}</p>
            <button
              className="back"
              disabled={logout.isPending}
              onClick={() => logout.mutate()}
            >
              <LogOut />
              Log out
            </button>
            <ErrorText error={logout.error} />
          </div>
        </details>
      </div>
      <div className="appBody">
        <nav>
          <NavLink to="/dashboard">
            <LayoutDashboard />
            Dashboard
          </NavLink>
          <NavLink to="/onboarding">
            <School />
            Academics
          </NavLink>
        </nav>
        {user ? (
          <Student user={user} />
        ) : (
          <main className="desk panel">
            {profile.error ? (
              <>
                <ErrorText error={profile.error} />
                <button onClick={() => profile.refetch()}>Retry profile</button>
              </>
            ) : (
              <Skeleton />
            )}
          </main>
        )}
      </div>
    </div>
  );
}
