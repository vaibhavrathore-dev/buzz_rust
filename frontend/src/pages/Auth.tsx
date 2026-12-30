import { useState, type FormEvent } from "react";
import { Link, useNavigate, useLocation } from "react-router-dom";
import { motion } from "motion/react";
import { ArrowRight, Eye, EyeOff, CheckCircle2 } from "lucide-react";
import { api } from "../api/client";
import { Logo, ErrorText, Label } from "../components/UI";
import { enter } from "../animations";

export function Auth({ register }: { register: boolean }) {
  const navigate = useNavigate();
  const { state } = useLocation();
  const [visible, show] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(
    !register && sessionStorage.getItem("buzz.expired")
      ? "Session expired. Please log in again."
      : "",
  );
  async function submit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault();
    if (busy) return;
    const data = new FormData(e.currentTarget);
    const read = (key: string) => String(data.get(key) || "");
    const email = read("email").trim(),
      password = read("password"),
      full_name = read("full_name").trim(),
      username = read("username").trim();
    if (register && (!full_name || !/^['.,\p{L} -]{1,100}$/u.test(full_name)))
      return setError("Enter your name using letters, spaces or punctuation.");
    if (register && !/^\w{3,30}$/.test(username))
      return setError(
        "Use 3–30 letters, numbers or underscores for your username.",
      );
    if (!/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(email))
      return setError("Enter a valid email address.");
    if (
      [...password].length > 128 ||
      [...password].length < (register ? 15 : 1)
    )
      return setError(
        register
          ? "Use 15–128 characters for your password."
          : "Enter your password (up to 128 characters).",
      );
    setBusy(true);
    setError("");
    try {
      if (register) {
        await api.register({
          email,
          password,
          username,
          full_name,
          role: "student",
        });
        navigate("/login", {
          replace: true,
          state: { registered: true, email },
        });
      } else {
        await api.login({ email, password });
        navigate("/onboarding", { replace: true });
      }
    } catch (err) {
      setError((err as Error).message);
      setBusy(false);
    }
  }
  return (
    <main className="auth">
      <div className="formSide">
        <Logo />
        <motion.form {...enter} onSubmit={submit} noValidate>
          <h1>{register ? "Create your account" : "Welcome back"}</h1>
          {state?.registered ? (
            <motion.p {...enter} className="success">
              <CheckCircle2 /> Account created. Log in to continue.
            </motion.p>
          ) : (
            <p>
              {register
                ? "Set up your student login to get started."
                : "Log in to your BUZZ workspace."}
            </p>
          )}
          {register && (
            <>
              <label>
                Full name
                <input
                  name="full_name"
                  required
                  autoComplete="name"
                  placeholder="Your full name"
                />
              </label>
              <label>
                Username
                <input
                  name="username"
                  required
                  autoComplete="username"
                  placeholder="Choose a username"
                />
              </label>
            </>
          )}
          <label>
            Email address
            <input
              name="email"
              type="email"
              required
              maxLength={254}
              autoComplete="email"
              defaultValue={state?.email}
              placeholder="you@example.com"
            />
          </label>
          <div className="relative">
            <label>
              Password
              <input
                name="password"
                type={visible ? "text" : "password"}
                autoComplete={register ? "new-password" : "current-password"}
                required
                placeholder={
                  register ? "15–128 characters" : "Enter your password"
                }
              />
            </label>
            <button
              type="button"
              className="eye"
              aria-label={visible ? "Hide password" : "Show password"}
              onClick={() => show(!visible)}
            >
              {visible ? <EyeOff /> : <Eye />}
            </button>
          </div>
          <ErrorText error={error} />
          <button className="btn w-full" disabled={busy}>
            {busy ? "Please wait…" : register ? "Create account" : "Log in"}{" "}
            <ArrowRight size={18} />
          </button>
          <p className="text-center">
            {register ? "Already on BUZZ?" : "New to BUZZ?"}{" "}
            <Link to={register ? "/login" : "/register"}>
              {register ? "Log in" : "Create an account"}
            </Link>
          </p>
        </motion.form>
      </div>
      <aside>
        <Label>BUZZ for students</Label>
        <h2>
          Your campus.
          <br />
          All in <em>one place.</em>
        </h2>
      </aside>
    </main>
  );
}
