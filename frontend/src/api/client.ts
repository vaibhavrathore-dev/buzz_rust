import { token, changeSession } from "../auth/session";
import type {
  College,
  Credentials,
  Department,
  Enrollment,
  Profile,
  Program,
  Registration,
  Section,
} from "../types";

async function request<T>(
  path: string,
  signal?: AbortSignal,
  data?: object,
  plain = false,
): Promise<T> {
  const auth = path != "/login" && path != "/register" ? token() : null;
  const headers = new Headers();
  if (auth) headers.set("Authorization", "Bearer " + auth);
  if (data) headers.set("Content-Type", "application/json");
  const timeout = AbortSignal.timeout(20000);
  let response: Response, body: string;
  try {
    response = await fetch("/api" + path, {
      headers,
      method: data ? "POST" : "GET",
      body: JSON.stringify(data),
      cache: "no-store",
      signal: signal ? AbortSignal.any([signal, timeout]) : timeout,
    });
    body = await response.text();
  } catch {
    throw new Error(
      "Connection interrupted. Check your network and the BUZZ server.",
    );
  }
  if (response.status === 401) {
    if (auth && token() === auth) {
      sessionStorage.setItem("buzz.expired", "true");
      changeSession();
    }
    throw new Error(
      auth
        ? "Session expired. Log in again."
        : "Check your email and password.",
    );
  }
  if (!response.ok) {
    if (response.status === 409)
      throw new Error("That username or email is already registered.");
    if (response.status === 400 && path === "/register")
      throw new Error(body || "Check your registration details.");
    throw new Error(
      path === "/enrollments"
        ? "Enrollment could not be confirmed. Check your roll numbers and whether you are already enrolled before retrying."
        : "BUZZ couldn’t process this request. Check the server and try again.",
    );
  }
  if (plain) return body as T;
  if (body)
    try {
      return JSON.parse(body) as T;
    } catch {
      /* unexpected upstream format */
    }
  throw new Error("BUZZ returned an unreadable response.");
}
export const api = {
  register: (data: Registration) =>
    request<string>("/register", undefined, data, true),
  async login(data: Credentials) {
    const result = await request<string>("/login", undefined, data, true);
    const match = /Your token is ([\w-]+)\s*$/.exec(result);
    if (!match) throw new Error("Couldn’t read the login session.");
    sessionStorage.removeItem("buzz.expired");
    changeSession(match[1]);
  },
  logout: () => request<string>("/logout", undefined, {}, true),
  me: (signal: AbortSignal) => request<Profile>("/me", signal),
  colleges: (signal: AbortSignal) => request<College[]>("/colleges", signal),
  departments: (id: number, signal: AbortSignal) =>
    request<Department[]>("/colleges/" + id + "/departments", signal),
  programs: (id: number, signal: AbortSignal) =>
    request<Program[]>("/colleges/" + id + "/programs", signal),
  async enroll(input: Enrollment) {
    const { result, enrollment_id } = await request<{
      result: string;
      enrollment_id: number | null;
    }>("/enrollments", undefined, input);
    if (result === "STUDENT_PROFILE_NOT_FOUND")
      throw new Error(
        "Your account needs a student profile from your college before you can enroll.",
      );
    if (result === "NO APPLICABLE CURRICULUM")
      throw new Error(
        "No published curriculum matches this batch and program. Check your admission year.",
      );
    if (result !== "CREATED" || !enrollment_id)
      throw new Error("Enrollment was not confirmed.");
    return enrollment_id;
  },
  sections: (id: number, semester: number, signal: AbortSignal) =>
    request<Section[]>(
      "/sections?enrollment_id=" + id + "&semester=" + semester,
      signal,
    ),
};
