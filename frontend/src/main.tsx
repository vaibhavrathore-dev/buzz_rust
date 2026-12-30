import { createRoot } from "react-dom/client";
import {
  BrowserRouter,
  Routes,
  Route,
  Navigate,
  useLocation,
} from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { MotionConfig } from "motion/react";
import { useLayoutEffect } from "react";
import { Home } from "./pages/Home";
import { Auth } from "./pages/Auth";
import { Workspace } from "./layouts/Workspace";
import { useSession } from "./auth/session";
import "@fontsource-variable/plus-jakarta-sans";
import "./base.css";
import "./marketing.css";
import "./student.css";
const client = new QueryClient({
  defaultOptions: { queries: { retry: false, refetchOnWindowFocus: false } },
});
function App() {
  const active = useSession();
  const { pathname, hash } = useLocation();
  useLayoutEffect(() => {
    if (!hash) window.scrollTo({ top: 0, behavior: "instant" });
  }, [pathname, hash]);
  useLayoutEffect(() => {
    if (!active) client.clear();
  }, [active]);
  return (
    <>
      <svg width="0" height="0" className="absolute" aria-hidden="true">
        <filter id="onLight" colorInterpolationFilters="sRGB">
          <feColorMatrix values="1 0 -.89 0 0 0 1 -.89 0 0 0 0 .11 0 0 1.06 0 0 0 -.04" />
        </filter>
      </svg>
      <Routes>
        <Route path="/" element={<Home />} />
        {["login", "register"].map((path) => (
          <Route
            key={path}
            path={"/" + path}
            element={
              active ? (
                <Navigate to="/dashboard" replace />
              ) : (
                <Auth key={path} register={path === "register"} />
              )
            }
          />
        ))}
        {["dashboard", "onboarding"].map((path) => (
          <Route
            key={path}
            path={"/" + path}
            element={active ? <Workspace /> : <Navigate to="/login" replace />}
          />
        ))}
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </>
  );
}
createRoot(document.getElementById("root")!).render(
  <MotionConfig reducedMotion="user">
    <QueryClientProvider client={client}>
      <BrowserRouter>
        <App />
      </BrowserRouter>
    </QueryClientProvider>
  </MotionConfig>,
);
