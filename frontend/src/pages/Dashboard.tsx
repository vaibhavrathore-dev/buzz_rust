import {
  ArrowRight,
  BookOpen,
  CalendarDays,
  GraduationCap,
  MapPin,
} from "lucide-react";
import { Link } from "react-router-dom";
import type { Academic, Profile } from "../types";
import { Details } from "../components/Details";
export function Dashboard({
  user,
  record,
}: {
  user: Profile;
  record: Academic;
}) {
  const enrolled = !!record.enrollment;
  return (
    <>
      <div className="welcome">
        <h1>Hello, {user.username}</h1>
        <p>Here’s your campus workspace.</p>
      </div>
      <section className="panel">
        <div className="flex gap-3 items-center flex-wrap">
          <GraduationCap color="#d95400" />
          <h3>Academic profile</h3>
          <small className="badge">
            {enrolled ? "Enrolled" : "Enrollment unknown"}
          </small>
        </div>
        {enrolled ? (
          <>
            <Details record={record} />
            <p>
              Enrollment details are available in this tab only. Classroom
              membership hasn’t been saved.
            </p>
          </>
        ) : (
          <p>
            There’s no enrollment in this tab. BUZZ can’t recover previous
            enrollments yet. If you’ve already enrolled, avoid submitting again.
          </p>
        )}
        <Link className="btn" to="/onboarding">
          {enrolled
            ? "Choose semester and section"
            : record.college
              ? "Resume setup"
              : "Start setup"}
          <ArrowRight size={18} />
        </Link>
      </section>
      <div className="modules">
        {(
          [
            [CalendarDays, "Timetable", "Daily lectures and lab timings"],
            [BookOpen, "Subjects", "Courses for your semester"],
            [MapPin, "Classroom", "Room assignments and updates"],
          ] as const
        ).map(([Icon, name, copy]) => (
          <article className="panel" key={name}>
            <Icon />
            <h3>{name}</h3>
            <p>{copy}</p>
            <small>Coming soon</small>
          </article>
        ))}
      </div>
    </>
  );
}
