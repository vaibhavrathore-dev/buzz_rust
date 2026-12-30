import { useRef, useState } from "react";
import { motion } from "motion/react";
import { Link } from "react-router-dom";
import {
  ArrowLeft,
  ArrowRight,
  Check,
  CheckCircle2,
  ChevronRight,
  University,
} from "lucide-react";
import { useMutation } from "@tanstack/react-query";
import type { Academic, Profile } from "../types";
import { api } from "../api/client";
import { useChoices } from "../hooks/useChoices";
import { enter } from "../animations";
import { Skeleton, ErrorText } from "../components/UI";
import { Details } from "../components/Details";

const titles = [
  "",
  "Find your college",
  "Select your department",
  "Choose your program",
  "Academic enrollment",
  "Semester and section",
];
export function Onboarding({
  record,
  update,
  user,
}: {
  record: Academic;
  update: (next: Academic) => void;
  user: Profile;
}) {
  const {
    college,
    department,
    program,
    year,
    roll,
    uni,
    semester,
    section,
    enrollment,
  } = record;
  const [step, setStep] = useState(
    enrollment ? 5 : program ? 4 : department ? 3 : college ? 2 : 1,
  );
  const [search, setSearch] = useState("");
  const dialog = useRef<HTMLDialogElement>(null);
  const { colleges, departments, programs, sections } = useChoices(
    step,
    record,
  );
  const query = [colleges, departments, programs, sections, sections][step - 1];
  function move(n: number) {
    setStep(n);
    setSearch("");
    window.scrollTo({ top: 0, behavior: "instant" });
  }
  function choose(next: Academic) {
    update(next);
    move(step + 1);
  }
  const submit = useMutation({
    mutationFn: () =>
      api.enroll({
        student_id: user.id,
        college_d_id: department!.id,
        program_id: program!.id,
        batch_year: Number(year),
        college_roll_no: roll!.trim(),
        uni_roll_no: uni!.trim(),
      }),
    onSuccess: (id) => {
      dialog.current?.close();
      choose({ ...record, enrollment: id });
    },
  });
  const options =
    step === 1
      ? colleges.data?.map((c) => ({
          id: c.id,
          name: c.name,
          info: [c.abbreviation, c.location].join(" · "),
          action: () => choose(c.id === college?.id ? record : { college: c }),
        }))
      : step === 2
        ? departments.data?.map((d) => ({
            id: d.id,
            name: d.name,
            info: college?.name,
            action: () =>
              choose(
                d.id === department?.id ? record : { college, department: d },
              ),
          }))
        : programs.data?.map((p) => ({
            id: p.id,
            name: p.program_name,
            info: p.abbreviation + " · " + p.total_semesters + " semesters",
            action: () =>
              choose(
                p.id === program?.id
                  ? record
                  : { college, department, program: p },
              ),
          }));
  const filtered = options?.filter((o) =>
    (o.name + " " + o.info).toLowerCase().includes(search.toLowerCase().trim()),
  );
  const status = query.isLoading ? (
    <Skeleton />
  ) : query.error ? (
    <>
      <ErrorText error={query.error} />
      <button className="textLink" onClick={() => query.refetch()}>
        Try again
      </button>
    </>
  ) : !query.data?.length ? (
    <p>
      {step === 5
        ? "No sections available for this semester."
        : "No options available yet."}
    </p>
  ) : null;
  return (
    <div className="wizard panel">
      <div className="flex justify-between items-center">
        {step > 1 && step < 5 ? (
          <button className="back" onClick={() => move(step - 1)}>
            <ArrowLeft />
            Back
          </button>
        ) : (
          <Link className="back" to="/dashboard">
            <ArrowLeft />
            Dashboard
          </Link>
        )}
        <small>Step {step} of 5</small>
      </div>
      <div className="progress">
        <motion.div animate={{ scaleX: step / 5 }} />
      </div>
      <motion.div {...enter} key={step}>
        <h1>{titles[step]}</h1>
        {step < 4 && (
          <>
            {step === 1 && (
              <p>
                Already enrolled? BUZZ can’t retrieve past enrollments yet. Skip
                setup to avoid enrolling twice.
              </p>
            )}
            <input
              type="search"
              aria-label="Search"
              placeholder="Search by name"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
            />
            <div className="options">
              {status ??
                (filtered?.length ? (
                  filtered.map((o) => (
                    <button key={o.id} onClick={o.action}>
                      <University />
                      <span>
                        {o.name}
                        <small>{o.info}</small>
                      </span>
                      {o.id === [college, department, program][step - 1]?.id ? (
                        <Check />
                      ) : (
                        <ChevronRight />
                      )}
                    </button>
                  ))
                ) : (
                  <p>No matches. Try a different name.</p>
                ))}
            </div>
          </>
        )}
        {step === 4 && (
          <form
            onSubmit={(e) => {
              e.preventDefault();
              submit.reset();
              dialog.current?.showModal();
            }}
          >
            <p>
              {program?.program_name} · {college?.name}
            </p>
            <label>
              Admission batch year
              <input
                type="number"
                min="1000"
                max="9999"
                required
                value={year || ""}
                onChange={(e) => update({ ...record, year: e.target.value })}
              />
            </label>
            <label>
              College roll number
              <input
                maxLength={30}
                required
                pattern=".*\S.*"
                value={roll || ""}
                onChange={(e) => update({ ...record, roll: e.target.value })}
              />
            </label>
            <label>
              University roll number
              <input
                maxLength={30}
                required
                pattern=".*\S.*"
                value={uni || ""}
                onChange={(e) => update({ ...record, uni: e.target.value })}
              />
            </label>
            <button className="btn">
              Review enrollment <ArrowRight />
            </button>
          </form>
        )}
        {step === 5 && (
          <>
            <div className="success">
              <motion.span initial={{ scale: 0 }} animate={{ scale: 1 }}>
                <CheckCircle2 />
              </motion.span>
              Enrollment confirmed
            </div>
            <label>
              Current semester
              <select
                value={semester || ""}
                onChange={(e) =>
                  update({
                    ...record,
                    semester: Number(e.target.value),
                    section: undefined,
                  })
                }
              >
                <option disabled value="">
                  Choose a semester
                </option>
                {Array.from({ length: program!.total_semesters }, (_, i) => (
                  <option key={i} value={i + 1}>
                    Semester {i + 1}
                  </option>
                ))}
              </select>
            </label>
            {!!semester && (
              <div className="options">
                {status ??
                  sections.data?.map((s) => (
                    <button
                      key={s.section_id}
                      aria-pressed={section?.section_id === s.section_id}
                      onClick={() => update({ ...record, section: s })}
                    >
                      Section {s.section_name}
                      {section?.section_id === s.section_id && <Check />}
                    </button>
                  ))}
              </div>
            )}
            <p>
              Your choice stays in this tab. Classroom membership hasn’t been
              saved to the database.
            </p>
            <Link className="btn" to="/dashboard">
              Open dashboard <ArrowRight />
            </Link>
          </>
        )}
      </motion.div>
      <dialog
        ref={dialog}
        aria-labelledby="review"
        onCancel={(e) => {
          if (submit.isPending) e.preventDefault();
        }}
      >
        <h3 id="review">Review enrollment</h3>
        <Details record={record} review />
        <p>
          This will create an enrollment for {user.username}. Only confirm if
          you haven’t already enrolled.
        </p>
        <ErrorText error={submit.error} />
        <div className="flex gap-4 flex-wrap items-center mt-5">
          <button
            className="btn"
            disabled={submit.isPending}
            onClick={() => submit.mutate()}
          >
            {submit.isPending ? "Submitting…" : "Confirm enrollment"}
          </button>
          <button
            disabled={submit.isPending}
            onClick={() => dialog.current?.close()}
          >
            Edit details
          </button>
        </div>
      </dialog>
    </div>
  );
}
